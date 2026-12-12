mod compiled;
mod read;

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;

use crate::layout::{Layout, WordFormat, WordRole};
use crate::limits::LEXICON_MAX_ENTRIES;
use crate::message::Message;
use crate::text;

pub use compiled::{compile, load};
pub use read::read_source;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lexicon {
    words: BTreeMap<String, u64>,
    suffixes: BTreeMap<String, u64>,
    ngrams: BTreeMap<Vec<String>, u64>,
}

impl Lexicon {
    pub fn add(
        &mut self,
        layout: &Layout,
        format: WordFormat,
        role: WordRole,
        bytes: &[u8],
    ) -> Result<(), Vec<Message>> {
        let pairs = read_source(format, bytes)?;
        let typable = typable(layout);
        match role {
            WordRole::Words => merge(&mut self.words, pairs, &typable),
            WordRole::Suffixes => merge(&mut self.suffixes, pairs, &typable),
            WordRole::Ngrams => {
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
        self.words.is_empty() && self.suffixes.is_empty() && self.ngrams.is_empty()
    }

    pub fn frequency(&self, word: &str) -> Option<u64> {
        self.words.get(&text::nfc(word)).copied()
    }

    pub fn suffix_frequency(&self, suffix: &str) -> Option<u64> {
        self.suffixes.get(&text::nfc(suffix)).copied()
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

    pub fn words(&self) -> impl Iterator<Item = (&str, u64)> {
        self.words.iter().map(|(w, f)| (w.as_str(), *f))
    }

    pub fn suffixes(&self) -> impl Iterator<Item = (&str, u64)> {
        self.suffixes.iter().map(|(w, f)| (w.as_str(), *f))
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
