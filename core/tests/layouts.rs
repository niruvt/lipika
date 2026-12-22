use std::collections::BTreeMap;
use swarachakra_core::engine::*;

use swarachakra_core::layout;
use swarachakra_core::message::ids;

const KEYBOARDS: &[u8] = include_bytes!("../../layouts/keyboards.toml");
const FILES: [(&str, &[u8]); 13] = [
    (
        "asomiya",
        include_bytes!("../../packs/asomiya/asomiya.toml"),
    ),
    ("odia", include_bytes!("../../packs/odia/odia.toml")),
    (
        "kannada",
        include_bytes!("../../packs/kannada/kannada.toml"),
    ),
    (
        "gujarati",
        include_bytes!("../../packs/gujarati/gujarati.toml"),
    ),
    ("telugu", include_bytes!("../../packs/telugu/telugu.toml")),
    (
        "marathi",
        include_bytes!("../../packs/marathi/marathi.toml"),
    ),
    ("hindi", include_bytes!("../../packs/hindi/hindi.toml")),
    (
        "punjabi",
        include_bytes!("../../packs/punjabi/punjabi.toml"),
    ),
    ("bangla", include_bytes!("../../packs/bangla/bangla.toml")),
    (
        "malayalam",
        include_bytes!("../../packs/malayalam/malayalam.toml"),
    ),
    (
        "japanese",
        include_bytes!("../../packs/japanese/japanese.toml"),
    ),
    ("korean", include_bytes!("../../packs/korean/korean.toml")),
    ("latin", include_bytes!("../../layouts/latin.toml")),
];
const UNICODE_NAMES: &[u8] = include_bytes!("../../speech/und.tsv");
const ROW: usize = 11;
const ONE: &[u8] = b"format_version = 1\nlayouts = [\"x.toml\"]\n";
const DEFAULTS: &[u8] = b"format_version = 1\n";
const KEY_SIZE: f32 = 100.0;
const OFFSET: f32 = 100.0;
const KEYBOARD: RectPx = RectPx {
    x: 0.0,
    y: 0.0,
    width: 1200.0,
    height: 1200.0,
};

struct Script {
    id: &'static str,
    consonant: &'static str,
    sign_i: &'static str,
    vowel: &'static str,
    vowel_aa: &'static str,
    trakar: Option<(&'static str, &'static str)>,
    symbols: &'static str,
    digit_one: &'static str,
}

const SCRIPTS: [Script; 10] = [
    Script {
        id: "marathi",
        consonant: "क",
        sign_i: "ि",
        vowel: "अ",
        vowel_aa: "आ",
        trakar: Some(("रकार", "क्र")),
        symbols: "चिन्हे",
        digit_one: "१",
    },
    Script {
        id: "hindi",
        consonant: "क",
        sign_i: "ि",
        vowel: "अ",
        vowel_aa: "आ",
        trakar: Some(("रकार", "क्र")),
        symbols: "चिन्हे",
        digit_one: "१",
    },
    Script {
        id: "asomiya",
        consonant: "ক",
        sign_i: "ি",
        vowel: "অ",
        vowel_aa: "আ",
        trakar: Some(("ৰ-ফলা", "ক্ৰ")),
        symbols: "চিহ্ন",
        digit_one: "১",
    },
    Script {
        id: "bangla",
        consonant: "ক",
        sign_i: "ি",
        vowel: "অ",
        vowel_aa: "আ",
        trakar: Some(("র-ফলা", "ক্র")),
        symbols: "চিহ্ন",
        digit_one: "১",
    },
    Script {
        id: "odia",
        consonant: "କ",
        sign_i: "ି",
        vowel: "ଅ",
        vowel_aa: "ଆ",
        trakar: Some(("trakar", "କ୍ର")),
        symbols: "symbols",
        digit_one: "୧",
    },
    Script {
        id: "kannada",
        consonant: "ಕ",
        sign_i: "ಿ",
        vowel: "ಅ",
        vowel_aa: "ಆ",
        trakar: Some(("trakar", "ಕ್ರ")),
        symbols: "symbols",
        digit_one: "೧",
    },
    Script {
        id: "telugu",
        consonant: "క",
        sign_i: "ి",
        vowel: "అ",
        vowel_aa: "ఆ",
        trakar: Some(("trakar", "క్ర")),
        symbols: "symbols",
        digit_one: "౧",
    },
    Script {
        id: "gujarati",
        consonant: "ક",
        sign_i: "િ",
        vowel: "અ",
        vowel_aa: "આ",
        trakar: Some(("રકાર", "ક્ર")),
        symbols: "ચિહ્નો",
        digit_one: "૧",
    },
    Script {
        id: "punjabi",
        consonant: "ਕ",
        sign_i: "ਿ",
        vowel: "ਅ",
        vowel_aa: "ਆ",
        trakar: None,
        symbols: "symbols",
        digit_one: "੧",
    },
    Script {
        id: "malayalam",
        consonant: "ക",
        sign_i: "ി",
        vowel: "അ",
        vowel_aa: "ആ",
        trakar: None,
        symbols: "ചിഹ്നങ്ങൾ",
        digit_one: "൧",
    },
];

