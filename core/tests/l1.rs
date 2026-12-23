use swarachakra_core::conversion::converter;
use swarachakra_core::engine::*;
use swarachakra_core::layout::{self, Key};
use swarachakra_core::layout::{ConversionEngine, ConversionFormat};
use swarachakra_core::message::ids;

const JAPANESE: &[u8] = include_bytes!("../../packs/japanese/japanese.toml");
const KOREAN: &[u8] = include_bytes!("../../packs/korean/korean.toml");
const ONE: &[u8] = b"format_version = 1\nlayouts = [\"x.toml\"]\n";
const DEFAULTS: &[u8] = b"format_version = 1\n";
const ROW: usize = 11;
const KEY_SIZE: f32 = 100.0;
const OFFSET: f32 = 100.0;

const WHEEL: &str = r#"format_version = 1

[layout]
id = "x"
name = "x"
script = "Hira"
languages = ["ja"]
direction = "ltr"
swipe_allowed = false

[defaults]
array = false

[key.k]
label = "や"
array = ["や", "", "ゆ", "", "よ"]

[screen.main]
keys = ["@k", "か", "゙", "ん"]
"#;

fn engine(layout: &[u8], share: &[&str]) -> Engine {
    let mut e = match Engine::new(ONE, &[layout], DEFAULTS) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    let names: Vec<String> = e.layout().screens.keys().cloned().collect();
    for screen in names {
        let mut keys = Vec::new();
        for (i, key) in e.layout().screens[&screen].keys.iter().enumerate() {
            let rect = RectPx {
                x: OFFSET + (i % ROW) as f32 * KEY_SIZE,
                y: OFFSET + (i / ROW) as f32 * KEY_SIZE,
                width: KEY_SIZE,
                height: KEY_SIZE,
            };
            keys.push((key.id.clone(), rect));
        }
        e.handle_event(Event::SetGeometry {
            screen,
            keyboard_rect: RectPx {
                x: 0.0,
                y: 0.0,
                width: 1300.0,
                height: 1300.0,
            },
            optical_center: PointPx { x: 650.0, y: 650.0 },
            keys,
            chakra_radius_px: 80.0,
        });
    }
    e.handle_event(Event::SetWheel {
        start_angle: 0.0,
        per_key: Vec::new(),
        compass: Vec::new(),
        share_empty: share.iter().map(|s| s.to_string()).collect(),
    });
    e
}

fn center(e: &Engine, id: &str) -> PointPx {
    let screen = e.state().screen;
    let keys = &e.layout().screens[&screen].keys;
    let Some(i) = keys.iter().position(|k| k.id == id) else {
        panic!("no key {id} on screen {screen}");
    };
    PointPx {
        x: OFFSET + ((i % ROW) as f32 + 0.5) * KEY_SIZE,
        y: OFFSET + ((i / ROW) as f32 + 0.5) * KEY_SIZE,
    }
}

fn swipe(e: &mut Engine, id: &str, degrees: Option<f32>) -> Vec<Action> {
    let start = center(e, id);
    let end = match degrees {
        Some(d) => PointPx {
            x: start.x + 50.0 * d.to_radians().sin(),
            y: start.y - 50.0 * d.to_radians().cos(),
        },
        None => start,
    };
    let mut actions = e.handle_event(Event::TouchDown {
        id: 1,
        x: start.x,
        y: start.y,
        t: 0,
    });
    actions.extend(e.handle_event(Event::TouchMove {
        id: 1,
        x: end.x,
        y: end.y,
        t: 10,
    }));
    actions.extend(e.handle_event(Event::TouchUp {
        id: 1,
        x: end.x,
        y: end.y,
        t: 20,
    }));
    actions
}

fn tap(e: &mut Engine, id: &str) -> Vec<Action> {
    swipe(e, id, None)
}

#[derive(Default)]
struct Typed {
    done: String,
    reading: String,
}

