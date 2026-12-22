use std::collections::{BTreeMap, BTreeSet};

use super::inflect::{Class, Condition, FlagMode, Rule, Tail};
use super::Lexicon;
use crate::limits::LEXICON_MAX_ENTRIES;
use crate::message::{ids, Message};

const MAGIC: &[u8; 4] = b"SCLX";
const VERSION: u32 = 2;

pub fn compile(lexicons: &BTreeMap<String, Lexicon>) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&VERSION.to_le_bytes());
    put_number(&mut out, lexicons.len() as u64);
    for (id, lexicon) in lexicons {
        put_text(&mut out, id);
        put_entries(&mut out, &lexicon.words);
        put_number(&mut out, lexicon.word_classes.len() as u64);
        for (word, names) in &lexicon.word_classes {
            put_text(&mut out, word);
            put_list(&mut out, names.iter());
        }
        put_number(&mut out, lexicon.word_flags.len() as u64);
        for (word, flags) in &lexicon.word_flags {
            put_text(&mut out, word);
            put_text(&mut out, flags);
        }
        put_number(&mut out, flag_code(lexicon.flag_mode));
        put_number(&mut out, lexicon.classes.len() as u64);
        for (name, class) in &lexicon.classes {
            put_text(&mut out, name);
            put_number(
                &mut out,
                u64::from(class.attached) | u64::from(class.open) << 1,
            );
            put_number(&mut out, class.rules.len() as u64);
            for rule in &class.rules {
                put_rule(&mut out, rule);
            }
        }
        put_number(&mut out, lexicon.ngrams.len() as u64);
        for (words, frequency) in &lexicon.ngrams {
            put_number(&mut out, words.len() as u64);
            for word in words {
                put_text(&mut out, word);
            }
            put_number(&mut out, *frequency);
        }
    }
    out
}

pub fn load(bytes: &[u8]) -> Result<BTreeMap<String, Lexicon>, Vec<Message>> {
    let invalid = || vec![Message::new(ids::LEXICON_CACHE_INVALID)];
    let mut r = Reader { bytes, at: 0 };
    if r.take(4) != Some(MAGIC.as_slice()) {
        return Err(invalid());
    }
    let version = r
        .take(4)
        .and_then(|b| b.try_into().ok())
        .map(u32::from_le_bytes);
    if version != Some(VERSION) {
        return Err(vec![Message::new(ids::LEXICON_CACHE_VERSION)
            .arg("version", version.unwrap_or(0))
            .arg("supported", VERSION)]);
    }
    let lexicons = r.lexicons().ok_or_else(invalid)?;
    if r.at != bytes.len() {
        return Err(invalid());
    }
    Ok(lexicons)
}

fn put_number(out: &mut Vec<u8>, mut n: u64) {
    loop {
        let low = (n & 0x7f) as u8;
        n >>= 7;
        if n == 0 {
            out.push(low);
            return;
        }
        out.push(low | 0x80);
    }
}

fn put_text(out: &mut Vec<u8>, text: &str) {
    put_number(out, text.len() as u64);
    out.extend_from_slice(text.as_bytes());
}

fn flag_code(mode: FlagMode) -> u64 {
    match mode {
        FlagMode::Char => 0,
        FlagMode::Long => 1,
        FlagMode::Num => 2,
    }
}

fn put_list<'a>(out: &mut Vec<u8>, items: impl ExactSizeIterator<Item = &'a String>) {
    put_number(out, items.len() as u64);
    for item in items {
        put_text(out, item);
    }
}

fn put_rule(out: &mut Vec<u8>, rule: &Rule) {
    put_text(out, &rule.strip);
    put_text(out, &rule.add);
    match &rule.condition {
        Condition::Any => put_number(out, 0),
        Condition::EndsWith(list) => {
            put_number(out, 1);
            put_list(out, list.iter());
        }
        Condition::Pattern(p) => {
            put_number(out, 2);
            put_text(out, p);
        }
    }
    match &rule.tail {
        Tail::Ending(e) => {
            put_number(out, 0);
            put_text(out, e);
        }
        Tail::Starts(list) => {
            put_number(out, 1);
            put_list(out, list.iter());
        }
    }
    put_number(out, rule.frequency);
    put_number(out, u64::from(rule.prefix));
}

