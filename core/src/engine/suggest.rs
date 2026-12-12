use crate::learn::Store;
use crate::lexicon::Lexicon;
use crate::state::{Suggestion, SuggestionKind};
use crate::text;

pub const SUGGESTIONS: usize = 16;
pub const CONVERSIONS: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub shown: String,
    pub kind: SuggestionKind,
    pub delete: String,
    pub commit: String,
}

impl Candidate {
    pub fn conversion(candidate: String) -> Self {
        Self {
            shown: candidate.clone(),
            kind: SuggestionKind::Conversion,
            delete: String::new(),
            commit: candidate,
        }
    }

    pub fn suggestion(&self) -> Suggestion {
        Suggestion {
            text: self.shown.clone(),
            kind: self.kind,
        }
    }
}

pub fn candidates(lexicon: &Lexicon, store: &Store, before: &str) -> Vec<Candidate> {
    if before.is_empty() {
        return Vec::new();
    }
    if before.ends_with(char::is_whitespace) {
        return next_words(lexicon, store, before);
    }
    let Some(word) = text::current_word(before) else {
        return Vec::new();
    };
    if !before.ends_with(word) {
        return Vec::new();
    }
    let typed = text::nfc(word);
    let learned = store
        .completions(&typed, SUGGESTIONS + 1)
        .into_iter()
        .map(|(w, _)| w);
    let known = lexicon
        .complete(word, SUGGESTIONS + 1)
        .into_iter()
        .map(|(w, _)| w);
    let mut completions: Vec<Candidate> = Vec::new();
    for full in learned.chain(known) {
        if full != typed && !completions.iter().any(|c| c.shown == full) {
            completions.push(Candidate {
                shown: full.to_string(),
                kind: SuggestionKind::Completion,
                delete: word.to_string(),
                commit: full.to_string(),
            });
        }
    }
    let suffixes: Vec<Candidate> =
        if lexicon.frequency(word).is_some() || store.word_count(&typed) > 0 {
            let mut ranked = lexicon.top_suffixes(SUGGESTIONS);
            ranked.sort_by_key(|(suffix, _)| std::cmp::Reverse(store.suffix_count(&typed, suffix)));
            ranked
                .into_iter()
                .map(|(suffix, _)| Candidate {
                    shown: text::nfc(&format!("{word}{suffix}")),
                    kind: SuggestionKind::Suffix,
                    delete: String::new(),
                    commit: suffix.to_string(),
                })
                .collect()
        } else {
            Vec::new()
        };
    alternate(completions, suffixes)
}

fn next_words(lexicon: &Lexicon, store: &Store, before: &str) -> Vec<Candidate> {
    let words = text::words(before);
    let learned: Vec<&str> = words
        .last()
        .map(|last| store.next_words(&text::nfc(last), SUGGESTIONS))
        .unwrap_or_default()
        .into_iter()
        .map(|(w, _)| w)
        .collect();
    let supplied = lexicon
        .next_words(&words, SUGGESTIONS)
        .into_iter()
        .map(|(w, _)| w);
    let mut out: Vec<Candidate> = Vec::new();
    for word in learned.into_iter().chain(supplied) {
        if out.len() < SUGGESTIONS && !out.iter().any(|c| c.shown == word) {
            out.push(Candidate {
                shown: word.to_string(),
                kind: SuggestionKind::NextWord,
                delete: String::new(),
                commit: word.to_string(),
            });
        }
    }
    out
}

fn alternate(first: Vec<Candidate>, second: Vec<Candidate>) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = Vec::new();
    let mut a = first.into_iter();
    let mut b = second.into_iter();
    loop {
        let (x, y) = (a.next(), b.next());
        if x.is_none() && y.is_none() {
            break;
        }
        for c in [x, y].into_iter().flatten() {
            if out.len() < SUGGESTIONS && !out.iter().any(|o| o.shown == c.shown) {
                out.push(c);
            }
        }
    }
    out
}
