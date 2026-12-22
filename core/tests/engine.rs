use swarachakra_core::engine::*;
use swarachakra_core::layout::KeyAction;
use swarachakra_core::state::Placement;

use swarachakra_core::Translations;

const MR: &[u8] = include_bytes!("fixtures/mr.toml");
const EN: &[u8] = include_bytes!("fixtures/en.toml");
const UR: &[u8] = include_bytes!("fixtures/ur.toml");
const KEY_SIZE: f32 = 100.0;
const OFFSET: f32 = 100.0;
const RADIUS: f32 = 80.0;
const DEAD: f32 = 20.0;
const KEYBOARD: RectPx = RectPx {
    x: 0.0,
    y: 0.0,
    width: 1200.0,
    height: 600.0,
};
const TIGHT: RectPx = RectPx {
    x: 0.0,
    y: 0.0,
    width: 1000.0,
    height: 300.0,
};
const OPTICAL: PointPx = PointPx { x: 500.0, y: 150.0 };
const SCHOOL: &str = "स्कूल";
const DEFAULTS: &str = "format_version = 1\n";
const SENTENCE: &str = "alpha beta gamma delta epsilon";
const LETTERS: [&str; 13] = [
    "n", "o", "l", "i", "s", "p", "e", " ", "a", "t", "l", "e", "d",
];

const ESCALATION_ON: &str = r#"format_version = 1
[global]
backspace_repeat_escalation = true
"#;

const ESCALATION_CODE_POINT: &str = r#"format_version = 1
[global]
backspace_repeat_escalation = true
[layout.mr]
backspace = "code_point"
"#;

const LAST_INPUT: &str = r#"format_version = 1
[layout.mr]
backspace = "last_input"
"#;

const PLAIN: &str = r#"format_version = 1
[layout]
id = "t"
name = "Test"
script = "Latn"
[screen.main]
keys = ["x", "y"]
"#;

const URDU_SWIPE: &str = r#"format_version = 1
[layout.ur]
swipe = true
"#;

const MASTER: &[u8] = b"format_version = 1\nlayouts = [\"x.toml\"]\n";

const ROW: usize = 11;

