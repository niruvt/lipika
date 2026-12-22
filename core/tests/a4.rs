use swarachakra_core::engine::*;

const MASTER: &[u8] = b"format_version = 1\nlayouts = [\"devanagari.toml\", \"latin.toml\"]\n";
const DEVANAGARI: &[u8] = include_bytes!("../../layouts/devanagari.toml");
const LATIN: &[u8] = include_bytes!("../../layouts/latin.toml");

fn engine(settings: &str) -> Engine {
    match Engine::new(MASTER, &[DEVANAGARI, LATIN], settings.as_bytes()) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    }
}

fn select(e: &mut Engine, id: &str) -> Vec<Action> {
    e.handle_event(Event::SelectLayout { id: id.to_string() })
}

#[test]
fn select_layout_switches_straight_to_an_enabled_layout() {
    let mut e = engine("format_version = 1\n");
    assert_eq!(e.state().layout, "devanagari");
    assert_eq!(select(&mut e, "latin"), [Action::StateChanged]);
    assert_eq!(e.state().layout, "latin");
    assert_eq!(e.state().screen, "main");
    assert!(select(&mut e, "latin").is_empty());
    assert!(select(&mut e, "klingon").is_empty());
    assert_eq!(e.state().layout, "latin");
    assert_eq!(select(&mut e, "devanagari"), [Action::StateChanged]);
    assert_eq!(e.state().layout, "devanagari");
}

#[test]
fn select_layout_ignores_a_disabled_layout() {
    let mut e = engine("format_version = 1\n[global]\nenabled = [\"devanagari\"]\n");
    assert!(select(&mut e, "latin").is_empty());
    assert_eq!(e.state().layout, "devanagari");
}
