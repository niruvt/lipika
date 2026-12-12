use swarachakra_core::engine::*;
use swarachakra_core::layout::{self, KeyContent};
use swarachakra_core::message::ids;
use swarachakra_core::settings::BackspaceMode;

const MR: &[u8] = include_bytes!("../../layouts/mr.toml");
const EN: &[u8] = include_bytes!("../../layouts/en.toml");
const KN: &[u8] = include_bytes!("../../layouts/kn.toml");
const UR: &[u8] = include_bytes!("../../layouts/ur.toml");
const MASTER: &[u8] = include_bytes!("../../layouts/master.toml");
const ONE: &[u8] = b"format_version = 1\nlayouts = [\"x.toml\"]\n";
const THREE: &[u8] = b"format_version = 1\nlayouts = [\"mr.toml\", \"en.toml\", \"kn.toml\"]\n";
const DEFAULTS: &str = "format_version = 1\n";
const KEY_SIZE: f32 = 100.0;
const OFFSET: f32 = 100.0;
const KEYBOARD: RectPx = RectPx {
    x: 0.0,
    y: 0.0,
    width: 1200.0,
    height: 600.0,
};
const OPTICAL: PointPx = PointPx { x: 500.0, y: 150.0 };

const TEST_LAYOUT: &str = r#"format_version = 1
[layout]
id = "t"
name = "Test"
script = "Latn"
directions = 2

[defaults]
chakra = "r"

[chakra.r]
ring = ["a", "b"]

[key.dot]
label = "."
chakra = false
long_press = { keys = ["!", "?"] }

[key.y]
label = "y"
long_press = { action = "hide" }

[[screen.main.row]]
keys = ["x", "@gap", "@y", "@dot"]
"#;

const GENERATED: &str = r#"format_version = 1
[layout]
id = "g"
name = "Generated"
script = "Deva"

[groups]
consonants = ["क", "ख", "र"]
ra = ["र"]

[key.bksp]
action = "backspace"

[[screen.main.row]]
keys = ["क", "र", "ख", "@bksp"]

[screen.trakar]
generate = { base = "main", keys = "$consonants - $ra", suffix = "्र", others = "blank" }
"#;

fn layout_engine(master: &[u8], layouts: &[&[u8]], settings: &str) -> Engine {
    match Engine::new(master, layouts, settings.as_bytes()) {
        Ok(engine) => engine,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    }
}

fn engine(layout: &[u8]) -> Engine {
    layout_engine(ONE, &[layout], DEFAULTS)
}

fn engine_errors(master: &[u8], layouts: &[&[u8]], settings: &str) -> Vec<&'static str> {
    match Engine::new(master, layouts, settings.as_bytes()) {
        Ok(_) => panic!("engine accepted, expected errors"),
        Err(errors) => errors.iter().map(|m| m.id).collect(),
    }
}

fn layout_errors(text: &str) -> Vec<&'static str> {
    match layout::parse_layout(text.as_bytes()) {
        Ok(_) => panic!("layout accepted, expected errors:\n{text}"),
        Err(errors) => errors.iter().map(|m| m.id).collect(),
    }
}

fn parse(bytes: &[u8]) -> layout::Layout {
    match layout::parse_layout(bytes) {
        Ok(parsed) => parsed.value,
        Err(errors) => panic!("layout rejected: {errors:?}"),
    }
}

fn mr_text() -> String {
    String::from_utf8(MR.to_vec()).expect("utf-8")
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
        optical_center: OPTICAL,
        keys,
        chakra_radius_px: 80.0,
    });
}

fn center(row: usize, column: usize) -> (f32, f32) {
    let x = OFFSET + (column as f32 + 0.5) * KEY_SIZE;
    let y = OFFSET + (row as f32 + 0.5) * KEY_SIZE;
    (x, y)
}

fn down(row: usize, column: usize, t: u64) -> Event {
    let (x, y) = center(row, column);
    Event::TouchDown { id: 1, x, y, t }
}

