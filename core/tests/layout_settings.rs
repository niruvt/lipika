//! Acceptance tests 1–3 (spec §13): layout and settings parsing.

use swarachakra_core::layout;
use swarachakra_core::limits;
use swarachakra_core::message::ids;
use swarachakra_core::settings;

type Errors = Vec<swarachakra_core::Message>;
type ParsedLayout = swarachakra_core::Parsed<layout::Layout>;

const MR: &[u8] = include_bytes!("../../layouts/mr.toml");
const EN: &[u8] = include_bytes!("../../layouts/en.toml");
const UR: &[u8] = include_bytes!("../../layouts/ur.toml");

const MINIMAL: &str = r#"format_version = 1

[layout]
id = "t"
name = "Test"
script = "Latn"

[[screen.main.row]]
keys = ["KEY"]
"#;

const PRECEDENCE: &str = r#"format_version = 1

[layout]
id = "t"
name = "Test"
script = "Latn"

[defaults]
chakra = "c"
width = 1.0
shade = "from-defaults"
swipeable = false

[chakra.c]
directions = 4
ring = ["1", "2", "3", "4"]
physical = { n = 0, ne = 0, e = 1, se = 1, s = 2, sw = 2, w = 3, nw = 3 }

[key.k]
width = 3.0
chakra = false

[[screen.main.row]]
keys = ["a", "@k"]
width = 2.0
shade = "from-row"

[[screen.main.row]]
keys = ["b"]
"#;

const TIES: &str = r#"format_version = 1

[layout]
id = "t"
name = "Test"
script = "Latn"

[defaults]
chakra = "twelve"

[chakra.twelve]
directions = 12
ring = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"]

[[screen.main.row]]
keys = ["x"]
"#;

const SETTINGS: &str = r#"format_version = 1

[global]
ui_locales = ["mr", "en"]
incognito = false
chord_window_ms = 50
dead_zone = 0.25
hysteresis = 0.10
backspace = "grapheme"
backspace_repeat_escalation = false

[layout.mr]
learning = false
suggestions = true
auto_space = false
swipe = false
backspace = "peel"
"#;

const INSIDE_RANGE: [&str; 6] = [
    "chord_window_ms = 20",
    "chord_window_ms = 150",
    "dead_zone = 0",
    "dead_zone = 0.9",
    "hysteresis = 0.0",
    "hysteresis = 0.5",
];

const OUTSIDE_RANGE: [&str; 6] = [
    "chord_window_ms = 19",
    "chord_window_ms = 151",
    "dead_zone = -0.1",
    "dead_zone = 0.95",
    "hysteresis = -0.01",
    "hysteresis = 0.6",
];

fn accept(bytes: &[u8]) -> ParsedLayout {
    match layout::parse_layout(bytes) {
        Ok(parsed) => parsed,
        Err(errors) => panic!("layout rejected: {errors:?}"),
    }
}

fn accept_settings(text: &str) -> settings::Settings {
    match settings::parse_settings(text.as_bytes()) {
        Ok(parsed) => parsed.value,
        Err(errors) => panic!("settings rejected: {errors:?}"),
    }
}

fn first_error<T>(result: Result<T, Errors>) -> &'static str {
    match result {
        Ok(_) => panic!("file was accepted"),
        Err(errors) => errors[0].id,
    }
}

fn warning_ids(parsed: &ParsedLayout) -> Vec<&'static str> {
    parsed.warnings.iter().map(|m| m.id).collect()
}

fn assert_rejects(bytes: &[u8], id: &str) {
    let found: Vec<&str> = match layout::parse_layout(bytes) {
        Ok(_) => panic!("layout was accepted, expected {id}"),
        Err(errors) => errors.iter().map(|m| m.id).collect(),
    };
    assert!(found.contains(&id), "expected {id}, got {found:?}");
}

// Test 1: fixtures parse, each rejection rule fails, precedence holds.

#[test]
fn fixtures_parse_without_warnings() {
    for bytes in [MR, EN, UR] {
        let warnings = warning_ids(&accept(bytes));
        assert!(warnings.is_empty(), "{warnings:?}");
    }
}

#[test]
fn marathi_fixture_model() {
    let mr = accept(MR).value;
    assert_eq!(mr.id, "mr");
    assert_eq!(mr.script, "Deva");
    assert_eq!(mr.direction, layout::TextDirection::Ltr);
    assert!(!mr.swipe_allowed);
    assert!(mr.swipe_screens.is_none());
    assert_eq!(mr.word_sources.len(), 3);
    let slots = mr.chakras["deva_matras"].physical;
    assert_eq!(slots, [0, 1, 2, 3, 4, 5, 6, 7]);
    let main = &mr.screens["main"];
    let consonant = &main.rows[0].keys[0];
    assert_eq!(consonant.chakra.as_deref(), Some("deva_matras"));
    let vowel = &main.rows[1].keys[0];
    assert_eq!(vowel.chakra, None);
    let nukta = &main.rows[2].keys[1];
    let expected = layout::KeyContent::Defined("nukta".to_string());
    assert_eq!(nukta.content, expected);
    let opens = nukta.opens.as_ref().expect("nukta opens a screen");
    assert_eq!(opens.screen, "nukta");
    assert_eq!(opens.return_mode, layout::ScreenReturn::AfterOne);
    let bksp = &main.rows[2].keys[3];
    assert_eq!(bksp.action, Some(layout::KeyAction::Backspace));
}

