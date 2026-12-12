use std::collections::BTreeMap;

use super::Lexicon;
use crate::limits::LEXICON_MAX_ENTRIES;
use crate::message::{ids, Message};

const MAGIC: &[u8; 4] = b"SCLX";
const VERSION: u32 = 1;

pub fn compile(lexicons: &BTreeMap<String, Lexicon>) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&VERSION.to_le_bytes());
    put_number(&mut out, lexicons.len() as u64);
    for (id, lexicon) in lexicons {
        put_text(&mut out, id);
        put_entries(&mut out, &lexicon.words);
        put_entries(&mut out, &lexicon.suffixes);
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
            let suffixes = self.entries()?;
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
                suffixes,
                ngrams,
            };
            lexicons.insert(id, lexicon);
        }
        Some(lexicons)
    }
}