fn up(row: usize, column: usize, t: u64) -> Event {
    let (x, y) = center(row, column);
    Event::TouchUp { id: 1, x, y, t }
}

fn tap(engine: &mut Engine, row: usize, column: usize, t: u64) -> Vec<Action> {
    let mut actions = engine.handle_event(down(row, column, t));
    actions.extend(engine.handle_event(up(row, column, t + 50)));
    actions
}

fn swipe(engine: &mut Engine, row: usize, column: usize, degrees: f32, t: u64) -> Vec<Action> {
    let (x, y) = center(row, column);
    let radians = degrees.to_radians();
    let (sx, sy) = (x + 50.0 * radians.sin(), y - 50.0 * radians.cos());
    let mut actions = engine.handle_event(down(row, column, t));
    actions.extend(engine.handle_event(Event::TouchMove {
        id: 1,
        x: sx,
        y: sy,
        t: t + 10,
    }));
    actions.extend(engine.handle_event(Event::TouchUp {
        id: 1,
        x: sx,
        y: sy,
        t: t + 20,
    }));
    actions
}

fn hold(engine: &mut Engine, row: usize, column: usize) -> Vec<Action> {
    let mut actions = engine.handle_event(down(row, column, 0));
    actions.extend(engine.handle_event(Event::Timer { t: 399 }));
    actions.extend(engine.handle_event(Event::Timer { t: 400 }));
    actions.extend(engine.handle_event(up(row, column, 450)));
    actions
}

fn commits(actions: &[Action]) -> Vec<String> {
    let mut out = Vec::new();
    for action in actions {
        if let Action::Commit(text) = action {
            out.push(text.clone());
        }
    }
    out
}

fn context(engine: &mut Engine, text: &str) {
    engine.handle_event(Event::Context {
        field: FieldInfo::default(),
        before_cursor: text.to_string(),
    });
}

fn prefix(engine: &Engine) -> Option<String> {
    engine.state().preview.map(|p| p.prefix)
}

#[test]
fn a_gap_holds_space_and_does_nothing() {
    let mut e = engine(TEST_LAYOUT.as_bytes());
    add_geometry(&mut e, "main");
    let gap = &e.layout().screens["main"].rows[0].keys[1];
    assert_eq!(gap.content, KeyContent::Gap);
    assert!(!gap.swipeable && gap.chakra.is_none());
    assert!(e.handle_event(down(0, 1, 0)).is_empty());
    assert!(e.state().chakra.is_none() && e.state().pressed.is_none());
    assert!(e.handle_event(up(0, 1, 50)).is_empty());
    let named = TEST_LAYOUT.replace("[key.dot]", "[key.gap]\nlabel = \"g\"\n\n[key.dot]");
    assert!(layout_errors(&named).contains(&ids::LAYOUT_RESERVED_KEY));
}

#[test]
fn group_expressions_combine_left_to_right() {
    let mr = parse(MR);
    assert!(mr.groups["consonants"].contains(&"र".to_string()));
    let trakar = &mr.screens["trakar"].rows[0].keys;
    assert_eq!(trakar[10].text(), Some("र"));
    assert_eq!(trakar[2].text(), Some("ख्र"));
    let unknown = GENERATED.replace("$consonants - $ra", "$consonants - $nope");
    assert!(layout_errors(&unknown).contains(&ids::LAYOUT_UNDEFINED_GROUP));
}

