use swarachakra_core::conversion::converter;
use swarachakra_core::engine::*;
use swarachakra_core::layout::{self, ConversionEngine, ConversionFormat};
use swarachakra_core::learn::Store;

const ONE: &[u8] = b"format_version = 1\n";
const JAPANESE: &[u8] = include_bytes!("../../packs/japanese/japanese.toml");
const KEY_SIZE: f32 = 100.0;

const LAYOUT: &str = r#"format_version = 1

[layout]
id = "x"
name = "x"
script = "Jpan"
languages = ["ja"]
direction = "ltr"
swipe_allowed = false
conversion = { engine = "lattice", sources = [{ file = "w.txt", format = "lattice_words" }, { file = "m.txt", format = "lattice_matrix" }] }

[defaults]
array = false

[key.space]
action = "space"

[key.enter]
action = "enter"

[key.bksp]
action = "backspace"

[screen.main]
keys = ["きょう", "は", "いい", "てんき", "です", "@space", "@enter", "@bksp"]
"#;

const WORDS: &str = "# chakra-lattice 1\n\
きょう\t今日\t1\t100\tc\n\
きょう\t京\t1\t300\tc\n\
きょうは\t京葉\t1\t500\tc\n\
は\tは\t1\t50\tf\n\
いい\tいい\t1\t100\tc\n\
てんき\t天気\t1\t100\tc\n\
てん\t点\t1\t100\tc\n\
き\t木\t1\t100\tc\n\
です\tです\t1\t50\tf\n";

const MATRIX: &str = "# chakra-matrix 2 2\n0 0\n0 0\n";

fn engine(learning: bool) -> Engine {
    let settings = if learning {
        "format_version = 1\n[layout.\"x\"]\nlearning = true\n"
    } else {
        "format_version = 1\n"
    };
    let mut e = match Engine::new(ONE, &[LAYOUT.as_bytes()], settings.as_bytes()) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    e.add_conversion_source("x", WORDS.as_bytes())
        .expect("words");
    e.add_conversion_source("x", MATRIX.as_bytes())
        .expect("matrix");
    let keys = e.layout().screens["main"]
        .keys
        .iter()
        .enumerate()
        .map(|(i, key)| {
            let rect = RectPx {
                x: i as f32 * KEY_SIZE,
                y: 0.0,
                width: KEY_SIZE,
                height: KEY_SIZE,
            };
            (key.id.clone(), rect)
        })
        .collect();
    e.handle_event(Event::SetGeometry {
        screen: "main".to_string(),
        keyboard_rect: RectPx {
            x: 0.0,
            y: 0.0,
            width: 800.0,
            height: 100.0,
        },
        optical_center: PointPx { x: 400.0, y: 50.0 },
        keys,
        chakra_radius_px: 40.0,
    });
    e
}

fn tap(e: &mut Engine, id: &str) -> Vec<Action> {
    let keys = &e.layout().screens["main"].keys;
    let i = keys
        .iter()
        .position(|k| k.id == id)
        .unwrap_or_else(|| panic!("no key {id}"));
    let x = (i as f32 + 0.5) * KEY_SIZE;
    let mut out = e.handle_event(Event::TouchDown {
        id: 1,
        x,
        y: 50.0,
        t: 0,
    });
    out.extend(e.handle_event(Event::TouchUp {
        id: 1,
        x,
        y: 50.0,
        t: 10,
    }));
    out
}

fn type_phrase(e: &mut Engine) {
    for key in ["きょう", "は", "いい", "てんき", "です"] {
        tap(e, key);
    }
}

fn composing(actions: &[Action]) -> Option<String> {
    actions.iter().rev().find_map(|a| match a {
        Action::SetComposing(t) => Some(t.clone()),
        _ => None,
    })
}

fn committed(actions: &[Action]) -> String {
    actions
        .iter()
        .filter_map(|a| match a {
            Action::Commit(t) => Some(t.as_str()),
            _ => None,
        })
        .collect()
}

fn readings(e: &Engine) -> Vec<String> {
    let state = e.state().conversion.expect("converting");
    state.segments.iter().map(|s| s.reading.clone()).collect()
}

