use swarachakra_core::engine::*;
use swarachakra_core::layout::KeyAction;

use swarachakra_core::Translations;

const MR: &[u8] = include_bytes!("../../layouts/mr.toml");
const EN: &[u8] = include_bytes!("../../layouts/en.toml");
const UR: &[u8] = include_bytes!("../../layouts/ur.toml");
const KEY_SIZE: f32 = 100.0;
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
backspace = "code_point"
backspace_repeat_escalation = true
"#;

const URDU_SWIPE: &str = r#"format_version = 1
[layout.ur]
swipe = true
"#;

fn engine(layout: &[u8], settings: &str) -> Engine {
    match Engine::new(layout, settings.as_bytes()) {
        Ok(engine) => engine,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    }
}

fn add_geometry(engine: &mut Engine, screen: &str) {
    let mut keys = Vec::new();
    for (row, keys_in_row) in engine.layout().screens[screen].rows.iter().enumerate() {
        for column in 0..keys_in_row.keys.len() {
            let rect = RectPx {
                x: column as f32 * KEY_SIZE,
                y: row as f32 * KEY_SIZE,
                width: KEY_SIZE,
                height: KEY_SIZE,
            };
            keys.push((KeyRef { row, column }, rect));
        }
    }
    let event = Event::SetGeometry {
        screen: screen.to_string(),
        keyboard_rect: RectPx::default(),
        optical_center: PointPx::default(),
        keys,
        chakra_radius_px: 80.0,
    };
    engine.handle_event(event);
}

fn center(row: usize, column: usize) -> (f32, f32) {
    let x = (column as f32 + 0.5) * KEY_SIZE;
    let y = (row as f32 + 0.5) * KEY_SIZE;
    (x, y)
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
    });
}

fn hold_backspace(settings: &str, text: &str, repeats: u64) -> Vec<String> {
    let mut e = engine(MR, settings);
    add_geometry(&mut e, "main");
    context(&mut e, text);
    let (x, y) = center(2, 3);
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
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    let actions = tap(&mut e, 1, 0, 0);
    assert_eq!(commits(&actions), ["अ"]);
    assert!(actions.contains(&Action::Feedback(Feedback::KeyTap)));
}

#[test]
fn tapping_a_chakra_key_without_moving_commits_the_bare_consonant() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    assert_eq!(commits(&tap(&mut e, 0, 0, 0)), ["क"]);
}

#[test]
fn nukta_then_a_key_commits_it_and_returns_to_main() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    add_geometry(&mut e, "nukta");
    let opened = tap(&mut e, 2, 1, 0);
    assert!(commits(&opened).is_empty());
    assert_eq!(e.state().screen, "nukta");
    let actions = tap(&mut e, 0, 0, 100);
    assert_eq!(commits(&actions), ["क\u{93c}"]);
    assert_eq!(e.state().screen, "main");
}

#[test]
fn pressing_an_after_one_key_twice_returns() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    add_geometry(&mut e, "shifted");
    tap(&mut e, 2, 0, 0);
    assert_eq!(e.state().screen, "shifted");
    tap(&mut e, 1, 0, 100);
    assert_eq!(e.state().screen, "main");
}

#[test]
fn backspace_keeps_a_one_key_screen_open() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    add_geometry(&mut e, "shifted");
    context(&mut e, SCHOOL);
    tap(&mut e, 2, 0, 0);
    let deleted = tap(&mut e, 1, 3, 100);
    assert_eq!(deletions(&deleted), ["ल"]);
    assert_eq!(e.state().screen, "shifted");
    assert_eq!(commits(&tap(&mut e, 0, 0, 200)), ["ट"]);
    assert_eq!(e.state().screen, "main");
}

#[test]
fn action_keys() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    assert_eq!(commits(&tap(&mut e, 2, 2, 0)), [" "]);
    assert_eq!(commits(&tap(&mut e, 2, 4, 100)), ["\n"]);
    let mut en = engine(EN, DEFAULTS);
    add_geometry(&mut en, "main");
    assert!(tap(&mut en, 3, 0, 0).contains(&Action::NextLayout));
}

#[test]
fn pressed_key_is_in_the_state_while_touched() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    let (x, y) = center(1, 2);
    e.handle_event(down(x, y, 0));
    assert_eq!(e.state().pressed, Some(KeyRef { row: 1, column: 2 }));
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
    add_geometry(&mut swipe, "main");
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
    tap(&mut e, 1, 0, 0);
    let deleted = tap(&mut e, 2, 3, 100);
    assert_eq!(deletions(&deleted), ["अ"]);
    assert!(deletions(&tap(&mut e, 2, 3, 200)).is_empty());
}

#[test]
fn timers_before_they_are_due_do_nothing() {
    let mut e = engine(MR, DEFAULTS);
    add_geometry(&mut e, "main");
    context(&mut e, SCHOOL);
    let (x, y) = center(2, 3);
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