#[test]
fn generated_screens_replace_keys_in_place() {
    let mr = parse(MR);
    let main = &mr.screens["main"].rows[0].keys;
    let trakar = &mr.screens["trakar"].rows[0].keys;
    assert_eq!(trakar[1].text(), Some("क्र"));
    assert_eq!(trakar[1].chakra, main[1].chakra);
    assert_eq!(trakar[0].text(), Some("अ"));
    assert_eq!(mr.screens["rafar"].rows[0].keys[1].text(), Some("र्क"));
    let blank = parse(GENERATED.as_bytes());
    let keys = &blank.screens["trakar"].rows[0].keys;
    assert_eq!(keys[0].text(), Some("क्र"));
    assert_eq!(keys[1].content, KeyContent::Gap);
    assert_eq!(keys[2].text(), Some("ख्र"));
    assert_eq!(keys[3].action, Some(layout::KeyAction::Backspace));
    let both = format!("{GENERATED}[[screen.trakar.row]]\nkeys = [\"क\"]\n");
    assert!(layout_errors(&both).contains(&ids::LAYOUT_SCREEN_BOTH));
    let bare = GENERATED.replace(", suffix = \"्र\"", "");
    assert!(layout_errors(&bare).contains(&ids::LAYOUT_GENERATE_NEEDS_AFFIX));
}

#[test]
fn redundant_preview_triggers_are_rejected() {
    let text = mr_text().replace("starts_after = [\"्\"]", "starts_after = [\"्\", \"र्\"]");
    assert!(layout_errors(&text).contains(&ids::LAYOUT_PREVIEW_REDUNDANT));
    let same = mr_text().replace("starts_after = [\"्\"]", "starts_after = [\"्\", \"्\"]");
    assert!(layout_errors(&same).contains(&ids::LAYOUT_PREVIEW_REDUNDANT));
}

#[test]
fn preview_follows_the_halant() {
    let mut e = engine(MR);
    add_geometry(&mut e, "main");
    assert_eq!(commits(&swipe(&mut e, 0, 1, -18.0, 0)), ["क्"]);
    let preview = e.state().preview.expect("conjunct preview");
    assert_eq!(preview.prefix, "क्");
    assert!(preview.keys.contains(&"ख".to_string()));
    assert_eq!(commits(&swipe(&mut e, 0, 2, -18.0, 100)), ["ख्"]);
    assert_eq!(prefix(&e).as_deref(), Some("क्ख्"));
    assert_eq!(commits(&swipe(&mut e, 0, 2, 18.0, 200)), ["खा"]);
    assert_eq!(prefix(&e), None);
    swipe(&mut e, 0, 1, -18.0, 300);
    assert!(prefix(&e).is_some());
    assert_eq!(commits(&tap(&mut e, 1, 4, 400)), [" "]);
    assert_eq!(prefix(&e), None);
    swipe(&mut e, 0, 1, -18.0, 500);
    context(&mut e, "abc");
    assert_eq!(prefix(&e), None);
}

#[test]
fn long_press_runs_its_action_after_the_delay() {
    let mut e = engine(MR);
    add_geometry(&mut e, "main");
    let first = e.handle_event(down(1, 4, 0));
    assert!(first.contains(&Action::RequestTimer { at: 400 }));
    assert!(e.handle_event(Event::Timer { t: 399 }).is_empty());
    assert!(e
        .handle_event(Event::Timer { t: 400 })
        .contains(&Action::NextInputMethod));
    assert!(commits(&e.handle_event(up(1, 4, 450))).is_empty());
}

#[test]
fn long_press_lock_keeps_the_screen_until_pressed_again() {
    let mut e = engine(MR);
    add_geometry(&mut e, "main");
    add_geometry(&mut e, "nukta");
    hold(&mut e, 1, 0);
    assert_eq!(e.state().screen, "nukta");
    assert_eq!(commits(&tap(&mut e, 0, 0, 500)), ["क\u{93c}"]);
    assert_eq!(e.state().screen, "nukta");
    assert_eq!(commits(&tap(&mut e, 0, 1, 600)), ["ख\u{93c}"]);
    tap(&mut e, 0, 8, 700);
    assert_eq!(e.state().screen, "main");
}

