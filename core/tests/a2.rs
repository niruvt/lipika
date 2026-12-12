use swarachakra_core::engine::*;
use swarachakra_core::state::SuggestionKind;

const MASTER: &[u8] = b"format_version = 1\nlayouts = [\"devanagari.toml\"]\n";
const DEVANAGARI: &[u8] = include_bytes!("../../layouts/devanagari.toml");
const DEFAULTS: &str = "format_version = 1\n";
const QUICK: u64 = 300;

fn engine(settings: &str) -> Engine {
    match Engine::new(MASTER, &[DEVANAGARI], settings.as_bytes()) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    }
}

fn context(e: &mut Engine, before: &str, has_selection: bool) -> Vec<Action> {
    e.handle_event(Event::Context {
        field: FieldInfo::default(),
        before_cursor: before.to_string(),
        has_selection,
    })
}

fn key(e: &mut Engine, repeat: bool, t: u64) -> Vec<Action> {
    e.handle_event(Event::KeyDown {
        key: PhysKey::Backspace,
        mods: Mods::default(),
        repeat,
        t,
    })
}

fn lift(e: &mut Engine, t: u64) -> Vec<Action> {
    e.handle_event(Event::KeyUp {
        key: PhysKey::Backspace,
        mods: Mods::default(),
        t,
    })
}

fn tap(e: &mut Engine, t: u64) -> Vec<Action> {
    let mut actions = key(e, false, t);
    actions.extend(lift(e, t + 1));
    actions
}

