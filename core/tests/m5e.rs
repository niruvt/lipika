use swarachakra_core::engine::*;
use swarachakra_core::layout;
use swarachakra_core::message::ids;
use swarachakra_core::text;

const MR: &[u8] = include_bytes!("fixtures/mr.toml");
const ONE: &[u8] = b"format_version = 1\nlayouts = [\"x.toml\"]\n";
const DEFAULTS: &str = "format_version = 1\n";
const MARATHI_UI: &str = "format_version = 1\n[global]\nui_locales = [\"mr\"]\n";
const KEY_SIZE: f32 = 100.0;
const KEYBOARD: RectPx = RectPx {
    x: 0.0,
    y: 0.0,
    width: 2000.0,
    height: 600.0,
};

const CASED: &str = r#"format_version = 1
[layout]
id = "c"
name = "Cased"
script = "Latn"

[key.shift]
opens = { screen = "shifted" }

[screen.main]
keys = ["a", "ß", "ǆ", "1", "!", "@shift"]

[screen.shifted]
generate = { base = "main", transform = "uppercase" }

[screen.title]
generate = { base = "main", keys = "$letters", transform = "titlecase" }

[groups]
letters = ["ǆ"]
"#;

const SPOKEN: &str = r#"format_version = 1
[layout]
id = "s"
name = "S"
script = "Deva"

[defaults]
array = "m"

[array.m]
mode = "append"
elements = ["्", "ि"]

[key.mark]
label = "ं"
array = false

[key.zwj]
label = "\u200D"
array = false

[key.bksp]
action = "backspace"

[speech.mr]
"ख" = "खा अक्षर"

[screen.main]
keys = ["क", "ख", "@mark", "@zwj", "@bksp"]
"#;

const HANGUL: &str = r#"format_version = 1
[layout]
id = "ko"
name = "한국어"
script = "Hang"

[key.bksp]
action = "backspace"

[screen.main]
keys = ["ᄒ", "ᅡ", "ᆫ", "@bksp"]
"#;

fn parse(text: &str) -> layout::Layout {
    match layout::parse_layout(text.as_bytes()) {
        Ok(parsed) => parsed.value,
        Err(errors) => panic!("layout rejected: {errors:?}"),
    }
}

fn warnings(text: &str, id: &str) -> Vec<swarachakra_core::Message> {
    match layout::parse_layout(text.as_bytes()) {
        Ok(parsed) => parsed.warnings.into_iter().filter(|m| m.id == id).collect(),
        Err(errors) => panic!("layout rejected: {errors:?}"),
    }
}

fn engine(layout: &[u8], settings: &str) -> Engine {
    let mut e = match Engine::new(ONE, &[layout], settings.as_bytes()) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    let mut keys = Vec::new();
    for (i, key) in e.layout().screens["main"].keys.iter().enumerate() {
        let rect = RectPx {
            x: KEY_SIZE + i as f32 * KEY_SIZE,
            y: KEY_SIZE,
            width: KEY_SIZE,
            height: KEY_SIZE,
        };
        keys.push((key.id.clone(), rect));
    }
    e.handle_event(Event::SetGeometry {
        screen: "main".to_string(),
        keyboard_rect: KEYBOARD,
        optical_center: PointPx {
            x: 1000.0,
            y: 300.0,
        },
        keys,
        chakra_radius_px: 80.0,
    });
    e
}

fn center(e: &Engine, id: &str) -> (f32, f32) {
    let keys = &e.layout().screens["main"].keys;
    let i = keys.iter().position(|k| k.id == id).expect("key on main");
    (KEY_SIZE + (i as f32 + 0.5) * KEY_SIZE, KEY_SIZE * 1.5)
}

fn tap(e: &mut Engine, id: &str) -> Vec<Action> {
    let (x, y) = center(e, id);
    let mut actions = e.handle_event(Event::TouchDown { id: 1, x, y, t: 0 });
    actions.extend(e.handle_event(Event::TouchUp { id: 1, x, y, t: 10 }));
    actions
}

fn texts(actions: &[Action], deleted: bool) -> Vec<String> {
    let mut out = Vec::new();
    for action in actions {
        match action {
            Action::Commit(text) if !deleted => out.push(text.clone()),
            Action::DeleteBefore(text) if deleted => out.push(text.clone()),
            _ => {}
        }
    }
    out
}

fn toml_list(items: &[String]) -> String {
    let quoted: Vec<String> = items
        .iter()
        .map(|t| format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\"")))
        .collect();
    quoted.join(", ")
}

#[test]
fn case_transform_generates_the_shift_screen() {
    let l = parse(CASED);
    let shifted = &l.screens["shifted"];
    let upper_a = shifted.key("A").expect("A");
    assert_eq!(upper_a.source.as_deref(), Some("a"));
    let sharp = shifted.key("SS").expect("SS");
    assert_eq!(sharp.source.as_deref(), Some("ß"));
    assert_eq!(shifted.key("1").and_then(|k| k.text()), Some("1"));
    assert_eq!(shifted.key("!").and_then(|k| k.text()), Some("!"));
    assert!(shifted.key("shift").is_some());
    assert!(shifted.key("a").is_none());
    let title = &l.screens["title"];
    assert_eq!(title.key("ǅ").and_then(|k| k.source.as_deref()), Some("ǆ"));
    assert_eq!(title.key("a").and_then(|k| k.text()), Some("a"));
    assert_eq!(
        text::case_transform("ﬁ", text::CaseTransform::Uppercase),
        "FI"
    );
}

