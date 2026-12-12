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

pub fn candidates(lexicon: &Lexicon, before: &str) -> Vec<Candidate> {
    if before.is_empty() {
        return Vec::new();
    }
    if before.ends_with(char::is_whitespace) {
        return next_words(lexicon, before);
    }
    let Some(word) = text::current_word(before) else {
        return Vec::new();
    };
    if !before.ends_with(word) {
        return Vec::new();
    }
    let completions: Vec<Candidate> = lexicon
        .complete(word, SUGGESTIONS + 1)
        .into_iter()
        .filter(|(full, _)| *full != text::nfc(word))
        .map(|(full, _)| Candidate {
            shown: full.to_string(),
            kind: SuggestionKind::Completion,
            delete: word.to_string(),
            commit: full.to_string(),
        })
        .collect();
    let suffixes: Vec<Candidate> = if lexicon.frequency(word).is_some() {
        lexicon
            .top_suffixes(SUGGESTIONS)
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

fn next_words(lexicon: &Lexicon, before: &str) -> Vec<Candidate> {
    let words = text::words(before);
    lexicon
        .next_words(&words, SUGGESTIONS)
        .into_iter()
        .map(|(word, _)| Candidate {
            shown: word.to_string(),
            kind: SuggestionKind::NextWord,
            delete: String::new(),
            commit: word.to_string(),
        })
        .collect()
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