fn engine(layout: &[u8], settings: &str) -> Engine {
    let mut engine = match Engine::new(MASTER, &[layout], settings.as_bytes()) {
        Ok(engine) => engine,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    engine.handle_event(Event::SetWheel {
        start_angle: -18.0,
        per_key: vec![("dquote".to_string(), 90.0)],
        compass: Vec::new(),
        share_empty: Vec::new(),
    });
    engine
}

fn add_geometry(engine: &mut Engine, screen: &str) {
    add_geometry_with(engine, screen, OFFSET, KEYBOARD);
}

fn add_geometry_with(engine: &mut Engine, screen: &str, offset: f32, keyboard: RectPx) {
    let mut keys = Vec::new();
    for (i, key) in engine.layout().screens[screen].keys.iter().enumerate() {
        let (row, column) = (i / ROW, i % ROW);
        let rect = RectPx {
            x: offset + column as f32 * KEY_SIZE,
            y: offset + row as f32 * KEY_SIZE,
            width: KEY_SIZE,
            height: KEY_SIZE,
        };
        keys.push((key.id.clone(), rect));
    }
    let event = Event::SetGeometry {
        screen: screen.to_string(),
        keyboard_rect: keyboard,
        optical_center: OPTICAL,
        keys,
        chakra_radius_px: RADIUS,
    };
    engine.handle_event(event);
}

fn center(row: usize, column: usize) -> (f32, f32) {
    let x = OFFSET + (column as f32 + 0.5) * KEY_SIZE;
    let y = OFFSET + (row as f32 + 0.5) * KEY_SIZE;
    (x, y)
}

fn polar(from: PointPx, degrees: f32, distance: f32) -> (f32, f32) {
    let radians = degrees.to_radians();
    let x = from.x + distance * radians.sin();
    let y = from.y - distance * radians.cos();
    (x, y)
}

fn touch_move(x: f32, y: f32) -> Event {
    Event::TouchMove { id: 1, x, y, t: 0 }
}

fn highlighted(engine: &Engine) -> Option<u8> {
    engine.state().array.and_then(|c| c.highlighted)
}

fn tap_id(engine: &mut Engine, id: &str, t: u64) -> Vec<Action> {
    let screen = engine.state().screen;
    let keys = &engine.layout().screens[&screen].keys;
    let i = keys.iter().position(|k| k.id == id).expect("key on screen");
    tap(engine, i / ROW, i % ROW, t)
}

fn down(x: f32, y: f32, t: u64) -> Event {
    Event::TouchDown { id: 1, x, y, t }
}

fn up(x: f32, y: f32, t: u64) -> Event {
    Event::TouchUp { id: 1, x, y, t }
}

fn tap(engine: &mut Engine, row: usize, column: usize, t: u64) -> Vec<Action> {
    let (x, y) = center(row, column);
    let mut actions = engine.handle_event(down(x, y, t));
    actions.extend(engine.handle_event(up(x, y, t + 50)));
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

fn deletions(actions: &[Action]) -> Vec<String> {
    let mut out = Vec::new();
    for action in actions {
        if let Action::DeleteBefore(text) = action {
            out.push(text.clone());
        }
    }
    out
}

fn context(engine: &mut Engine, text: &str) {
    let field = FieldInfo::default();
    let before_cursor = text.to_string();
    engine.handle_event(Event::Context {
        field,
        before_cursor,
        has_selection: false,
    });
}

fn hold_backspace(settings: &str, text: &str, repeats: u64) -> Vec<String> {
    let mut e = engine(MR, settings);
    add_geometry(&mut e, "main");
    context(&mut e, text);
    let (x, y) = center(1, 5);
    let mut actions = e.handle_event(down(x, y, 0));
    let mut t = BACKSPACE_REPEAT_DELAY_MS;
    for _ in 0..repeats {
        actions.extend(e.handle_event(Event::Timer { t }));
        t += BACKSPACE_REPEAT_INTERVAL_MS;
    }
    actions.extend(e.handle_event(up(x, y, t)));
    actions.extend(e.handle_event(Event::Timer { t: t + 1000 }));
    deletions(&actions)
}

fn press_backspace(settings: &str, presses: usize) -> Vec<String> {
    let mut e = engine(MR, settings);
    context(&mut e, SENTENCE);
    let mut actions = Vec::new();
    for i in 0..presses {
        let event = Event::KeyDown {
            key: PhysKey::Backspace,
            mods: Mods::default(),
            repeat: i > 0,
            t: 0,
        };
        actions.extend(e.handle_event(event));
    }
    deletions(&actions)
}

fn expected(letters: usize, words: &[&'static str]) -> Vec<&'static str> {
    let mut out = LETTERS[..letters].to_vec();
    out.extend(words);
    out
}

#[test]
fn tapping_a_non_chakra_key_commits_its_text() {
    let mut e = engine(PLAIN.as_bytes(), DEFAULTS);
    add_geometry(&mut e, "main");
    let actions = tap(&mut e, 0, 0, 0);
    assert_eq!(commits(&actions), ["x"]);
    assert!(actions.contains(&Action::Feedback(Feedback::KeyTap)));
}

#[test]
fn tapping_a_chakra_key_without_moving_commits_its_own_text() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    assert_eq!(commits(&tap(&mut e, 0, 1, 0)), ["क"]);
    assert_eq!(commits(&tap(&mut e, 0, 0, 100)), ["अ"]);
}

#[test]
fn nukta_then_a_key_commits_it_and_returns_to_main() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    add_geometry(&mut e, "nukta");
    let opened = tap(&mut e, 1, 0, 0);
    assert!(commits(&opened).is_empty());
    assert_eq!(e.state().screen, "nukta");
    let actions = tap(&mut e, 0, 0, 100);
    assert_eq!(commits(&actions), ["क\u{93c}"]);
    assert_eq!(e.state().screen, "main");
}

#[test]
fn trakar_then_a_key_commits_the_combined_form_and_returns() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    add_geometry(&mut e, "trakar");
    tap(&mut e, 1, 1, 0);
    assert_eq!(e.state().screen, "trakar");
    assert_eq!(commits(&tap(&mut e, 0, 1, 100)), ["क्र"]);
    assert_eq!(e.state().screen, "main");
}

#[test]
fn backspace_keeps_a_one_key_screen_open() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    add_geometry(&mut e, "nukta");
    context(&mut e, SCHOOL);
    tap(&mut e, 1, 0, 0);
    let event = Event::KeyDown {
        key: PhysKey::Backspace,
        mods: Mods::default(),
        repeat: false,
        t: 50,
    };
    assert_eq!(deletions(&e.handle_event(event)), ["ल"]);
    assert_eq!(e.state().screen, "nukta");
    assert_eq!(commits(&tap(&mut e, 0, 0, 200)), ["क\u{93c}"]);
    assert_eq!(e.state().screen, "main");
}

