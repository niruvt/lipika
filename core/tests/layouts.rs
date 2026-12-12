use swarachakra_core::engine::*;
use swarachakra_core::layout;
use swarachakra_core::message::ids;

const KEYBOARDS: &[u8] = include_bytes!("../../layouts/keyboards.toml");
const FILES: [(&str, &[u8]); 10] = [
    ("asomiya", include_bytes!("../../layouts/asomiya.toml")),
    ("odia", include_bytes!("../../layouts/odia.toml")),
    ("kannada", include_bytes!("../../layouts/kannada.toml")),
    ("gujarati", include_bytes!("../../layouts/gujarati.toml")),
    ("telugu", include_bytes!("../../layouts/telugu.toml")),
    (
        "devanagari",
        include_bytes!("../../layouts/devanagari.toml"),
    ),
    ("punjabi", include_bytes!("../../layouts/punjabi.toml")),
    ("bangla", include_bytes!("../../layouts/bangla.toml")),
    ("malayalam", include_bytes!("../../layouts/malayalam.toml")),
    ("latin", include_bytes!("../../layouts/latin.toml")),
];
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
    vowel_aa: &'static str,
    trakar: Option<&'static str>,
    digit_one: &'static str,
}

const SCRIPTS: [Script; 9] = [
    Script {
        id: "devanagari",
        consonant: "क",
        sign_i: "ि",
        vowel_aa: "आ",
        trakar: Some("क्र"),
        digit_one: "१",
    },
    Script {
        id: "asomiya",
        consonant: "ক",
        sign_i: "ি",
        vowel_aa: "আ",
        trakar: Some("ক্ৰ"),
        digit_one: "১",
    },
    Script {
        id: "bangla",
        consonant: "ক",
        sign_i: "ি",
        vowel_aa: "আ",
        trakar: Some("ক্র"),
        digit_one: "১",
    },
    Script {
        id: "odia",
        consonant: "କ",
        sign_i: "ି",
        vowel_aa: "ଆ",
        trakar: Some("କ୍ର"),
        digit_one: "୧",
    },
    Script {
        id: "kannada",
        consonant: "ಕ",
        sign_i: "ಿ",
        vowel_aa: "ಆ",
        trakar: Some("ಕ್ರ"),
        digit_one: "೧",
    },
    Script {
        id: "telugu",
        consonant: "క",
        sign_i: "ి",
        vowel_aa: "ఆ",
        trakar: Some("క్ర"),
        digit_one: "౧",
    },
    Script {
        id: "gujarati",
        consonant: "ક",
        sign_i: "િ",
        vowel_aa: "આ",
        trakar: Some("ક્ર"),
        digit_one: "૧",
    },
    Script {
        id: "punjabi",
        consonant: "ਕ",
        sign_i: "ਿ",
        vowel_aa: "ਆ",
        trakar: None,
        digit_one: "੧",
    },
    Script {
        id: "malayalam",
        consonant: "ക",
        sign_i: "ി",
        vowel_aa: "ആ",
        trakar: None,
        digit_one: "൧",
    },
];

fn file(id: &str) -> &'static [u8] {
    match FILES.iter().find(|(name, _)| *name == id) {
        Some((_, bytes)) => *bytes,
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
    for (row, keys_in_row) in engine.layout().screens[screen].rows.iter().enumerate() {
        for column in 0..keys_in_row.keys.len() {
            let rect = RectPx {
                x: OFFSET + column as f32 * KEY_SIZE,
                y: OFFSET + row as f32 * KEY_SIZE,
                width: KEY_SIZE,
                height: KEY_SIZE,
            };
            keys.push((KeyRef { row, column }, rect));
        }
    }
    engine.handle_event(Event::SetGeometry {
        screen: screen.to_string(),
        keyboard_rect: KEYBOARD,
        optical_center: PointPx { x: 600.0, y: 600.0 },
        keys,
        chakra_radius_px: 80.0,
    });
}

fn swipe(engine: &mut Engine, row: usize, column: usize, degrees: Option<f32>) -> Vec<String> {
    let x = OFFSET + (column as f32 + 0.5) * KEY_SIZE;
    let y = OFFSET + (row as f32 + 0.5) * KEY_SIZE;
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
    for warning in e.warnings() {
        assert_eq!(warning.id, ids::LAYOUT_DIRECTION_TIE, "{warning:?}");
    }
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
        assert_eq!(swipe(&mut e, 0, 1, None), [script.consonant], "{id} tap");
        let with_sign = format!("{}{}", script.consonant, script.sign_i);
        assert_eq!(swipe(&mut e, 0, 1, Some(72.0)), [with_sign], "{id} matra");
        assert_eq!(
            swipe(&mut e, 3, 1, Some(36.0)),
            [script.vowel_aa],
            "{id} vowel"
        );
        let layout = e.layout();
        if let Some(trakar) = script.trakar {
            let generated = &layout.screens["trakar"].rows[0].keys[1];
            assert_eq!(generated.text(), Some(trakar), "{id} trakar");
        }
        let digit = &layout.screens["symbols"].rows[0].keys[3];
        assert_eq!(digit.text(), Some(script.digit_one), "{id} digits");
    }
}

#[test]
fn latin_types_and_shifts() {
    let mut e = engine(ONE, &[file("latin")]);
    add_geometry(&mut e, "main");
    assert_eq!(swipe(&mut e, 0, 0, None), ["q"]);
    swipe(&mut e, 2, 0, None);
    assert_eq!(e.state().screen, "shifted");
    add_geometry(&mut e, "shifted");
    assert_eq!(swipe(&mut e, 0, 0, None), ["Q"]);
    assert_eq!(e.state().screen, "main");
}
