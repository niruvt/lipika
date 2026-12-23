use lipika_core::engine::*;

const MASTER: &[u8] = b"format_version = 1\nlayouts = [\"marathi.toml\", \"english.toml\"]\n";
const DEVANAGARI: &[u8] = include_bytes!("../../packs/marathi/layout.toml");
const LATIN: &[u8] = include_bytes!("../../packs/english/layout.toml");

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
    assert_eq!(e.state().layout, "marathi");
    assert_eq!(select(&mut e, "english"), [Action::StateChanged]);
    assert_eq!(e.state().layout, "english");
    assert_eq!(e.state().screen, "main");
    assert!(select(&mut e, "english").is_empty());
    assert!(select(&mut e, "klingon").is_empty());
    assert_eq!(e.state().layout, "english");
    assert_eq!(select(&mut e, "marathi"), [Action::StateChanged]);
    assert_eq!(e.state().layout, "marathi");
}

#[test]
fn select_layout_ignores_a_disabled_layout() {
    let mut e = engine("format_version = 1\n[global]\nenabled = [\"marathi\"]\n");
    assert!(select(&mut e, "english").is_empty());
    assert_eq!(e.state().layout, "marathi");
}