#[test]
fn action_keys() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    assert_eq!(commits(&tap(&mut e, 1, 4, 0)), [" "]);
    assert_eq!(commits(&tap(&mut e, 1, 6, 100)), ["\n"]);
    let mut en = engine(EN, DEFAULTS);
    add_geometry(&mut en, "main");
    let actions = tap_id(&mut en, "next", 0);
    assert!(actions.contains(&Action::StateChanged));
    assert!(!actions.contains(&Action::NextLayout));
    assert_eq!(en.state().layout, "en");
}

#[test]
fn pressed_key_is_in_the_state_while_touched() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    let (x, y) = center(1, 2);
    e.handle_event(down(x, y, 0));
    assert_eq!(e.state().pressed.as_deref(), Some("rafar"));
    e.handle_event(up(x, y, 10));
    assert_eq!(e.state().pressed, None);
    assert!(e.handle_event(down(-5.0, -5.0, 20)).is_empty());
}

#[test]
fn swipe_setting_selects_the_swipe_arrangement() {
    let mut chakra = engine(UR, DEFAULTS);
    add_geometry(&mut chakra, "main");
    assert_eq!(commits(&tap(&mut chakra, 0, 0, 0)), ["ا"]);
    let mut swipe = engine(UR, URDU_SWIPE);
    let arrangement = swipe
        .layout()
        .swipe_screens
        .clone()
        .expect("swipe arrangement");
    let keys = arrangement["main"].keys.iter().enumerate().map(|(i, key)| {
        let rect = RectPx {
            x: OFFSET + (i % ROW) as f32 * KEY_SIZE,
            y: OFFSET + (i / ROW) as f32 * KEY_SIZE,
            width: KEY_SIZE,
            height: KEY_SIZE,
        };
        (key.id.clone(), rect)
    });
    swipe.handle_event(Event::SetGeometry {
        screen: "main".to_string(),
        keyboard_rect: KEYBOARD,
        optical_center: OPTICAL,
        keys: keys.collect(),
        chakra_radius_px: RADIUS,
    });
    assert_eq!(commits(&tap(&mut swipe, 0, 0, 0)), ["ط"]);
}

#[test]
fn touch_hold_escalates_to_words_after_the_threshold() {
    let deleted = hold_backspace(ESCALATION_ON, SENTENCE, 12);
    assert_eq!(deleted, expected(11, &["de", "gamma "]));
}

#[test]
fn touch_hold_without_escalation_never_deletes_words() {
    let deleted = hold_backspace(DEFAULTS, SENTENCE, 12);
    assert_eq!(deleted, expected(13, &[]));
}

#[test]
fn physical_repeat_escalates_to_words_after_the_threshold() {
    let deleted = press_backspace(ESCALATION_ON, 12);
    assert_eq!(deleted, expected(11, &["de"]));
    assert_eq!(press_backspace(DEFAULTS, 12), expected(12, &[]));
}

#[test]
fn escalation_works_with_every_mode() {
    let held = hold_backspace(ESCALATION_CODE_POINT, SENTENCE, 12);
    assert_eq!(held, expected(11, &["de", "gamma "]));
    let pressed = press_backspace(ESCALATION_CODE_POINT, 12);
    assert_eq!(pressed, expected(11, &["de"]));
}

#[test]
fn the_text_mirror_deletes_successive_units() {
    let deleted = hold_backspace(DEFAULTS, SCHOOL, 3);
    assert_eq!(deleted, ["ल", "स्कू"]);
}

#[test]
fn the_text_mirror_follows_commits() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    tap(&mut e, 0, 0, 0);
    let deleted = tap(&mut e, 1, 5, 100);
    assert_eq!(deletions(&deleted), ["अ"]);
    assert!(deletions(&tap(&mut e, 1, 5, 200)).is_empty());
}

