use icu_normalizer::{ComposingNormalizerBorrowed, DecomposingNormalizerBorrowed};

use icu_casemap::options::TitlecaseOptions;
use icu_casemap::CaseMapper;

use icu_locale_core::langid;

use icu_properties::props::GeneralCategory;
use icu_properties::props::IndicSyllabicCategory as Insc;
use icu_properties::props::{DefaultIgnorableCodePoint, LineBreak, Script};

use icu_properties::{CodePointMapData, CodePointSetData};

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

pub fn nfd(text: &str) -> String {
    DecomposingNormalizerBorrowed::new_nfd()
        .normalize(text)
        .into_owned()
}

pub fn current_word(text: &str) -> Option<&str> {
    let segmenter = WordSegmenter::new_lstm(WordBreakInvariantOptions::default());
    let mut previous = 0;
    let mut found = None;
    for end in segmenter.segment_str(text) {
        if end > previous {
            let segment = &text[previous..end];
            found = is_wordish(segment).then_some(segment);
        }
        previous = end;
    }
    found
}

fn is_wordish(segment: &str) -> bool {
    let categories = CodePointMapData::<GeneralCategory>::new();
    segment.chars().any(|c| {
        matches!(
            categories.get(c),
            GeneralCategory::UppercaseLetter
                | GeneralCategory::LowercaseLetter
                | GeneralCategory::TitlecaseLetter
                | GeneralCategory::ModifierLetter
                | GeneralCategory::OtherLetter
                | GeneralCategory::NonspacingMark
                | GeneralCategory::SpacingMark
                | GeneralCategory::EnclosingMark
                | GeneralCategory::DecimalNumber
                | GeneralCategory::LetterNumber
                | GeneralCategory::OtherNumber
        )
    })
}

pub fn words(text: &str) -> Vec<&str> {
    let segmenter = WordSegmenter::new_lstm(WordBreakInvariantOptions::default());
    let mut found = Vec::new();
    let mut previous = 0;
    for end in segmenter.segment_str(text) {
        if end > previous && is_wordish(&text[previous..end]) {
            found.push(&text[previous..end]);
        }
        previous = end;
    }
    found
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

pub fn attaches_to_previous(text: &str) -> bool {
    let Some(c) = text.chars().next() else {
        return false;
    };
    let category = CodePointMapData::<GeneralCategory>::new().get(c);
    let mark = matches!(
        category,
        GeneralCategory::NonspacingMark
            | GeneralCategory::SpacingMark
            | GeneralCategory::EnclosingMark
    );
    let class = CodePointMapData::<LineBreak>::new().get(c);
    let closing = matches!(
        class,
        LineBreak::CL | LineBreak::CP | LineBreak::EX | LineBreak::IS
    ) || (class == LineBreak::QU && category == GeneralCategory::FinalPunctuation);
    mark || closing
}

pub fn last_cluster(text: &str) -> usize {
    last_grapheme(text)
}

pub fn is_conjunct(cluster: &str) -> bool {
    let chars: Vec<char> = cluster.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if insc(c) != Insc::Consonant {
            continue;
        }
        let mut j = i + 1;
        if !chars.get(j).is_some_and(|&v| is_stacker(v)) {
            continue;
        }
        j += 1;
        while chars.get(j).is_some_and(|&v| insc(v) == Insc::Joiner) {
            j += 1;
        }
        if chars.get(j).is_some_and(|&v| insc(v) == Insc::Consonant) {
            return true;
        }
    }
    false
}

pub fn is_standard(cluster: &str, standard: &[String]) -> bool {
    standard.iter().any(|s| {
        cluster
            .strip_prefix(s.as_str())
            .is_some_and(|rest| !rest.chars().any(|c| insc(c) == Insc::Consonant))
    })
}

pub fn is_invisible(c: char) -> bool {
    matches!(c, '\u{200C}' | '\u{200D}' | '\u{034F}' | '\u{FE00}'..='\u{FE0F}' | '\u{180B}'..='\u{180F}')
}

pub fn choice_units<'a>(cluster: &'a str, standard: &[String]) -> Vec<&'a str> {
    let mut units = Vec::new();
    let mut i = 0;
    while i < cluster.len() {
        let rest = &cluster[i..];
        let conjunct = standard
            .iter()
            .filter(|s| !s.is_empty() && rest.starts_with(s.as_str()))
            .map(String::len)
            .max();
        let mut end = i + conjunct.unwrap_or_else(|| rest.chars().next().map_or(1, char::len_utf8));
        while let Some(c) = cluster[end..].chars().next() {
            if !is_invisible(c) {
                break;
            }
            end += c.len_utf8();
        }
        units.push(&cluster[i..end]);
        i = end;
    }
    units
}

pub fn last_unit(text: &str) -> usize {
    let mut start = last_code_point(text);
    while start > 0 && text[start..].chars().next().is_some_and(is_invisible) {
        start = last_code_point(&text[..start]);
    }
    start
}

pub fn first_cluster(text: &str) -> &str {
    let end = grapheme_boundaries(text).get(1).copied().unwrap_or(0);
    &text[..end]
}

pub fn cluster_count(text: &str) -> usize {
    grapheme_boundaries(text).len().saturating_sub(1)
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
    let segmenter = WordSegmenter::new_lstm(WordBreakInvariantOptions::default());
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaseTransform {
    Uppercase,
    Lowercase,
    Titlecase,
}

impl CaseTransform {
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "uppercase" => Some(Self::Uppercase),
            "lowercase" => Some(Self::Lowercase),
            "titlecase" => Some(Self::Titlecase),
            _ => None,
        }
    }
}

pub fn case_transform(text: &str, transform: CaseTransform) -> String {
    let mapper = CaseMapper::new();
    let root = langid!("und");
    let mapped = match transform {
        CaseTransform::Uppercase => mapper.uppercase_to_string(text, &root),
        CaseTransform::Lowercase => mapper.lowercase_to_string(text, &root),
        CaseTransform::Titlecase => {
            let options = TitlecaseOptions::default();
            mapper.titlecase_segment_with_only_case_data_to_string(text, &root, options)
        }
    };
    nfc(&mapped)
}

pub fn is_mark(c: char) -> bool {
    matches!(
        CodePointMapData::<GeneralCategory>::new().get(c),
        GeneralCategory::NonspacingMark
            | GeneralCategory::SpacingMark
            | GeneralCategory::EnclosingMark
    )
}

pub fn starts_with_mark(text: &str) -> bool {
    text.chars().next().is_some_and(is_mark)
}

pub fn unpronounceable(text: &str) -> bool {
    let ignorable = CodePointSetData::new::<DefaultIgnorableCodePoint>();
    !text.is_empty() && text.chars().all(|c| is_mark(c) || ignorable.contains(c))
}
