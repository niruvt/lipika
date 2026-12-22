mod compiled;
pub(crate) mod inflect;
pub(crate) mod read;

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;

use crate::layout::{Layout, WordFormat, WordRole};
use crate::limits::LEXICON_MAX_ENTRIES;
use crate::message::Message;
use crate::text;
use inflect::{Class, Condition, FlagMode, Rule, Tail, SUFFIX_CLASS};

pub use compiled::{compile, load};
pub use read::read_source;

const MAX_CONTEXT: usize = 4;
const MAX_CUT: usize = 4;
const STEMS_PER_CUT: usize = 32;
const FORMS_PER_STEM: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form {
    pub form: String,
    pub stem: String,
    pub ending: String,
    pub frequency: u64,
    pub weight: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Analysis {
    pub stem: String,
    pub class: String,
    pub ending: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lexicon {
    words: BTreeMap<String, u64>,
    word_classes: BTreeMap<String, BTreeSet<String>>,
    word_flags: BTreeMap<String, String>,
    flag_mode: FlagMode,
    classes: BTreeMap<String, Class>,
    ngrams: BTreeMap<Vec<String>, u64>,
}

impl Lexicon {
    pub fn for_layout(layout: &Layout) -> Self {
        let mut lexicon = Self::default();
        lexicon.seed(layout);
        lexicon
    }

    pub fn seed(&mut self, layout: &Layout) {
        for spec in &layout.inflection.classes {
            self.classes
                .insert(spec.name.clone(), Class::from_layout(spec));
        }
    }

    pub fn add(
        &mut self,
        layout: &Layout,
        format: WordFormat,
        role: WordRole,
        bytes: &[u8],
    ) -> Result<(), Vec<Message>> {
        if role == WordRole::Affixes {
            let source = read::unpack(bytes)?;
            let (mode, classes) = inflect::read_affixes(&source)?;
            self.flag_mode = mode;
            self.classes.extend(classes);
            return Ok(());
        }
        let entries = read::read_entries(format, bytes)?;
        let typable = typable(layout);
        match role {
            WordRole::Words => {
                for (entry, _, classes) in &entries {
                    if classes.is_empty() || !fits(entry, &typable) {
                        continue;
                    }
                    if format == WordFormat::Hunspell {
                        self.word_flags.insert(entry.clone(), classes.clone());
                    } else {
                        let named = classes.split(',').map(str::trim).filter(|c| !c.is_empty());
                        self.word_classes
                            .entry(entry.clone())
                            .or_default()
                            .extend(named.map(str::to_string));
                    }
                }
                let pairs = entries.into_iter().map(|(e, f, _)| (e, f)).collect();
                merge(&mut self.words, pairs, &typable);
            }
            WordRole::Suffixes => {
                let class = self
                    .classes
                    .entry(SUFFIX_CLASS.to_string())
                    .or_insert(Class {
                        attached: true,
                        open: true,
                        rules: Vec::new(),
                    });
                for (entry, frequency, _) in entries {
                    if !fits(&entry, &typable) {
                        continue;
                    }
                    let found = class
                        .rules
                        .iter_mut()
                        .find(|r| r.ending() == Some(entry.as_str()));
                    match found {
                        Some(rule) => rule.frequency = rule.frequency.saturating_add(frequency),
                        None => class.rules.push(Rule {
                            strip: String::new(),
                            add: String::new(),
                            condition: Condition::Any,
                            tail: Tail::Ending(entry),
                            frequency,
                            prefix: false,
                        }),
                    }
                }
            }
            WordRole::Affixes => {}
            WordRole::Ngrams => {
                let pairs: Vec<(String, u64)> =
                    entries.into_iter().map(|(e, f, _)| (e, f)).collect();
                for (entry, frequency) in pairs {
                    let words: Vec<String> = entry.split_whitespace().map(str::to_string).collect();
                    if words.len() >= 2 && words.iter().all(|w| fits(w, &typable)) {
                        let count = self.ngrams.entry(words).or_insert(0);
                        *count = count.saturating_add(frequency);
                    }
                }
                prune(&mut self.ngrams);
            }
        }
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty() && self.ngrams.is_empty() && self.classes.is_empty()
    }

    pub fn frequency(&self, word: &str) -> Option<u64> {
        self.words.get(&text::nfc(word)).copied()
    }

    pub fn suffix_frequency(&self, suffix: &str) -> Option<u64> {
        let suffix = text::nfc(suffix);
        let class = self.classes.get(SUFFIX_CLASS)?;
        class
            .rules
            .iter()
            .find(|r| r.ending() == Some(suffix.as_str()))
            .map(|r| r.frequency)
    }

    fn classes_of(&self, stem: &str) -> Vec<&str> {
        let mut names: BTreeSet<&str> = BTreeSet::new();
        if let Some(named) = self.word_classes.get(stem) {
            names.extend(named.iter().map(String::as_str));
        }
        if let Some(raw) = self.word_flags.get(stem) {
            for flag in inflect::flags(raw, self.flag_mode) {
                if let Some((name, _)) = self.classes.get_key_value(flag.as_str()) {
                    names.insert(name.as_str());
                }
            }
        }
        for (name, class) in &self.classes {
            if class.open {
                names.insert(name.as_str());
            }
        }
        names
            .into_iter()
            .filter(|n| self.classes.contains_key(*n))
            .collect()
    }

    pub fn forms(&self, stem: &str) -> Vec<Form> {
        self.forms_of(stem, true)
    }

    fn forms_of(&self, stem: &str, open: bool) -> Vec<Form> {
        let stem = text::nfc(stem);
        let base = self.frequency(&stem).unwrap_or(1);
        let mut out: Vec<Form> = Vec::new();
        for name in self.classes_of(&stem) {
            let class = &self.classes[name];
            if !class.attached || (class.open && !open) {
                continue;
            }
            for rule in &class.rules {
                let (Some(ending), Some(form)) = (rule.ending(), rule.apply(&stem)) else {
                    continue;
                };
                if form != stem && !out.iter().any(|f| f.form == form) {
                    out.push(Form {
                        form,
                        stem: stem.clone(),
                        ending: ending.to_string(),
                        frequency: base,
                        weight: rule.frequency,
                    });
                }
            }
        }
        out.sort_by(|a, b| b.weight.cmp(&a.weight).then(a.form.cmp(&b.form)));
        out
    }

    pub fn analyse(&self, word: &str) -> Vec<Analysis> {
        let word = text::nfc(word);
        let mut out: Vec<Analysis> = Vec::new();
        for (name, class) in &self.classes {
            for rule in &class.rules {
                for (stem, ending) in rule.stems(&word) {
                    let stem = text::nfc(&stem);
                    let known = self.words.contains_key(&stem);
                    let entry = class.open || self.classes_of(&stem).contains(&name.as_str());
                    let fresh = !out.iter().any(|a| a.stem == stem && a.class == *name);
                    if known && entry && fresh {
                        out.push(Analysis {
                            stem,
                            class: name.clone(),
                            ending,
                        });
                    }
                }
            }
        }
        out.sort_by(|a, b| b.stem.len().cmp(&a.stem.len()).then(a.class.cmp(&b.class)));
        out
    }

    pub fn is_known(&self, word: &str) -> bool {
        self.frequency(word).is_some() || !self.analyse(word).is_empty()
    }

    pub fn complete_forms(&self, typed: &str, limit: usize) -> Vec<Form> {
        let typed = text::nfc(typed);
        let cuts: Vec<usize> = typed.char_indices().map(|(i, _)| i).skip(1).collect();
        let mut prefixes = vec![typed.as_str()];
        prefixes.extend(cuts.iter().rev().take(MAX_CUT).map(|&i| &typed[..i]));
        let mut out: Vec<Form> = Vec::new();
        for prefix in prefixes {
            for (stem, _) in self.complete(prefix, STEMS_PER_CUT) {
                if stem == typed {
                    continue;
                }
                for form in self.forms_of(stem, false).into_iter().take(FORMS_PER_STEM) {
                    let wanted = form.form.starts_with(typed.as_str()) && form.form != typed;
                    if wanted && !out.iter().any(|f| f.form == form.form) {
                        out.push(form);
                    }
                }
            }
        }
        out.sort_by(|a, b| {
            (b.frequency, b.weight)
                .cmp(&(a.frequency, a.weight))
                .then(a.form.cmp(&b.form))
        });
        out.truncate(limit);
        out
    }

    pub fn endings(&self, word: &str) -> Vec<Form> {
        self.forms(word)
    }

    pub fn ngram_frequency(&self, words: &[&str]) -> Option<u64> {
        let key: Vec<String> = words.iter().map(|w| text::nfc(w)).collect();
        self.ngrams.get(&key).copied()
    }

    pub fn complete(&self, prefix: &str, limit: usize) -> Vec<(&str, u64)> {
        let prefix = text::nfc(prefix);
        let start = Bound::Included(prefix.as_str());
        let mut found: Vec<(&str, u64)> = self
            .words
            .range::<str, _>((start, Bound::Unbounded))
            .take_while(|(word, _)| word.starts_with(&prefix))
            .map(|(word, frequency)| (word.as_str(), *frequency))
            .collect();
        found.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        found.truncate(limit);
        found
    }

    pub fn starting_with<'a>(
        &'a self,
        prefix: &'a str,
    ) -> impl Iterator<Item = (&'a str, u64)> + 'a {
        self.words
            .range::<str, _>((Bound::Included(prefix), Bound::Unbounded))
            .take_while(move |(word, _)| word.starts_with(prefix))
            .map(|(word, frequency)| (word.as_str(), *frequency))
    }

    pub fn next_words(&self, context: &[&str], limit: usize) -> Vec<(&str, u64)> {
        let context: Vec<String> = context.iter().map(|w| text::nfc(w)).collect();
        let mut found: Vec<(&str, u64)> = Vec::new();
        for k in (1..=context.len().min(MAX_CONTEXT)).rev() {
            let prefix = &context[context.len() - k..];
            let mut level: Vec<(&str, u64)> = self
                .ngrams
                .range::<[String], _>((Bound::Included(prefix), Bound::Unbounded))
                .take_while(|(words, _)| words.starts_with(prefix))
                .filter(|(words, _)| words.len() == k + 1)
                .map(|(words, frequency)| (words[k].as_str(), *frequency))
                .collect();
            level.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
            for (word, frequency) in level {
                if found.len() < limit && !found.iter().any(|(w, _)| *w == word) {
                    found.push((word, frequency));
                }
            }
        }
        found
    }

    pub fn words(&self) -> impl Iterator<Item = (&str, u64)> {
        self.words.iter().map(|(w, f)| (w.as_str(), *f))
    }

    pub fn ngrams(&self) -> impl Iterator<Item = (&[String], u64)> {
        self.ngrams.iter().map(|(w, f)| (w.as_slice(), *f))
    }
}

fn merge(map: &mut BTreeMap<String, u64>, pairs: Vec<(String, u64)>, typable: &BTreeSet<char>) {
    for (entry, frequency) in pairs {
        if fits(&entry, typable) {
            let count = map.entry(entry).or_insert(0);
            *count = count.saturating_add(frequency);
        }
    }
    prune(map);
}

fn prune<K: Ord + Clone>(map: &mut BTreeMap<K, u64>) {
    if map.len() <= LEXICON_MAX_ENTRIES {
        return;
    }
    let mut ranked: Vec<(K, u64)> = std::mem::take(map).into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    ranked.truncate(LEXICON_MAX_ENTRIES);
    *map = ranked.into_iter().collect();
}

fn fits(entry: &str, typable: &BTreeSet<char>) -> bool {
    !entry.is_empty() && text::nfd(entry).chars().all(|c| typable.contains(&c))
}

fn typable(layout: &Layout) -> BTreeSet<char> {
    let mut outputs: Vec<&str> = Vec::new();
    let swipe = layout.swipe_screens.iter().flat_map(|s| s.values());
    for screen in layout.screens.values().chain(swipe) {
        for key in &screen.keys {
            outputs.extend(key.text());
            if let Some(array) = &key.array {
                outputs.extend(array.elements.iter().map(String::as_str));
            }
        }
    }
    if let Some(physical) = &layout.physical {
        outputs.extend(physical.map.values().map(String::as_str));
    }
    outputs
        .iter()
        .flat_map(|output| text::nfd(output).chars().collect::<Vec<_>>())
        .collect()
}