#[test]
fn timers_before_they_are_due_do_nothing() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    context(&mut e, SCHOOL);
    let (x, y) = center(1, 5);
    e.handle_event(down(x, y, 0));
    assert!(e.handle_event(Event::Timer { t: 100 }).is_empty());
}

#[test]
fn physical_backspace_without_context_passes_through() {
    let mut e = engine(MR, DEFAULTS);
    let event = Event::KeyDown {
        key: PhysKey::Backspace,
        mods: Mods::default(),
        repeat: false,
        t: 0,
    };
    assert_eq!(e.handle_event(event), [Action::PassThrough]);
}

#[test]
fn action_keys_have_translatable_default_labels() {
    let t = Translations::new();
    assert_eq!(KeyAction::Backspace.label_id(), "label-backspace");
    assert_eq!(t.message(KeyAction::Hide.label_id(), &[]), "Hide keyboard");
}

#[test]
fn chakra_slot_appends_its_matra_and_the_dead_zone_selects_nothing() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    let (x, y) = center(0, 1);
    e.handle_event(down(x, y, 0));
    let chakra = e.state().array.expect("chakra opens");
    assert_eq!(chakra.placement, Placement::AtTouch);
    e.handle_event(touch_move(x + 50.0, y));
    assert_eq!(commits(&e.handle_event(up(x + 50.0, y, 10))), ["की"]);
    e.handle_event(down(x, y, 20));
    e.handle_event(touch_move(x, y - 10.0));
    assert_eq!(commits(&e.handle_event(up(x, y - 10.0, 30))), ["क"]);
}

#[test]
fn touch_cancel_during_a_chakra_commits_nothing() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    let (x, y) = center(0, 1);
    e.handle_event(down(x, y, 0));
    e.handle_event(touch_move(x + 50.0, y));
    let cancelled = e.handle_event(Event::TouchCancel { id: 1, t: 10 });
    assert!(commits(&cancelled).is_empty());
    assert!(e.state().array.is_none());
}

#[test]
fn edge_chakra_moves_to_the_optical_center_with_hysteresis() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry_with(&mut e, "main", 0.0, TIGHT);
    e.handle_event(down(50.0, 50.0, 0));
    let chakra = e.state().array.expect("chakra opens");
    assert_eq!(chakra.placement, Placement::Moved);
    assert_eq!(chakra.center_px, OPTICAL);
    e.handle_event(touch_move(90.0, 50.0));
    assert_eq!(highlighted(&e), Some(3));
    let (x, y) = polar(OPTICAL, 200.0, 40.0);
    e.handle_event(touch_move(x, y));
    assert_eq!(highlighted(&e), Some(6));
    let (x, y) = polar(OPTICAL, 200.0, 80.0);
    e.handle_event(touch_move(x, y));
    assert_eq!(highlighted(&e), Some(6));
    let (x, y) = polar(OPTICAL, 200.0, 100.0);
    e.handle_event(touch_move(x, y));
    assert_eq!(highlighted(&e), Some(4));
    let (x, y) = polar(OPTICAL, 200.0, 80.0);
    e.handle_event(touch_move(x, y));
    assert_eq!(highlighted(&e), Some(4));
    let (x, y) = polar(OPTICAL, 200.0, 30.0);
    e.handle_event(touch_move(x, y));
    e.handle_event(touch_move(OPTICAL.x + 5.0, OPTICAL.y));
    assert_eq!(highlighted(&e), None);
}

#[test]
fn at_touch_chakra_gives_the_same_selection_by_both_rules() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    let (x, y) = center(0, 4);
    let start = PointPx { x, y };
    e.handle_event(down(x, y, 0));
    let chakra = e.state().array.expect("chakra opens");
    assert_eq!(chakra.center_px, start);
    for (dx, dy) in [
        (10.0, -30.0),
        (25.0, -25.0),
        (60.0, 5.0),
        (-3.0, 4.0),
        (-40.0, 40.0),
    ] {
        let at = PointPx {
            x: x + dx,
            y: y + dy,
        };
        e.handle_event(touch_move(at.x, at.y));
        let rule1 = chakra::element_at(start, at, 10, -18.0, DEAD);
        let rule2 = chakra::element_at(chakra.center_px, at, 10, -18.0, DEAD);
        assert_eq!(highlighted(&e), rule1);
        assert_eq!(rule1, rule2);
    }
}