fn deleted(actions: &[Action]) -> Vec<String> {
    actions
        .iter()
        .filter_map(|a| match a {
            Action::DeleteBefore(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn choices(e: &Engine) -> Vec<String> {
    e.state()
        .suggestions
        .into_iter()
        .filter(|s| s.kind == SuggestionKind::DeleteChoice)
        .map(|s| s.text)
        .collect()
}

fn index_of(e: &Engine, text: &str) -> u8 {
    let list = choices(e);
    let at = list.iter().position(|c| c == text);
    u8::try_from(at.unwrap_or_else(|| panic!("{text} not in {list:?}"))).expect("index")
}

#[test]
fn a_conjunct_cluster_waits_then_offers_partial_deletions() {
    let mut e = engine(DEFAULTS);
    context(&mut e, "उष्ट्या", false);
    assert!(deleted(&tap(&mut e, 0)).is_empty());
    assert!(choices(&e).is_empty());
    e.handle_event(Event::Timer { t: QUICK });
    assert_eq!(choices(&e), ["उ", "उष", "उष्", "उष्ट", "उष्ट्", "उष्ट्य"]);
    let picked = e.handle_event(Event::PickSuggestion {
        index: index_of(&e, "उष्"),
        t: 400,
    });
    assert_eq!(deleted(&picked), ["्ट्या"]);
    assert!(e.state().preview.is_some());
    assert!(choices(&e).is_empty());

    for leave in 0..3 {
        let mut e = engine(DEFAULTS);
        context(&mut e, "उष्ट्या", false);
        tap(&mut e, 0);
        e.handle_event(Event::Timer { t: QUICK });
        assert!(!choices(&e).is_empty());
        let actions = match leave {
            0 => e.handle_event(Event::Dismiss { t: 500 }),
            1 => context(&mut e, "उष्ट्या ", false),
            _ => tap(&mut e, 1000),
        };
        assert!(choices(&e).is_empty());
        if leave == 2 {
            assert_eq!(deleted(&actions), ["ष्ट्या"]);
        } else {
            assert!(deleted(&actions).is_empty());
        }
    }
}

#[test]
fn standard_conjuncts_are_one_unit() {
    let mut e = engine(DEFAULTS);
    for (text, t) in [("क्ष", 10_000), ("क्षा", 20_000)] {
        context(&mut e, text, false);
        assert_eq!(deleted(&tap(&mut e, t)), [text]);
        e.handle_event(Event::Timer { t: t + QUICK });
        assert!(choices(&e).is_empty());
    }
    context(&mut e, "क्ष्म", false);
    assert!(deleted(&tap(&mut e, 30_000)).is_empty());
    e.handle_event(Event::Timer { t: 30_000 + QUICK });
    assert_eq!(choices(&e), ["क्ष", "क्ष्"]);
    context(&mut e, "क्रि", false);
    assert!(deleted(&tap(&mut e, 40_000)).is_empty());
}

#[test]
fn a_quick_series_deletes_code_points() {
    let mut e = engine(DEFAULTS);
    context(&mut e, "उष्ट्यामधून", false);
    let mut gone = Vec::new();
    for i in 0..8u64 {
        gone.extend(deleted(&tap(&mut e, i * 100)));
    }
    assert_eq!(gone, ["न", "ू", "ध", "म", "ा", "य", "्", "ट"]);

    let mut z = engine(DEFAULTS);
    context(&mut z, "उर्\u{200D}य", false);
    assert!(deleted(&tap(&mut z, 0)).is_empty());
    let mut gone = deleted(&tap(&mut z, 100));
    gone.extend(deleted(&tap(&mut z, 200)));
    assert_eq!(gone, ["्\u{200D}य", "र"]);
}

#[test]
fn holding_deletes_whole_clusters_without_a_list() {
    let mut e = engine(DEFAULTS);
    context(&mut e, "उष्ट्यामधून", false);
    let mut gone = deleted(&key(&mut e, false, 0));
    for i in 1..=4u64 {
        gone.extend(deleted(&key(&mut e, true, 400 + i * 50)));
        e.handle_event(Event::Timer { t: 400 + i * 50 });
    }
    lift(&mut e, 700);
    e.handle_event(Event::Timer { t: 2000 });
    assert_eq!(gone, ["न", "धू", "म", "ष्ट्या", "उ"]);
    assert!(choices(&e).is_empty());

    let mut held = engine(DEFAULTS);
    context(&mut held, "उष्ट्या", false);
    key(&mut held, false, 0);
    held.handle_event(Event::Timer { t: QUICK });
    assert!(choices(&held).is_empty());
    assert_eq!(deleted(&key(&mut held, true, 400)), ["ष्ट्या"]);
    lift(&mut held, 500);
    held.handle_event(Event::Timer { t: 2000 });
    assert!(choices(&held).is_empty());
}

#[test]
fn a_selection_or_another_mode_never_opens_a_list() {
    let mut e = engine(DEFAULTS);
    context(&mut e, "उष्ट्या", true);
    assert_eq!(tap(&mut e, 0), [Action::DeleteSelection]);
    e.handle_event(Event::Timer { t: 1000 });
    assert!(choices(&e).is_empty());
    for mode in ["peel", "code_point", "akshara", "word"] {
        let settings = format!("format_version = 1\n[layout.devanagari]\nbackspace = \"{mode}\"\n");
        let mut e = engine(&settings);
        context(&mut e, "उष्ट्या", false);
        assert!(!deleted(&tap(&mut e, 0)).is_empty(), "{mode}");
        e.handle_event(Event::Timer { t: 1000 });
        assert!(choices(&e).is_empty(), "{mode}");
    }
}

#[test]
fn the_quick_window_is_a_bounded_setting() {
    let ok = "format_version = 1\n[global]\nbackspace_quick_ms = 1000\n";
    assert!(Engine::new(MASTER, &[DEVANAGARI], ok.as_bytes()).is_ok());
    for bad in ["99", "1001"] {
        let settings = format!("format_version = 1\n[global]\nbackspace_quick_ms = {bad}\n");
        let refused = Engine::new(MASTER, &[DEVANAGARI], settings.as_bytes());
        let warned = refused.as_ref().map_or(true, |e| !e.warnings().is_empty());
        assert!(warned, "{bad}");
    }
}
