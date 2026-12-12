use icu_normalizer::ComposingNormalizerBorrowed;

use icu_properties::props::GeneralCategory;
use icu_properties::props::IndicSyllabicCategory as Insc;
use icu_properties::props::Script;

use icu_properties::CodePointMapData;

use icu_segmenter::options::WordBreakInvariantOptions;

use icu_segmenter::{GraphemeClusterSegmenter, WordSegmenter};

use crate::settings::BackspaceMode;

const VERSION_PROBES: [((u8, u8, u8), char); 5] = [
    ((18, 0, 0), '\u{18e00}'),
    ((17, 0, 0), '\u{16ea0}'),
    ((16, 0, 0), '\u{105c0}'),
    ((15, 1, 0), '\u{2ffc}'),
    ((15, 0, 0), '\u{11f00}'),
];

pub fn unicode_version() -> (u8, u8, u8) {
    let categories = CodePointMapData::<GeneralCategory>::new();
    for (version, probe) in VERSION_PROBES {
        if categories.get(probe) != GeneralCategory::Unassigned {
            return version;
        }
    }
    (14, 0, 0)
}

pub fn conjuncts_cluster<'a>(texts: impl IntoIterator<Item = &'a str>) -> bool {
    let mut viramas = Vec::new();
    let mut consonants = Vec::new();
    for text in texts {
        for c in text.chars() {
            let category = insc(c);
            if category == Insc::Virama && !viramas.contains(&c) {
                viramas.push(c);
            } else if category == Insc::Consonant && !consonants.contains(&c) {
                consonants.push(c);
            }
        }
    }
    let scripts = CodePointMapData::<Script>::new();
    for virama in viramas {
        let script = scripts.get(virama);
        let Some(&consonant) = consonants.iter().find(|c| scripts.get(**c) == script) else {
            continue;
        };
        let sample: String = [consonant, virama, consonant].iter().collect();
        if grapheme_boundaries(&sample).len() > 2 {
            return false;
        }
    }
    true
}

pub fn backspace_modes(grapheme_available: bool) -> Vec<BackspaceMode> {
    let mut modes = Vec::new();
    if grapheme_available {
        modes.push(BackspaceMode::Grapheme);
    } else {
        modes.push(BackspaceMode::Akshara);
    }
    modes.push(BackspaceMode::CodePoint);
    modes.push(BackspaceMode::Word);
    if grapheme_available {
        modes.push(BackspaceMode::Akshara);
    }
    modes.push(BackspaceMode::Peel);
    modes.push(BackspaceMode::LastInput);
    modes
}

pub fn nfc(text: &str) -> String {
    ComposingNormalizerBorrowed::new_nfc()
        .normalize(text)
        .into_owned()
}

pub fn delete_before(before_cursor: &str, mode: BackspaceMode) -> &str {
    if before_cursor.is_empty() {
        return before_cursor;
    }
    let start = match mode {
        BackspaceMode::Grapheme | BackspaceMode::LastInput => last_grapheme(before_cursor),
        BackspaceMode::CodePoint => last_code_point(before_cursor),
        BackspaceMode::Word => last_word(before_cursor),
        BackspaceMode::Akshara => last_akshara(before_cursor),
        BackspaceMode::Peel => peel(before_cursor),
    };
    &before_cursor[start..]
}

fn grapheme_boundaries(text: &str) -> Vec<usize> {
    let segmenter = GraphemeClusterSegmenter::new();
    segmenter.segment_str(text).collect()
}

fn last_grapheme(text: &str) -> usize {
    let boundaries = grapheme_boundaries(text);
    boundaries.iter().rev().nth(1).copied().unwrap_or(0)
}

fn last_code_point(text: &str) -> usize {
    text.char_indices().next_back().map_or(0, |(i, _)| i)
}

fn last_word(text: &str) -> usize {
    let options = WordBreakInvariantOptions::default();
    let segmenter = WordSegmenter::new_for_non_complex_scripts(options);
    let mut breaks = segmenter.segment_str(text);
    let mut previous = 0;
    let mut last_segment = 0;
    let mut last_word = None;
    while let Some(end) = breaks.next() {
        if end > previous {
            if breaks.is_word_like() {
                last_word = Some(previous);
            }
            last_segment = previous;
        }
        previous = end;
    }
    last_word.unwrap_or(last_segment)
}

fn last_akshara(text: &str) -> usize {
    let boundaries = grapheme_boundaries(text);
    let mut start = 0;
    for &boundary in boundaries.iter().rev().skip(1) {
        start = boundary;
        if !joins_across(text, boundary) {
            break;
        }
    }
    start
}

fn joins_across(text: &str, at: usize) -> bool {
    let (before, after) = text.split_at(at);
    let mut previous = before.chars().rev();
    let mut last = previous.next();
    if last.is_some_and(|c| insc(c) == Insc::Joiner) {
        last = previous.next();
    }
    let next = after.chars().next();
    last.is_some_and(is_stacker) && next.is_some_and(|c| insc(c) == Insc::Consonant)
}

fn peel(text: &str) -> usize {
    let mut start = last_code_point(text);
    while let Some((i, c)) = text[..start].char_indices().next_back() {
        if !is_dangling(c) {
            break;
        }
        start = i;
    }
    start
}

fn is_dangling(c: char) -> bool {
    let category = insc(c);
    is_stacker(c) || category == Insc::Joiner || category == Insc::NonJoiner
}

fn is_stacker(c: char) -> bool {
    let category = insc(c);
    category == Insc::Virama || category == Insc::InvisibleStacker
}

fn insc(c: char) -> Insc {
    CodePointMapData::<Insc>::new().get(c)
}