impl PartialEq<&str> for Typed {
    fn eq(&self, other: &&str) -> bool {
        format!("{}{}", self.done, self.reading) == *other
    }
}

impl std::fmt::Debug for Typed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}[{}]", self.done, self.reading)
    }
}

fn apply(text: &mut Typed, actions: &[Action]) {
    for action in actions {
        match action {
            Action::DeleteBefore(gone) => {
                let done = &mut text.done;
                assert!(
                    done.ends_with(gone.as_str()),
                    "{done} does not end with {gone}"
                );
                done.truncate(done.len() - gone.len());
            }
            Action::Commit(new) => {
                text.reading.clear();
                text.done.push_str(new);
            }
            Action::SetComposing(reading) => text.reading = reading.clone(),
            _ => {}
        }
    }
}

fn key<'a>(e: &'a Engine, screen: &str, id: &str) -> &'a Key {
    match e.layout().screens[screen].keys.iter().find(|k| k.id == id) {
        Some(key) => key,
        None => panic!("no key {id} on screen {screen}"),
    }
}

fn elements(key: &Key) -> Vec<&str> {
    match &key.array {
        Some(array) => array.elements.iter().map(String::as_str).collect(),
        None => Vec::new(),
    }
}

fn texts(e: &Engine, screen: &str) -> Vec<String> {
    e.layout().screens[screen]
        .keys
        .iter()
        .filter_map(|k| k.text().map(str::to_string))
        .collect()
}