#[test]
fn coverage_warns_for_exemplars_no_key_can_type() {
    let base = "format_version = 1\n[layout]\nid = \"m\"\nname = \"M\"\nscript = \"Deva\"\nLANG\n[screen.main]\nkeys = [KEYS]\n";
    let marathi = base.replace("LANG", "languages = [\"mr\"]");
    let one = marathi.replace("KEYS", "\"क\"");
    let missing: Vec<String> = warnings(&one, ids::LAYOUT_COVERAGE_MISSING)
        .iter()
        .filter_map(|m| m.get("text").map(str::to_string))
        .collect();
    assert!(missing.contains(&"ळ".to_string()), "{missing:?}");
    let mut all = missing.clone();
    all.push("क".to_string());
    all.sort();
    all.dedup();
    let full = marathi.replace("KEYS", &toml_list(&all));
    assert!(warnings(&full, ids::LAYOUT_COVERAGE_MISSING).is_empty());
    let unchecked = base.replace("LANG", "").replace("KEYS", "\"क\"");
    assert!(warnings(&unchecked, ids::LAYOUT_COVERAGE_MISSING).is_empty());
}

#[test]
fn coverage_accepts_sequences_of_outputs() {
    let base = "format_version = 1\n[layout]\nid = \"m\"\nname = \"M\"\nscript = \"Mlym\"\n\
                languages = [\"ml\"]\n[screen.main]\nkeys = [KEYS]\n";
    let one = base.replace("KEYS", "\"ക\"");
    let missing: Vec<String> = warnings(&one, ids::LAYOUT_COVERAGE_MISSING)
        .iter()
        .filter_map(|m| m.get("text").map(str::to_string))
        .collect();
    assert!(missing.contains(&"അം".to_string()), "{missing:?}");
    let mut singles: Vec<String> = missing
        .iter()
        .flat_map(|t| t.chars())
        .map(String::from)
        .collect();
    singles.push("ക".to_string());
    singles.sort();
    singles.dedup();
    let full = base.replace("KEYS", &toml_list(&singles));
    let left: Vec<String> = warnings(&full, ids::LAYOUT_COVERAGE_MISSING)
        .iter()
        .filter_map(|m| m.get("text").map(str::to_string))
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn labels_starting_with_a_mark_are_flagged() {
    let mr = parse(std::str::from_utf8(MR).expect("utf-8"));
    let main = &mr.screens["main"];
    assert!(main.key("nukta").is_some_and(|k| k.combining));
    assert!(main.key("trakar").is_some_and(|k| k.combining));
    assert!(main.key("क").is_some_and(|k| !k.combining));
    assert!(main.key("a").is_some_and(|k| !k.combining));
    let mut e = engine(MR, DEFAULTS);
    let (x, y) = center(&e, "क");
    e.handle_event(Event::TouchDown { id: 1, x, y, t: 0 });
    let elements = e.state().array.expect("array open").elements;
    let halant = elements.iter().find(|r| r.text == "्").expect("्");
    assert!(halant.combining);
    assert!(elements.iter().all(|r| r.text.is_empty() || r.combining));
}

#[test]
fn hangul_jamo_compose_and_delete_as_one_syllable() {
    let mut e = engine(HANGUL.as_bytes(), DEFAULTS);
    let mut typed = String::new();
    for jamo in ["ᄒ", "ᅡ", "ᆫ"] {
        for action in tap(&mut e, jamo) {
            match action {
                Action::DeleteBefore(gone) => typed.truncate(typed.len() - gone.len()),
                Action::Commit(text) => typed.push_str(&text),
                _ => {}
            }
        }
    }
    assert_eq!(typed, "한");
    let deleted = texts(&tap(&mut e, "bksp"), true);
    assert_eq!(deleted, [typed]);
}

#[test]
fn spoken_names_default_to_the_output() {
    let mut e = engine(SPOKEN.as_bytes(), MARATHI_UI);
    assert_eq!(e.spoken_key_name("main", "क").as_deref(), Some("क"));
    assert_eq!(e.spoken_key_name("main", "ख").as_deref(), Some("खा अक्षर"));
    assert_eq!(
        e.spoken_key_name("main", "bksp").as_deref(),
        Some("Backspace")
    );
    let (x, y) = center(&e, "क");
    e.handle_event(Event::TouchDown { id: 1, x, y, t: 0 });
    let elements = e.state().array.expect("array open").elements;
    let i = elements.iter().find(|r| r.text == "ि").expect("ि element");
    assert_eq!(i.spoken, "कि");
    e.handle_event(Event::TouchCancel { id: 1, t: 5 });
    assert_eq!(e.spoken_key_name("main", "mark").as_deref(), Some("ं"));
    let names = "ं\tDEVANAGARI SIGN ANUSVARA\n\u{200d}\tZERO WIDTH JOINER\n";
    assert!(e.add_speech_source("und", names.as_bytes()).is_ok());
    assert_eq!(
        e.spoken_key_name("main", "mark").as_deref(),
        Some("DEVANAGARI SIGN ANUSVARA")
    );
    assert!(e
        .add_speech_source("mr", "# CLDR\nं\tअनुस्वार\n".as_bytes())
        .is_ok());
    assert_eq!(e.spoken_key_name("main", "mark").as_deref(), Some("अनुस्वार"));
    assert_eq!(
        e.spoken_key_name("main", "zwj").as_deref(),
        Some("ZERO WIDTH JOINER")
    );
    let bad = e.add_speech_source("mr", b"no tab here\n");
    let ids_of = |r: Result<(), Vec<swarachakra_core::Message>>| match r {
        Ok(()) => Vec::new(),
        Err(found) => found.iter().map(|m| m.id).collect(),
    };
    assert_eq!(ids_of(bad), [ids::SPEECH_SOURCE_SYNTAX]);
    assert_eq!(
        ids_of(e.add_speech_source("!!", b"")),
        [ids::I18N_INVALID_LOCALE]
    );
}