#[test]
fn a_phrase_converts_in_segments() {
    let mut e = engine(false);
    type_phrase(&mut e);
    assert!(e.state().conversion.is_none());
    let shown = tap(&mut e, "space");
    assert_eq!(composing(&shown).as_deref(), Some("今日はいい天気です"));
    assert_eq!(readings(&e), ["きょうは", "いい", "てんきです"]);
    assert_eq!(e.state().conversion.map(|c| c.focus), Some(0));
    let candidates: Vec<String> = e
        .state()
        .suggestions
        .iter()
        .map(|s| s.text.clone())
        .collect();
    assert_eq!(candidates.first().map(String::as_str), Some("今日は"));
    for expected in ["京は", "京葉", "きょうは", "キョウハ"] {
        assert!(
            candidates.iter().any(|c| c == expected),
            "{expected} in {candidates:?}"
        );
    }
    let shown = tap(&mut e, "space");
    assert_eq!(composing(&shown).as_deref(), Some("京はいい天気です"));
    let done = tap(&mut e, "enter");
    assert_eq!(committed(&done), "京はいい天気です");
    assert!(e.state().conversion.is_none());
}

#[test]
fn segments_can_be_moved_and_resized() {
    let mut e = engine(false);
    type_phrase(&mut e);
    tap(&mut e, "space");
    e.handle_event(Event::ConversionFocus { forward: true });
    e.handle_event(Event::ConversionFocus { forward: true });
    e.handle_event(Event::ConversionFocus { forward: true });
    assert_eq!(e.state().conversion.map(|c| c.focus), Some(2));
    let shrunk = e.handle_event(Event::ConversionResize { grow: false });
    assert_eq!(readings(&e), ["きょうは", "いい", "てんきで", "す"]);
    assert!(composing(&shrunk).is_some_and(|t| t.starts_with("今日はいい天気で")));
    e.handle_event(Event::ConversionFocus { forward: false });
    e.handle_event(Event::ConversionFocus { forward: false });
    e.handle_event(Event::ConversionResize { grow: false });
    assert_eq!(readings(&e)[0], "きょう");
    assert_eq!(
        e.state()
            .conversion
            .map(|c| c.segments[0].text.clone())
            .as_deref(),
        Some("今日")
    );
    let back = tap(&mut e, "bksp");
    assert_eq!(composing(&back).as_deref(), Some("きょうはいいてんきです"));
    assert!(e.state().conversion.is_none());
}

#[test]
fn picking_moves_on_and_learning_promotes_the_choice() {
    let mut e = engine(true);
    type_phrase(&mut e);
    tap(&mut e, "space");
    let list: Vec<String> = e
        .state()
        .suggestions
        .iter()
        .map(|s| s.text.clone())
        .collect();
    let pick = list.iter().position(|c| c == "京葉").expect("京葉 offered");
    e.handle_event(Event::PickSuggestion {
        index: u8::try_from(pick).expect("small index"),
        t: 20,
    });
    assert_eq!(e.state().conversion.map(|c| c.focus), Some(1));
    let done = tap(&mut e, "enter");
    assert_eq!(committed(&done), "京葉いい天気です");
    type_phrase(&mut e);
    let shown = tap(&mut e, "space");
    assert_eq!(composing(&shown).as_deref(), Some("京葉いい天気です"));
    let mut plain = engine(false);
    type_phrase(&mut plain);
    let shown = tap(&mut plain, "space");
    assert_eq!(composing(&shown).as_deref(), Some("今日はいい天気です"));
}

#[test]
fn the_bundled_dictionary_converts_a_sentence() {
    let parsed = layout::parse_layout(JAPANESE).expect("layout").value;
    let conversion = parsed.conversion.expect("conversion");
    assert_eq!(conversion.engine, ConversionEngine::Lattice);
    let mut lattice = converter(ConversionEngine::Lattice, &parsed.inflection);
    for source in &conversion.sources {
        let path = format!(
            "{}/../packs/japanese/{}",
            env!("CARGO_MANIFEST_DIR"),
            source.file
        );
        let data = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        lattice
            .add_source(&data)
            .unwrap_or_else(|e| panic!("{path}: {e:?}"));
    }
    assert!(conversion
        .sources
        .iter()
        .any(|s| s.format == ConversionFormat::LatticeMatrix));
    assert!(lattice.segmented());
    let segments = lattice.segments("きょうはいいてんきです", &[], &Store::default());
    let text: String = segments
        .iter()
        .filter_map(|s| s.candidates.first().cloned())
        .collect();
    assert!(
        ["今日はいい天気です", "今日は良い天気です"].contains(&text.as_str()),
        "{text}"
    );
    assert!(segments.len() >= 2);
}
