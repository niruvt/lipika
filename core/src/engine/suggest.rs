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

pub fn candidates(
    lexicon: &Lexicon,
    store: &Store,
    before: &str,
    picked: Option<&str>,
) -> Vec<Candidate> {
    if before.is_empty() {
        return Vec::new();
    }
    if let Some(word) = picked {
        let endings = endings(lexicon, store, word, " ");
        if !endings.is_empty() {
            return endings;
        }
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
        .map(|(w, _)| w.to_string());
    let mut known: Vec<(String, u64, u32)> = lexicon
        .complete(word, SUGGESTIONS + 1)
        .into_iter()
        .map(|(w, f)| (w.to_string(), f, store.word_count(w)))
        .collect();
    known.extend(
        lexicon
            .complete_forms(word, SUGGESTIONS + 1)
            .into_iter()
            .map(|f| {
                let learned = store.word_count(&f.stem);
                (f.form, f.frequency, learned)
            }),
    );
    known.sort_by(|a, b| b.2.cmp(&a.2).then(b.1.cmp(&a.1)).then(a.0.cmp(&b.0)));
    let mut completions: Vec<Candidate> = Vec::new();
    for full in learned.chain(known.into_iter().map(|(w, _, _)| w)) {
        if full != typed && !completions.iter().any(|c| c.shown == full) {
            completions.push(Candidate {
                shown: full.clone(),
                kind: SuggestionKind::Completion,
                delete: word.to_string(),
                commit: full,
            });
        }
    }
    let suffixes = if lexicon.is_known(word) || store.word_count(&typed) > 0 {
        endings(lexicon, store, &typed, "")
    } else {
        Vec::new()
    };
    alternate(completions, suffixes)
}

fn endings(lexicon: &Lexicon, store: &Store, word: &str, space: &str) -> Vec<Candidate> {
    let mut forms = lexicon.endings(word);
    forms.sort_by(|a, b| {
        let learned = |f: &crate::lexicon::Form| store.suffix_count(&f.stem, &f.ending);
        learned(b)
            .cmp(&learned(a))
            .then(b.weight.cmp(&a.weight))
            .then(a.form.cmp(&b.form))
    });
    forms
        .into_iter()
        .take(SUGGESTIONS)
        .map(|f| {
            let common = common_prefix(word, &f.form);
            Candidate {
                shown: format!("+{}", f.ending),
                kind: SuggestionKind::Suffix,
                delete: format!("{}{space}", &word[common..]),
                commit: f.form[common..].to_string(),
            }
        })
        .collect()
}

fn common_prefix(a: &str, b: &str) -> usize {
    a.char_indices()
        .zip(b.chars())
        .find(|((_, x), y)| x != y)
        .map_or_else(|| a.len().min(b.len()), |((i, _), _)| i)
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