#[test]
fn last_input_undoes_the_chakra_output_and_falls_back_after_context() {
    let mut e = engine(MR, LAST_INPUT);
    add_geometry(&mut e, "main");
    context(&mut e, "नमस्ते ");
    let (x, y) = center(0, 1);
    let (sx, sy) = polar(PointPx { x, y }, 54.0, 50.0);
    e.handle_event(down(x, y, 0));
    e.handle_event(touch_move(sx, sy));
    assert_eq!(commits(&e.handle_event(up(x, y, 10))), ["कि"]);
    assert_eq!(deletions(&tap(&mut e, 1, 5, 20)), ["कि"]);
    assert_eq!(deletions(&tap(&mut e, 1, 5, 40)), [" "]);
    e.handle_event(down(x, y, 60));
    e.handle_event(touch_move(sx, sy));
    e.handle_event(up(x, y, 70));
    context(&mut e, "abc");
    assert_eq!(deletions(&tap(&mut e, 1, 5, 80)), ["c"]);
}

fn moved_under_finger(e: &mut Engine) {
    let mut keys = Vec::new();
    for (i, key) in e.layout().screens["main"].keys.iter().enumerate() {
        let rect = RectPx {
            x: (i % ROW) as f32 * KEY_SIZE,
            y: (i / ROW) as f32 * KEY_SIZE,
            width: KEY_SIZE,
            height: KEY_SIZE,
        };
        keys.push((key.id.clone(), rect));
    }
    e.handle_event(Event::SetGeometry {
        screen: "main".to_string(),
        keyboard_rect: TIGHT,
        optical_center: PointPx { x: 100.0, y: 100.0 },
        keys,
        chakra_radius_px: RADIUS,
    });
}

#[test]
fn a_moved_chakra_under_the_finger_waits_for_movement() {
    let mut e = engine(MR, DEFAULTS);
    moved_under_finger(&mut e);
    e.handle_event(down(50.0, 50.0, 0));
    assert_eq!(
        e.state().array.expect("chakra opens").placement,
        Placement::Moved
    );
    e.handle_event(touch_move(55.0, 50.0));
    assert_eq!(highlighted(&e), None);
    e.handle_event(touch_move(50.0, 50.0 - DEAD - 5.0));
    assert!(highlighted(&e).is_some());
    e.handle_event(Event::TouchCancel { id: 1, t: 1 });

    e.handle_event(down(50.0, 50.0, 10));
    e.handle_event(touch_move(58.0, 54.0));
    assert_eq!(commits(&e.handle_event(up(58.0, 54.0, 20))), ["अ"]);
}

fn selected(e: &mut Engine, has_selection: bool) {
    e.handle_event(Event::Context {
        field: FieldInfo::default(),
        before_cursor: SENTENCE.to_string(),
        has_selection,
    });
}

#[test]
fn backspace_with_a_selection_deletes_only_the_selection() {
    for settings in [
        DEFAULTS,
        "format_version = 1\n[layout.mr]\nbackspace = \"word\"\n",
    ] {
        let mut e = engine(MR, settings);
        add_geometry(&mut e, "main");
        selected(&mut e, true);
        let (x, y) = center(1, 5);
        let pressed = e.handle_event(down(x, y, 0));
        assert!(pressed.contains(&Action::DeleteSelection), "{pressed:?}");
        assert!(deletions(&pressed).is_empty());
        selected(&mut e, false);
        let repeat = e.handle_event(Event::Timer {
            t: BACKSPACE_REPEAT_DELAY_MS,
        });
        assert!(!deletions(&repeat).is_empty(), "{repeat:?}");
        e.handle_event(up(x, y, BACKSPACE_REPEAT_DELAY_MS + 1));

        selected(&mut e, true);
        let physical = e.handle_event(Event::KeyDown {
            key: PhysKey::Backspace,
            mods: Mods::default(),
            repeat: false,
            t: 5000,
        });
        assert!(physical.contains(&Action::DeleteSelection), "{physical:?}");
        assert!(deletions(&physical).is_empty());
    }
}
