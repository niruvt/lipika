use swarachakra_core::settings::BackspaceMode;
use swarachakra_core::text;

const SCHOOL: &str = "स्कूल";
const KANNADA_LAKSHMI: &str = "ಲಕ್ಷ್ಮಿ";
const DEVANAGARI_WORDS: [&str; 5] = [
    SCHOOL,
    "क्षत्रिय",
    "पत्नी",
    "क्\u{200d}ष",
    "हिन्दी",
];

fn deletions(start: &str, mode: BackspaceMode) -> Vec<String> {
    let mut text = start.to_string();
    let mut deleted = Vec::new();
    while !text.is_empty() {
        let gone = text::delete_before(&text, mode).to_string();
        assert!(!gone.is_empty(), "nothing deleted from {text}");
        text.truncate(text.len() - gone.len());
        deleted.push(gone);
    }
    deleted
}

fn remaining(start: &str, mode: BackspaceMode) -> Vec<String> {
    let mut text = start.to_string();
    let mut left = Vec::new();
    while !text.is_empty() {
        let gone = text::delete_before(&text, mode).len();
        text.truncate(text.len() - gone);
        left.push(text.clone());
    }
    left
}

#[test]
fn grapheme_keeps_the_conjunct_together() {
    assert_eq!(deletions(SCHOOL, BackspaceMode::Grapheme), ["ल", "स्कू"]);
}

#[test]
fn code_point_deletes_one_code_point() {
    let expected = ["ल", "\u{942}", "क", "\u{94d}", "स"];
    assert_eq!(deletions(SCHOOL, BackspaceMode::CodePoint), expected);
}

#[test]
fn peel_never_leaves_a_dangling_virama() {
    let expected = ["स्कू", "स्क", "स", ""];
    assert_eq!(remaining(SCHOOL, BackspaceMode::Peel), expected);
}

#[test]
fn peel_removes_dangling_joiners() {
    let text = "क्\u{200d}ष";
    let expected = "्\u{200d}ष";
    assert_eq!(text::delete_before(text, BackspaceMode::Peel), expected);
}

#[test]
fn word_deletes_the_whole_word() {
    assert_eq!(text::delete_before(SCHOOL, BackspaceMode::Word), SCHOOL);
    let sentence = "नमस्ते स्कूल";
    assert_eq!(text::delete_before(sentence, BackspaceMode::Word), SCHOOL);
    let trailing = "नमस्ते स्कूल ";
    let expected = "स्कूल ";
    assert_eq!(text::delete_before(trailing, BackspaceMode::Word), expected);
    assert_eq!(text::delete_before("  ", BackspaceMode::Word), "  ");
}

#[test]
fn akshara_equals_grapheme_for_devanagari() {
    for word in DEVANAGARI_WORDS {
        let akshara = deletions(word, BackspaceMode::Akshara);
        let grapheme = deletions(word, BackspaceMode::Grapheme);
        assert_eq!(akshara, grapheme, "{word}");
    }
}

#[test]
fn akshara_groups_syllables_outside_the_conjunct_rule() {
    let grapheme = deletions(KANNADA_LAKSHMI, BackspaceMode::Grapheme);
    assert_eq!(grapheme, ["ಮಿ", "ಷ್", "ಕ್", "ಲ"]);
    let akshara = deletions(KANNADA_LAKSHMI, BackspaceMode::Akshara);
    assert_eq!(akshara, ["ಕ್ಷ್ಮಿ", "ಲ"]);
}

#[test]
fn last_input_falls_back_to_the_default_mode() {
    let fallback = deletions(SCHOOL, BackspaceMode::LastInput);
    assert_eq!(fallback, deletions(SCHOOL, BackspaceMode::Grapheme));
}

#[test]
fn empty_text_deletes_nothing() {
    assert_eq!(text::delete_before("", BackspaceMode::Grapheme), "");
}

#[test]
fn unicode_version_comes_from_the_icu4x_data() {
    assert!(text::unicode_version() >= (17, 0, 0));
}

#[test]
fn other_normalization_forms_become_nfc() {
    assert_eq!(text::nfc("e\u{301}"), "\u{e9}");
    assert_eq!(text::nfc("\u{1100}\u{1161}"), "\u{ac00}");
    assert_eq!(text::nfc("\u{958}"), "\u{915}\u{93c}");
    assert_eq!(text::nfc("\u{915}\u{93c}"), "\u{915}\u{93c}");
    assert_eq!(text::nfc(SCHOOL), SCHOOL);
}
