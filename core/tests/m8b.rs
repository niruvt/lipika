use swarachakra_core::engine::*;
use swarachakra_core::message::ids;
use swarachakra_core::state::SuggestionKind;

const ONE: &[u8] = b"format_version = 1\nlayouts = [\"x.toml\"]\n";
const SETTINGS: &[u8] = b"format_version = 1\n";
const TABLE: &str = "ni\t你\t100\nni\t尼\t50\nnihao\t你好\t80\nhao\t好\t90\n# comment\n";
const ROW: usize = 11;

fn layout(engine: &str) -> String {
    format!(
        "format_version = 1\n[layout]\nid = \"x\"\nname = \"X\"\nscript = \"Hani\"\n\
         conversion = {{ engine = \"{engine}\", sources = [{{ file = \"pinyin.tsv\", format = \"table\" }}] }}\n\
         [key.bksp]\naction = \"backspace\"\n[key.space]\naction = \"space\"\n\
         [key.enter]\naction = \"enter\"\n\
         [screen.main]\nkeys = [\"n\", \"i\", \"h\", \"a\", \"o\", \"@bksp\", \"@space\", \"@enter\"]\n"
    )
}

fn engine() -> Engine {
    let layout = layout("table");
    let mut e = match Engine::new(ONE, &[layout.as_bytes()], SETTINGS) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    if let Err(errors) = e.add_conversion_source("x", TABLE.as_bytes()) {
        panic!("table rejected: {errors:?}");
    }
    let keys: Vec<(String, RectPx)> = ["n", "i", "h", "a", "o", "bksp", "space", "enter"]
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let rect = RectPx {
                x: (i % ROW) as f32 * 100.0,
                y: (i / ROW) as f32 * 100.0,
                width: 100.0,
                height: 100.0,
            };
            (id.to_string(), rect)
        })
        .collect();
    e.handle_event(Event::SetGeometry {
        screen: "main".to_string(),
        keyboard_rect: RectPx {
            x: 0.0,
            y: 0.0,
            width: 1100.0,
            height: 100.0,
        },
        optical_center: PointPx { x: 550.0, y: 50.0 },
        keys,
        chakra_radius_px: 200.0,
    });
    e
}

fn tap(e: &mut Engine, id: &str) -> Vec<Action> {
    let order = ["n", "i", "h", "a", "o", "bksp", "space", "enter"];
    let i = order.iter().position(|k| *k == id).expect("key");
    let x = i as f32 * 100.0 + 50.0;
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

fn shown(e: &Engine) -> Vec<(String, SuggestionKind)> {
    e.state()
        .suggestions
        .into_iter()
        .map(|s| (s.text, s.kind))
        .collect()
}

fn composing(actions: &[Action]) -> Option<&str> {
    actions.iter().rev().find_map(|a| match a {
        Action::SetComposing(t) => Some(t.as_str()),
        _ => None,
    })
}

#[test]
fn keys_build_a_reading_and_candidates_commit() {
    let mut e = engine();
    assert_eq!(composing(&tap(&mut e, "n")), Some("n"));
    let typed = tap(&mut e, "i");
    assert_eq!(composing(&typed), Some("ni"));
    assert!(!typed.iter().any(|a| matches!(a, Action::Commit(_))));
    assert_eq!(
        shown(&e),
        [
            ("你".to_string(), SuggestionKind::Conversion),
            ("尼".to_string(), SuggestionKind::Conversion),
            ("你好".to_string(), SuggestionKind::Conversion),
        ]
    );
    let picked = e.handle_event(Event::PickSuggestion { index: 1, t: 20 });
    assert_eq!(
        picked,
        [Action::Commit("尼".to_string()), Action::StateChanged]
    );
    assert!(shown(&e).is_empty());
}

#[test]
fn backspace_space_and_enter_follow_the_reading() {
    let mut e = engine();
    tap(&mut e, "n");
    tap(&mut e, "i");
    tap(&mut e, "h");
    assert_eq!(composing(&tap(&mut e, "bksp")), Some("ni"));
    let spaced = tap(&mut e, "space");
    assert!(
        spaced.contains(&Action::Commit("你".to_string())),
        "{spaced:?}"
    );
    assert!(!spaced.contains(&Action::Commit(" ".to_string())));
    tap(&mut e, "h");
    tap(&mut e, "a");
    let entered = tap(&mut e, "enter");
    assert!(
        entered.contains(&Action::Commit("ha".to_string())),
        "{entered:?}"
    );
    assert!(tap(&mut e, "space").contains(&Action::Commit(" ".to_string())));
    tap(&mut e, "o");
    assert_eq!(composing(&tap(&mut e, "bksp")), Some(""));
    assert!(tap(&mut e, "bksp")
        .iter()
        .any(|a| matches!(a, Action::DeleteBefore(_))));
}

#[test]
fn the_reading_survives_its_own_context_and_ends_when_the_cursor_moves() {
    let mut e = engine();
    tap(&mut e, "n");
    tap(&mut e, "i");
    let field = FieldInfo::default();
    let echoed = e.handle_event(Event::Context {
        field,
        before_cursor: "ni".to_string(),
        has_selection: false,
    });
    assert!(!echoed.contains(&Action::FinishComposing));
    assert_eq!(shown(&e).len(), 3);
    let moved = e.handle_event(Event::Context {
        field,
        before_cursor: "elsewhere".to_string(),
        has_selection: false,
    });
    assert!(moved.contains(&Action::FinishComposing));
    assert!(shown(&e).is_empty());
}

#[test]
fn unknown_engines_and_bad_tables_are_rejected() {
    let rime = layout("rime");
    let found = match Engine::new(ONE, &[rime.as_bytes()], SETTINGS) {
        Ok(_) => Vec::new(),
        Err(errors) => errors.iter().map(|m| m.id).collect(),
    };
    assert!(
        found.contains(&ids::LAYOUT_UNKNOWN_CONVERSION_ENGINE),
        "{found:?}"
    );
    let mut e = engine();
    let bad = e.add_conversion_source("x", "ni\t你\n".as_bytes());
    let found: Vec<&str> = bad.err().unwrap_or_default().iter().map(|m| m.id).collect();
    assert_eq!(found, [ids::CONVERSION_SOURCE_SYNTAX]);
}