#[test]
fn latin_fixture_model() {
    let en = accept(EN).value;
    assert_eq!(en.script, "Latn");
    let slots = en.chakras["latin_marks"].physical;
    assert_eq!(slots, [0, 0, 1, 1, 2, 2, 3, 3]);
    let physical = en.physical.expect("physical section");
    assert_eq!(physical.source, layout::PhysicalSource::Os);
}

#[test]
fn urdu_fixture_has_both_arrangements() {
    let ur = accept(UR).value;
    assert_eq!(ur.direction, layout::TextDirection::Rtl);
    assert!(ur.swipe_allowed);
    let swipe = ur.swipe_screens.expect("swipe_screen arrangement");
    assert!(swipe.contains_key("main"));
    assert!(ur.screens.contains_key("main"));
}

#[test]
fn attribute_precedence_key_row_defaults() {
    let parsed = accept(PRECEDENCE.as_bytes());
    let main = &parsed.value.screens["main"];
    let a = &main.rows[0].keys[0];
    let k = &main.rows[0].keys[1];
    let b = &main.rows[1].keys[0];
    // Width: key > row > defaults.
    assert!(k.width == 3.0 && a.width == 2.0 && b.width == 1.0);
    // Shade: row > defaults.
    assert_eq!(a.shade.as_deref(), Some("from-row"));
    assert_eq!(k.shade.as_deref(), Some("from-row"));
    assert_eq!(b.shade.as_deref(), Some("from-defaults"));
    // Chakra: key (false) > defaults.
    assert_eq!(k.chakra, None);
    assert_eq!(a.chakra.as_deref(), Some("c"));
    // Swipeable: defaults only.
    assert!(!a.swipeable && !k.swipeable && !b.swipeable);
}

#[test]
fn text_is_nfc_normalized() {
    let text = MINIMAL.replace("KEY", "e\u{301}");
    let parsed = accept(text.as_bytes());
    let key = &parsed.value.screens["main"].rows[0].keys[0];
    let expected = layout::KeyContent::Text("\u{e9}".to_string());
    assert_eq!(key.content, expected);
}

#[test]
fn direction_ties_warn_and_go_clockwise() {
    let parsed = accept(TIES.as_bytes());
    assert_eq!(warning_ids(&parsed), [ids::LAYOUT_DIRECTION_TIE; 4]);
    let slots = parsed.value.chakras["twelve"].physical;
    assert_eq!(slots, [0, 2, 3, 5, 6, 8, 9, 11]);
}

#[test]
fn very_wide_row_warns() {
    let keys = ["x"; 13].join("\", \"");
    let text = MINIMAL.replace("KEY", &keys);
    let parsed = accept(text.as_bytes());
    assert_eq!(warning_ids(&parsed), [ids::LAYOUT_ROW_TOO_WIDE]);
}

#[test]
fn rejects_unknown_field() {
    let bytes = include_bytes!("../../layouts/invalid/unknown-field.toml");
    assert_rejects(bytes, ids::UNKNOWN_FIELD);
}

#[test]
fn rejects_undefined_key() {
    let bytes = include_bytes!("../../layouts/invalid/undefined-key.toml");
    assert_rejects(bytes, ids::LAYOUT_UNDEFINED_KEY);
}

#[test]
fn rejects_undefined_screen() {
    let bytes = include_bytes!("../../layouts/invalid/undefined-screen.toml");
    assert_rejects(bytes, ids::LAYOUT_UNDEFINED_SCREEN);
}

#[test]
fn rejects_undefined_chakra() {
    let bytes = include_bytes!("../../layouts/invalid/undefined-chakra.toml");
    assert_rejects(bytes, ids::LAYOUT_UNDEFINED_CHAKRA);
}

#[test]
fn rejects_ring_length() {
    let bytes = include_bytes!("../../layouts/invalid/ring-length.toml");
    assert_rejects(bytes, ids::LAYOUT_RING_LENGTH);
}

#[test]
fn rejects_empty_row() {
    let bytes = include_bytes!("../../layouts/invalid/empty-row.toml");
    assert_rejects(bytes, ids::LAYOUT_EMPTY_ROW);
}