fn ranges(e: &mut Engine) -> Vec<(u8, String, f32, f32)> {
    let start = center(e, "k");
    e.handle_event(Event::TouchDown {
        id: 1,
        x: start.x,
        y: start.y,
        t: 0,
    });
    let open = e.state().array.expect("open array");
    e.handle_event(Event::TouchUp {
        id: 1,
        x: start.x,
        y: start.y,
        t: 10,
    });
    open.elements
        .iter()
        .map(|r| (r.first, r.text.clone(), r.from_deg, r.to_deg))
        .collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn test_67_shared_empty_slices() {
    let mut shared = engine(WHEEL.as_bytes(), &["k"]);
    let got = ranges(&mut shared);
    assert_eq!(got.len(), 3, "{got:?}");
    let expected = [
        (0, "や", 324.0, 444.0),
        (2, "ゆ", 84.0, 204.0),
        (4, "よ", 204.0, 324.0),
    ];
    for ((first, text, from, to), (want_first, want_text, want_from, want_to)) in
        got.iter().zip(expected)
    {
        assert_eq!((*first, text.as_str()), (want_first, want_text));
        assert!(near(*from, want_from) && near(*to, want_to), "{got:?}");
        let slot = f32::from(*first) * 72.0 - 36.0;
        let (lo, hi) = if *from > slot + 180.0 {
            (from - 360.0, to - 360.0)
        } else {
            (*from, *to)
        };
        assert!(
            lo <= slot + 0.01 && slot + 72.0 <= hi + 0.01,
            "slot {first} in {got:?}"
        );
    }
    let mut out = Typed::default();
    apply(&mut out, &swipe(&mut shared, "k", Some(72.0)));
    assert_eq!(out, "や");
    let mut plain = engine(WHEEL.as_bytes(), &[]);
    let got = ranges(&mut plain);
    assert_eq!(got.len(), 5, "{got:?}");
    assert!(got.iter().any(|(_, text, _, _)| text.is_empty()));
    let mut out = Typed::default();
    apply(&mut out, &swipe(&mut plain, "k", Some(72.0)));
    assert_eq!(out, "");
    let mut ya = engine(JAPANESE, &["や"]);
    let start = center(&ya, "や");
    ya.handle_event(Event::TouchDown {
        id: 1,
        x: start.x,
        y: start.y,
        t: 0,
    });
    let open = ya.state().array.expect("open array");
    assert!(open.elements.iter().all(|r| !r.text.is_empty()));
    let total: f32 = open.elements.iter().map(|r| r.to_deg - r.from_deg).sum();
    assert!(near(total, 360.0));
}

#[test]
fn test_68_compose_screens_keep_only_valid_letters() {
    let e = engine(JAPANESE, &[]);
    let ga = key(&e, "濁点", "が");
    assert_eq!(elements(ga), ["が", "ぎ", "ぐ", "げ", "ご"]);
    let a = key(&e, "濁点", "あ");
    assert_eq!(a.text(), Some(""));
    assert_eq!(elements(a), ["", "", "ゔ", "", ""]);
    let dakuten = texts(&e, "濁点");
    for gone in ["な", "ま", "や", "ら", "わ", "ん", "っ", "ー"] {
        assert!(!dakuten.iter().any(|t| t == gone), "{gone} on 濁点");
    }
    assert_eq!(
        elements(key(&e, "半濁点", "ぱ")),
        ["ぱ", "ぴ", "ぷ", "ぺ", "ぽ"]
    );
    assert!(!texts(&e, "半濁点").iter().any(|t| t == "が" || t == "か"));
    let kana = key(&e, "濁点カナ", "ヷ");
    assert_eq!(kana.text(), Some("ヷ"));
    assert_eq!(elements(kana)[1], "ヸ");
    assert_eq!(
        elements(key(&e, "小", "ぁ")),
        ["ぁ", "ぃ", "ぅ", "ぇ", "ぉ"]
    );
    assert_eq!(elements(key(&e, "小", "た")), ["", "", "っ", "", ""]);
    let mut e = engine(JAPANESE, &[]);
    let mut out = Typed::default();
    apply(&mut out, &tap(&mut e, "半濁点"));
    apply(&mut out, &tap(&mut e, "ぱ"));
    assert_eq!(out, "ぱ");
    assert_eq!(e.state().screen, "main");
    apply(&mut out, &tap(&mut e, "ゟ"));
    assert_eq!(out, "ぱゟ");
}

#[test]
fn test_69_chained_screens_and_function_keys_in_map() {
    let e = engine(JAPANESE, &[]);
    let opener = key(&e, "濁点", "拗音濁");
    assert_eq!(opener.source.as_deref(), Some("拗音"));
    assert_eq!(key(&e, "カナ", "拗音カナ").source.as_deref(), Some("拗音"));
    assert_eq!(
        elements(key(&e, "拗音濁", "ぎ")),
        ["ゃ", "", "ゅ", "", "ょ"]
    );
    assert!(!texts(&e, "拗音濁").iter().any(|t| t == "に" || t == "み"));
    assert!(e.layout().screens["拗音カナ濁"]
        .keys
        .iter()
        .any(|k| k.id == "ギ"));
    let mut e = engine(JAPANESE, &[]);
    let mut out = Typed::default();
    apply(&mut out, &tap(&mut e, "拗音"));
    apply(&mut out, &swipe(&mut e, "き", Some(0.0)));
    apply(&mut out, &tap(&mut e, "濁点"));
    apply(&mut out, &tap(&mut e, "拗音濁"));
    apply(&mut out, &swipe(&mut e, "ぎ", Some(0.0)));
    assert_eq!(out, "きゃぎゃ");
    let cycle = WHEEL.replace(
        "[screen.main]",
        "[screen.a]\ngenerate = { base = \"b\", suffix = \"゙\" }\n\n[screen.b]\ngenerate = { base = \"a\", suffix = \"゙\" }\n\n[screen.main]",
    );
    match layout::parse_layout(cycle.as_bytes()) {
        Ok(_) => panic!("a cycle of generated screens was accepted"),
        Err(errors) => assert!(errors.iter().any(|m| m.id == ids::LAYOUT_UNDEFINED_SCREEN)),
    }
}

#[test]
fn test_70_composing_with_the_text_before_the_cursor() {
    let mut e = engine(KOREAN, &[]);
    let mut out = Typed::default();
    let first = swipe(&mut e, "ㄱ", Some(0.0));
    apply(&mut out, &first);
    assert_eq!(out, "가");
    apply(&mut out, &tap(&mut e, "받침"));
    let last = tap(&mut e, "ᆨ");
    assert!(
        last.contains(&Action::DeleteBefore("가".to_string())),
        "{last:?}"
    );
    apply(&mut out, &last);
    assert_eq!(out, "각");
    apply(&mut out, &tap(&mut e, "된소리"));
    apply(&mut out, &swipe(&mut e, "ㄲ", Some(144.0)));
    apply(&mut out, &tap(&mut e, "받침"));
    apply(&mut out, &tap(&mut e, "ᆾ"));
    assert_eq!(out, "각꽃");
    let mut e = engine(WHEEL.as_bytes(), &[]);
    let mut out = Typed::default();
    apply(&mut out, &tap(&mut e, "か"));
    let mark = tap(&mut e, "゙");
    assert!(
        mark.contains(&Action::DeleteBefore("か".to_string())),
        "{mark:?}"
    );
    apply(&mut out, &mark);
    assert_eq!(out, "が");
    let plain = tap(&mut e, "ん");
    assert!(!plain.iter().any(|a| matches!(a, Action::DeleteBefore(_))));
    apply(&mut out, &plain);
    assert_eq!(out, "がん");
}

#[test]
fn japanese_types_kana_and_loanword_sounds() {
    let mut e = engine(JAPANESE, &["や"]);
    let mut out = Typed::default();
    apply(&mut out, &tap(&mut e, "かな"));
    assert_eq!(e.state().screen, "カナ");
    apply(&mut out, &tap(&mut e, "濁点カナ"));
    apply(&mut out, &swipe(&mut e, "ア", Some(144.0)));
    apply(&mut out, &tap(&mut e, "小カナ"));
    apply(&mut out, &tap(&mut e, "ァ"));
    assert_eq!(out, "ヴァ");
    assert_eq!(
        elements(key(&e, "カナ", "ヤ")),
        ["ヤ", "\u{1B120}", "ユ", "\u{1B121}", "ヨ"]
    );
    assert_eq!(
        elements(key(&e, "main", "わ")),
        ["わ", "ゐ", "\u{1B11F}", "ゑ", "を"]
    );
}

#[test]
fn japanese_converts_with_the_bundled_skk_dictionary() {
    let parsed = layout::parse_layout(JAPANESE).expect("layout").value;
    let conversion = parsed.conversion.expect("conversion");
    let skk = conversion
        .sources
        .iter()
        .find(|s| s.format == ConversionFormat::Skk)
        .expect("SKK source");
    let path = format!(
        "{}/../packs/japanese/{}",
        env!("CARGO_MANIFEST_DIR"),
        skk.file
    );
    let data = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut table = converter(ConversionEngine::Table, &parsed.inflection);
    table.add_source(&data).expect("dictionary");
    assert!(table.candidates("かんじ", 64).iter().any(|c| c == "漢字"));
    assert!(table
        .candidates("おくった", 64)
        .iter()
        .any(|c| c == "送った"));
    assert!(table.candidates("かいた", 64).iter().any(|c| c == "書いた"));
    let mut e = engine(JAPANESE, &[]);
    e.add_conversion_source("japanese", &data).expect("source");
    let mut out = Typed::default();
    apply(&mut out, &swipe(&mut e, "か", Some(0.0)));
    apply(&mut out, &tap(&mut e, "ん"));
    apply(&mut out, &tap(&mut e, "濁点"));
    apply(&mut out, &swipe(&mut e, "ざ", Some(72.0)));
    assert_eq!(out, "かんじ");
    assert!(out.done.is_empty());
    let picked = e
        .state()
        .suggestions
        .first()
        .map(|s| s.text.clone())
        .expect("candidates");
    apply(&mut out, &tap(&mut e, "space"));
    assert_eq!(out.done, picked);
}