fn file(id: &str) -> &'static [u8] {
    match FILES.iter().find(|(name, _)| *name == id) {
        Some((_, bytes)) => bytes,
        None => panic!("no layout file for {id}"),
    }
}

fn engine(master: &[u8], layouts: &[&[u8]]) -> Engine {
    match Engine::new(master, layouts, DEFAULTS) {
        Ok(engine) => engine,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    }
}

fn add_geometry(engine: &mut Engine, screen: &str) {
    let mut keys = Vec::new();
    for (i, key) in engine.layout().screens[screen].keys.iter().enumerate() {
        let rect = RectPx {
            x: OFFSET + (i % ROW) as f32 * KEY_SIZE,
            y: OFFSET + (i / ROW) as f32 * KEY_SIZE,
            width: KEY_SIZE,
            height: KEY_SIZE,
        };
        keys.push((key.id.clone(), rect));
    }
    engine.handle_event(Event::SetGeometry {
        screen: screen.to_string(),
        keyboard_rect: KEYBOARD,
        optical_center: PointPx { x: 600.0, y: 600.0 },
        keys,
        chakra_radius_px: 80.0,
    });
}

fn swipe(engine: &mut Engine, id: &str, degrees: Option<f32>) -> Vec<String> {
    let screen = engine.state().screen;
    let keys = &engine.layout().screens[&screen].keys;
    let i = keys.iter().position(|k| k.id == id).expect("key on screen");
    let x = OFFSET + ((i % ROW) as f32 + 0.5) * KEY_SIZE;
    let y = OFFSET + ((i / ROW) as f32 + 0.5) * KEY_SIZE;
    let (ex, ey) = match degrees {
        Some(d) => (
            x + 50.0 * d.to_radians().sin(),
            y - 50.0 * d.to_radians().cos(),
        ),
        None => (x, y),
    };
    let mut actions = engine.handle_event(Event::TouchDown { id: 1, x, y, t: 0 });
    actions.extend(engine.handle_event(Event::TouchMove {
        id: 1,
        x: ex,
        y: ey,
        t: 10,
    }));
    actions.extend(engine.handle_event(Event::TouchUp {
        id: 1,
        x: ex,
        y: ey,
        t: 20,
    }));
    let mut out = Vec::new();
    for action in actions {
        if let Action::Commit(text) = action {
            out.push(text);
        }
    }
    out
}

#[test]
fn every_layout_and_the_master_file_validate() {
    let all: Vec<&[u8]> = FILES.iter().map(|(_, bytes)| *bytes).collect();
    let e = engine(KEYBOARDS, &all);
    assert_eq!(e.state().layout, "asomiya");
    let mut report: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for m in e.warnings() {
        if m.id == ids::LAYOUT_COVERAGE_MISSING {
            continue;
        }
        let file = m.get("file").unwrap_or("?");
        let line = report.entry(format!("{file} {}", m.id)).or_default();
        let what: Vec<&str> = ["key", "text"].iter().filter_map(|a| m.get(a)).collect();
        line.push(what.join("="));
    }
    let lines: Vec<String> = report
        .iter()
        .map(|(k, v)| format!("{k}: {}", v.join(" ")))
        .collect();
    assert!(lines.is_empty(), "\n{}", lines.join("\n"));
    for (id, bytes) in FILES {
        match layout::parse_layout(bytes) {
            Ok(parsed) => assert_eq!(parsed.value.id, id),
            Err(errors) => panic!("{id} rejected: {errors:?}"),
        }
    }
}

