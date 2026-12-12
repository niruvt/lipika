use swarachakra_core::layout;
use swarachakra_core::limits;
use swarachakra_core::message::ids;
use swarachakra_core::settings;

type Errors = Vec<swarachakra_core::Message>;
type ParsedLayout = swarachakra_core::Parsed<layout::Layout>;

const MR: &[u8] = include_bytes!("fixtures/mr.toml");
const EN: &[u8] = include_bytes!("fixtures/en.toml");
const UR: &[u8] = include_bytes!("fixtures/ur.toml");
const KN: &[u8] = include_bytes!("fixtures/kn.toml");

const MINIMAL: &str = r#"format_version = 1

[layout]
id = "t"
name = "Test"
script = "Latn"

[screen.main]
keys = ["KEY"]
"#;

const PRECEDENCE: &str = r#"format_version = 1

[layout]
id = "t"
name = "Test"
script = "Latn"

[defaults]
array = "c"
swipeable = false

[array.c]
elements = ["1", "2", "3", "4"]

[array.d]
elements = ["5", "6", "7", "8"]

[key.k]
array = false
swipeable = false

[screen.main]
keys = ["a", "@k"]
array = "d"
swipeable = true

[screen.other]
keys = ["b"]
"#;

const SETTINGS: &str = r#"format_version = 1

[global]
ui_locales = ["mr", "en"]
incognito = false
chord_window_ms = 50
dead_zone = 0.25
hysteresis = 0.10
long_press_ms = 500
layout_order = ["mr", "en"]
enabled = ["mr"]
backspace_repeat_escalation = false

[layout.mr]
learning = false
suggestions = true
auto_space = false
swipe = false
backspace = "peel"
"#;

const INSIDE_RANGE: [&str; 8] = [
    "long_press_ms = 200",
    "long_press_ms = 1500",
    "chord_window_ms = 20",
    "chord_window_ms = 150",
    "dead_zone = 0",
    "dead_zone = 0.9",
    "hysteresis = 0.0",
    "hysteresis = 0.5",
];