fn put_entries(out: &mut Vec<u8>, entries: &BTreeMap<String, u64>) {
    put_number(out, entries.len() as u64);
    for (entry, frequency) in entries {
        put_text(out, entry);
        put_number(out, *frequency);
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(n)?;
        let slice = self.bytes.get(self.at..end)?;
        self.at = end;
        Some(slice)
    }

    fn number(&mut self) -> Option<u64> {
        let mut n: u64 = 0;
        for shift in (0..64).step_by(7) {
            let byte = *self.take(1)?.first()?;
            n |= u64::from(byte & 0x7f).checked_shl(shift)?;
            if byte & 0x80 == 0 {
                return Some(n);
            }
        }
        None
    }

    fn count(&mut self) -> Option<usize> {
        let n = usize::try_from(self.number()?).ok()?;
        (n <= LEXICON_MAX_ENTRIES).then_some(n)
    }

    fn text(&mut self) -> Option<String> {
        let len = usize::try_from(self.number()?).ok()?;
        let bytes = self.take(len)?;
        std::str::from_utf8(bytes).ok().map(str::to_string)
    }

    fn list(&mut self) -> Option<Vec<String>> {
        (0..self.count()?).map(|_| self.text()).collect()
    }

    fn rule(&mut self) -> Option<Rule> {
        let strip = self.text()?;
        let add = self.text()?;
        let condition = match self.number()? {
            0 => Condition::Any,
            1 => Condition::EndsWith(self.list()?),
            2 => Condition::Pattern(self.text()?),
            _ => return None,
        };
        let tail = match self.number()? {
            0 => Tail::Ending(self.text()?),
            1 => Tail::Starts(self.list()?),
            _ => return None,
        };
        let frequency = self.number()?;
        let prefix = match self.number()? {
            0 => false,
            1 => true,
            _ => return None,
        };
        Some(Rule {
            strip,
            add,
            condition,
            tail,
            frequency,
            prefix,
        })
    }

    fn entries(&mut self) -> Option<BTreeMap<String, u64>> {
        let count = self.count()?;
        let mut entries = BTreeMap::new();
        for _ in 0..count {
            let entry = self.text()?;
            let frequency = self.number()?;
            entries.insert(entry, frequency);
        }
        Some(entries)
    }

    fn lexicons(&mut self) -> Option<BTreeMap<String, Lexicon>> {
        let count = self.count()?;
        let mut lexicons = BTreeMap::new();
        for _ in 0..count {
            let id = self.text()?;
            let words = self.entries()?;
            let mut word_classes = BTreeMap::new();
            for _ in 0..self.count()? {
                let word = self.text()?;
                let names: BTreeSet<String> = self.list()?.into_iter().collect();
                word_classes.insert(word, names);
            }
            let mut word_flags = BTreeMap::new();
            for _ in 0..self.count()? {
                let word = self.text()?;
                word_flags.insert(word, self.text()?);
            }
            let flag_mode = match self.number()? {
                0 => FlagMode::Char,
                1 => FlagMode::Long,
                2 => FlagMode::Num,
                _ => return None,
            };
            let mut classes = BTreeMap::new();
            for _ in 0..self.count()? {
                let name = self.text()?;
                let bits = self.number()?;
                let rules = (0..self.count()?)
                    .map(|_| self.rule())
                    .collect::<Option<Vec<_>>>()?;
                let class = Class {
                    attached: bits & 1 != 0,
                    open: bits & 2 != 0,
                    rules,
                };
                classes.insert(name, class);
            }
            let mut ngrams = BTreeMap::new();
            for _ in 0..self.count()? {
                let length = self.count()?;
                let words = (0..length)
                    .map(|_| self.text())
                    .collect::<Option<Vec<_>>>()?;
                let frequency = self.number()?;
                ngrams.insert(words, frequency);
            }
            let lexicon = Lexicon {
                words,
                word_classes,
                word_flags,
                flag_mode,
                classes,
                ngrams,
            };
            lexicons.insert(id, lexicon);
        }
        Some(lexicons)
    }
}