#[test]
fn a_lock_key_must_be_on_its_screen() {
    let text = mr_text().replace(", \"@nukta\"]", "]");
    assert!(layout_errors(&text).contains(&ids::LAYOUT_LOCK_NOT_ON_SCREEN));
}

#[test]
fn long_press_keys_open_a_one_key_page() {
    let mut e = engine(TEST_LAYOUT.as_bytes());
    add_geometry(&mut e, "main");
    hold(&mut e, 0, 3);
    assert_eq!(e.state().screen, "long_press.dot");
    add_geometry(&mut e, "long_press.dot");
    assert_eq!(commits(&tap(&mut e, 0, 1, 500)), ["?"]);
    assert_eq!(e.state().screen, "main");
}

#[test]
fn long_press_never_fires_on_an_open_chakra() {
    let mut e = engine(TEST_LAYOUT.as_bytes());
    add_geometry(&mut e, "main");
    let actions = hold(&mut e, 0, 2);
    assert!(!actions.contains(&Action::Hide));
    assert_eq!(commits(&actions), ["y"]);
}

#[test]
fn layouts_follow_settings_order_limited_to_enabled() {
    let e = layout_engine(MASTER, &[MR, EN, UR, KN], DEFAULTS);
    assert_eq!(e.state().layout, "mr");
    let all = [MR, EN, KN];
    let settings = "format_version = 1\n[global]\nlayout_order = [\"en\"]\n";
    let mut e = layout_engine(THREE, &all, settings);
    assert_eq!(e.state().layout, "en");
    add_geometry(&mut e, "main");
    tap(&mut e, 3, 0, 0);
    assert_eq!(e.state().layout, "mr");
    let limited = "format_version = 1\n[global]\nlayout_order = [\"en\", \"zz\"]\nenabled = [\"kn\", \"en\"]\n";
    let mut e = layout_engine(THREE, &all, limited);
    assert!(e
        .warnings()
        .iter()
        .any(|m| m.id == ids::SETTINGS_UNKNOWN_LAYOUT));
    add_geometry(&mut e, "main");
    tap(&mut e, 3, 0, 0);
    assert_eq!(e.state().layout, "kn");
    let none = "format_version = 1\n[global]\nenabled = [\"zz\"]\n";
    let found = engine_errors(THREE, &all, none);
    assert!(found.contains(&ids::SETTINGS_NO_LAYOUT_ENABLED));
    let twice = b"format_version = 1\nlayouts = [\"a.toml\", \"b.toml\"]\n";
    let found = engine_errors(twice, &[MR, MR], DEFAULTS);
    assert!(found.contains(&ids::MASTER_DUPLICATE_LAYOUT));
    assert!(engine_errors(THREE, &[MR], DEFAULTS).contains(&ids::MASTER_LAYOUT_COUNT));
}

#[test]
fn backspace_modes_depend_on_the_script() {
    let all = [MR, EN, KN];
    let e = layout_engine(THREE, &all, DEFAULTS);
    assert_eq!(e.backspace_modes("mr")[0], BackspaceMode::Grapheme);
    assert_eq!(e.backspace_modes("en")[0], BackspaceMode::Grapheme);
    let kn = e.backspace_modes("kn");
    assert_eq!(kn[0], BackspaceMode::Akshara);
    assert!(!kn.contains(&BackspaceMode::Grapheme));
    assert_eq!(parse(KN).backspace, BackspaceMode::Akshara);
    let asks = "format_version = 1\n[layout.kn]\nbackspace = \"grapheme\"\n";
    let found = engine_errors(THREE, &all, asks);
    assert!(found.contains(&ids::SETTINGS_BACKSPACE_UNAVAILABLE));
    let kn_text = std::str::from_utf8(KN).expect("utf-8");
    let declared = kn_text.replace("directions = 4", "directions = 4\nbackspace = \"grapheme\"");
    assert!(layout_errors(&declared).contains(&ids::LAYOUT_BACKSPACE_UNAVAILABLE));
}