#[test]
fn rejects_empty_screen() {
    let bytes = include_bytes!("../../layouts/invalid/empty-screen.toml");
    assert_rejects(bytes, ids::LAYOUT_EMPTY_SCREEN);
}

#[test]
fn rejects_invalid_enum_value() {
    let bytes = include_bytes!("../../layouts/invalid/invalid-enum.toml");
    assert_rejects(bytes, ids::INVALID_VALUE);
}

#[test]
fn layout_size_limit() {
    let mut big = MR.to_vec();
    big.resize(limits::LAYOUT_FILE_MAX_BYTES, b' ');
    accept(&big);
    big.push(b' ');
    assert_rejects(&big, ids::FILE_TOO_LARGE);
}

#[test]
fn settings_example_parses() {
    let s = accept_settings(SETTINGS);
    assert_eq!(s.global.ui_locales, ["mr", "en"]);
    assert_eq!(s.global.chord_window_ms, 50);
    assert_eq!(s.global.backspace, settings::BackspaceMode::Grapheme);
    let mr = &s.layouts["mr"];
    assert!(mr.suggestions && !mr.learning);
    assert_eq!(mr.backspace, Some(settings::BackspaceMode::Peel));
}

#[test]
fn settings_defaults_apply() {
    let s = accept_settings("format_version = 1\n");
    assert_eq!(s, settings::Settings::default());
    let g = &s.global;
    assert!(!g.incognito && !g.backspace_repeat_escalation);
    assert_eq!(g.backspace, settings::BackspaceMode::Grapheme);
}

#[test]
fn settings_ranges_are_enforced() {
    for line in INSIDE_RANGE {
        accept_settings(&format!("format_version = 1\n[global]\n{line}\n"));
    }
    for line in OUTSIDE_RANGE {
        let text = format!("format_version = 1\n[global]\n{line}\n");
        let result = settings::parse_settings(text.as_bytes());
        assert_eq!(first_error(result), ids::OUT_OF_RANGE, "{line}");
    }
}

#[test]
fn settings_reject_unknown_fields_and_values() {
    let unknown = settings::parse_settings(b"format_version = 1\ncolour = 1\n");
    assert_eq!(first_error(unknown), ids::UNKNOWN_FIELD);
    let text = "format_version = 1\n[global]\nbackspace = \"x\"\n";
    let mode = settings::parse_settings(text.as_bytes());
    assert_eq!(first_error(mode), ids::INVALID_VALUE);
}

#[test]
fn settings_size_limit() {
    let mut big = b"format_version = 1\n".to_vec();
    big.resize(limits::SETTINGS_FILE_MAX_BYTES + 1, b' ');
    let result = settings::parse_settings(&big);
    assert_eq!(first_error(result), ids::FILE_TOO_LARGE);
}

// Test 2: missing or unknown format_version is rejected.

#[test]
fn layout_format_version_missing_or_unknown() {
    let missing = include_bytes!("../../layouts/invalid/format-version-missing.toml");
    assert_rejects(missing, ids::FORMAT_VERSION_MISSING);
    let unknown = include_bytes!("../../layouts/invalid/format-version-unknown.toml");
    assert_rejects(unknown, ids::FORMAT_VERSION_UNSUPPORTED);
}

#[test]
fn settings_format_version_missing_or_unknown() {
    let missing = settings::parse_settings(b"[global]\nincognito = true\n");
    assert_eq!(first_error(missing), ids::FORMAT_VERSION_MISSING);
    let unknown = settings::parse_settings(b"format_version = 7\n");
    assert_eq!(first_error(unknown), ids::FORMAT_VERSION_UNSUPPORTED);
}

// Test 3: [ipa] is optional; IPA for absent text only warns.

#[test]
fn ipa_is_optional_and_changes_nothing() {
    let with = accept(MR);
    let text = std::str::from_utf8(MR).expect("UTF-8 fixture");
    let cut = text.find("[ipa]").expect("fixture has [ipa]");
    let without = accept(&MR[..cut]);
    assert_eq!(with.value.ipa["च"], ["ʧ", "ʦ"]);
    assert!(without.value.ipa.is_empty());
    let mut stripped = with.value.clone();
    stripped.ipa.clear();
    assert_eq!(stripped, without.value);
    assert_eq!(with.warnings, without.warnings);
}

#[test]
fn ipa_for_absent_text_warns() {
    let mut text = String::from_utf8(MR.to_vec()).expect("UTF-8 fixture");
    text.push_str("\"zzz\" = \"z\"\n");
    let parsed = accept(text.as_bytes());
    assert_eq!(warning_ids(&parsed), [ids::LAYOUT_IPA_ABSENT_TEXT]);
    let warning = &parsed.warnings[0];
    assert_eq!(warning.get("text"), Some("zzz"));
}