#[test]
fn every_indic_script_types_its_letters() {
    for script in &SCRIPTS {
        let mut e = engine(ONE, &[file(script.id)]);
        add_geometry(&mut e, "main");
        let id = script.id;
        let ka = script.consonant;
        assert_eq!(swipe(&mut e, ka, None), [ka], "{id} tap");
        let with_sign = format!("{ka}{}", script.sign_i);
        assert_eq!(swipe(&mut e, ka, Some(72.0)), [with_sign], "{id} matra");
        let aa = swipe(&mut e, script.vowel, Some(36.0));
        assert_eq!(aa, [script.vowel_aa], "{id} vowel");
        let layout = e.layout();
        if let Some((screen, trakar)) = script.trakar {
            let generated = layout.screens[screen].key(trakar).expect("trakar key");
            assert_eq!(generated.source.as_deref(), Some(ka), "{id} trakar");
        }
        let digit = layout.screens[script.symbols].key(script.digit_one);
        assert!(digit.is_some(), "{id} digits");
    }
}

#[test]
fn latin_types_and_shifts() {
    let mut e = engine(ONE, &[file("latin")]);
    add_geometry(&mut e, "main");
    assert_eq!(swipe(&mut e, "q", None), ["q"]);
    swipe(&mut e, "shift", None);
    assert_eq!(e.state().screen, "shifted");
    add_geometry(&mut e, "shifted");
    assert_eq!(swipe(&mut e, "Q", None), ["Q"]);
    assert_eq!(e.state().screen, "main");
}

#[test]
fn the_unicode_names_load_and_name_marks() {
    let all: Vec<&[u8]> = FILES.iter().map(|(_, bytes)| *bytes).collect();
    let mut e = engine(KEYBOARDS, &all);
    assert!(e.add_speech_source("und", UNICODE_NAMES).is_ok());
    assert_eq!(e.spoken_name("\u{94d}"), "DEVANAGARI SIGN VIRAMA");
    assert_eq!(e.spoken_name("\u{200c}"), "ZERO WIDTH NON-JOINER");
    assert_eq!(e.spoken_name("क"), "क");
}

fn data_path(id: &str, file: &str) -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    if id == "latin" {
        format!("{root}/../words/{file}")
    } else {
        format!("{root}/../packs/{id}/{file}")
    }
}

#[test]
fn the_bundled_dictionaries_load_into_their_layouts() {
    let all: Vec<&[u8]> = FILES.iter().map(|(_, bytes)| *bytes).collect();
    let mut e = engine(KEYBOARDS, &all);
    let mut loaded = 0;
    for (_, bytes) in FILES {
        let parsed = layout::parse_layout(bytes).expect("layout").value;
        for source in &parsed.word_sources {
            let path = data_path(&parsed.id, &source.file);
            let data = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            let added = e.add_word_source(&parsed.id, source.format, source.role, &data);
            assert!(added.is_ok(), "{}: {added:?}", source.file);
            let size = e.lexicon(&parsed.id).map_or(0, |l| l.len());
            assert!(size > 1000, "{}: only {size} typable words", source.file);
            loaded += 1;
        }
        if let Some(file) = &parsed.inflection.affixes {
            let path = data_path(&parsed.id, file);
            let data = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            let added = e.add_word_source(
                &parsed.id,
                layout::WordFormat::Hunspell,
                layout::WordRole::Affixes,
                &data,
            );
            assert!(added.is_ok(), "{file}: {added:?}");
        }
    }
    assert!(loaded >= 8);
    let marathi = e.lexicon("marathi").expect("marathi lexicon");
    assert!(marathi.is_known("घराला"));
}