const OUTSIDE_RANGE: [&str; 8] = [
    "long_press_ms = 199",
    "long_press_ms = 1501",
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

#[test]
fn fixtures_parse_without_warnings() {
    for bytes in [MR, EN, UR, KN] {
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
    let matras = &mr.arrays["deva_matras"];
    assert_eq!(matras.mode, layout::ArrayMode::Append);
    assert_eq!(matras.elements.len(), 10);
    let main = &mr.screens["main"];
    let a = main.key("a").expect("अ key");
    assert_eq!(a.text(), Some("अ"));
    let a_array = a.array.as_ref().expect("अ has an array");
    assert_eq!(a_array.mode, layout::ArrayMode::Replace);
    assert_eq!(a_array.elements[0], "");
    let consonant = main.key("क").expect("क key");
    assert_eq!(consonant.array.as_ref(), Some(matras));
    let quote = main.key("dquote").and_then(|k| k.array.as_ref());
    assert_eq!(quote.map(|q| q.elements.len()), Some(2));
    let nukta = main.key("nukta").expect("nukta key");
    let expected = layout::KeyContent::Defined("nukta".to_string());
    assert_eq!(nukta.content, expected);
    let opens = nukta.opens.as_ref().expect("nukta opens a screen");
    assert_eq!(opens.screen, "nukta");
    assert_eq!(opens.return_mode, layout::ScreenReturn::AfterOne);
    let bksp = main.key("bksp").expect("backspace key");
    assert_eq!(bksp.action, Some(layout::KeyAction::Backspace));
}

#[test]
fn latin_fixture_model() {
    let en = accept(EN).value;
    assert_eq!(en.script, "Latn");
    assert_eq!(en.arrays["latin_marks"].elements.len(), 4);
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
fn attribute_precedence_key_screen_defaults() {
    let parsed = accept(PRECEDENCE.as_bytes());
    let screens = &parsed.value.screens;
    let a = screens["main"].key("a").expect("a");
    let k = screens["main"].key("k").expect("k");
    let b = screens["other"].key("b").expect("b");
    let elements = |key: &layout::Key| key.array.as_ref().map(|r| r.elements.clone());
    assert_eq!(
        elements(a),
        Some(vec!["5".into(), "6".into(), "7".into(), "8".into()])
    );
    assert_eq!(elements(k), None);
    assert_eq!(
        elements(b),
        Some(vec!["1".into(), "2".into(), "3".into(), "4".into()])
    );
    assert!(a.swipeable && !k.swipeable && !b.swipeable);
}

#[test]
fn text_is_nfc_normalized() {
    let text = MINIMAL.replace("KEY", "e\u{301}");
    let parsed = accept(text.as_bytes());
    let key = &parsed.value.screens["main"].keys[0];
    let expected = layout::KeyContent::Text("\u{e9}".to_string());
    assert_eq!(key.content, expected);
    assert_eq!(key.id, "\u{e9}");
}

#[test]
fn positions_are_not_part_of_a_layout() {
    for field in ["width = 1.5", "shade = \"light\""] {
        let text = MINIMAL.replace("keys = [", &format!("{field}\nkeys = ["));
        assert_rejects(text.as_bytes(), ids::UNKNOWN_FIELD);
    }
    let rows = MINIMAL.replace("[screen.main]", "[[screen.main.row]]");
    assert_rejects(rows.as_bytes(), ids::UNKNOWN_FIELD);
    let gap = MINIMAL.replace("\"KEY\"", "\"KEY\", \"@gap\"");
    assert_rejects(gap.as_bytes(), ids::LAYOUT_UNDEFINED_KEY);
    let forward = MINIMAL.replace("\"KEY\"", "\"x\", \"y\"");
    let backward = MINIMAL.replace("\"KEY\"", "\"y\", \"x\"");
    let ids_of = |text: &str| {
        let screen = &accept(text.as_bytes()).value.screens["main"];
        let mut found: Vec<String> = screen.keys.iter().map(|k| k.id.clone()).collect();
        found.sort();
        found
    };
    assert_eq!(ids_of(&forward), ids_of(&backward));
}

#[test]
fn rejects_unknown_field() {
    let bytes = include_bytes!("fixtures/invalid/unknown-field.toml");
    assert_rejects(bytes, ids::UNKNOWN_FIELD);
}

#[test]
fn rejects_undefined_key() {
    let bytes = include_bytes!("fixtures/invalid/undefined-key.toml");
    assert_rejects(bytes, ids::LAYOUT_UNDEFINED_KEY);
}

#[test]
fn rejects_undefined_screen() {
    let bytes = include_bytes!("fixtures/invalid/undefined-screen.toml");
    assert_rejects(bytes, ids::LAYOUT_UNDEFINED_SCREEN);
}

#[test]
fn rejects_undefined_array() {
    let bytes = include_bytes!("fixtures/invalid/undefined-array.toml");
    assert_rejects(bytes, ids::LAYOUT_UNDEFINED_ARRAY);
}

#[test]
fn rejects_array_length() {
    let bytes = include_bytes!("fixtures/invalid/array-length.toml");
    assert_rejects(bytes, ids::LAYOUT_ARRAY_LENGTH);
}

#[test]
fn rejects_duplicate_key() {
    let bytes = include_bytes!("fixtures/invalid/duplicate-key.toml");
    assert_rejects(bytes, ids::LAYOUT_DUPLICATE_KEY);
}

#[test]
fn rejects_empty_screen() {
    let bytes = include_bytes!("fixtures/invalid/empty-screen.toml");
    assert_rejects(bytes, ids::LAYOUT_EMPTY_SCREEN);
}

#[test]
fn rejects_invalid_enum_value() {
    let bytes = include_bytes!("fixtures/invalid/invalid-enum.toml");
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
    assert_eq!(s.global.long_press_ms, 500);
    assert_eq!(s.global.layout_order, ["mr", "en"]);
    assert_eq!(s.global.enabled, Some(vec!["mr".to_string()]));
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
    assert_eq!(g.long_press_ms, 400);
    assert!(g.layout_order.is_empty() && g.enabled.is_none());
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
    let text = "format_version = 1\n[layout.mr]\nbackspace = \"x\"\n";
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

#[test]
fn layout_format_version_missing_or_unknown() {
    let missing = include_bytes!("fixtures/invalid/format-version-missing.toml");
    assert_rejects(missing, ids::FORMAT_VERSION_MISSING);
    let unknown = include_bytes!("fixtures/invalid/format-version-unknown.toml");
    assert_rejects(unknown, ids::FORMAT_VERSION_UNSUPPORTED);
}

#[test]
fn settings_format_version_missing_or_unknown() {
    let missing = settings::parse_settings(b"[global]\nincognito = true\n");
    assert_eq!(first_error(missing), ids::FORMAT_VERSION_MISSING);
    let unknown = settings::parse_settings(b"format_version = 7\n");
    assert_eq!(first_error(unknown), ids::FORMAT_VERSION_UNSUPPORTED);
}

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
    let ipa: Vec<_> = parsed
        .warnings
        .iter()
        .filter(|m| m.id == ids::LAYOUT_IPA_ABSENT_TEXT)
        .collect();
    assert_eq!(ipa.len(), 1);
    assert_eq!(ipa[0].get("text"), Some("zzz"));
}
