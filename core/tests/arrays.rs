use swarachakra_core::engine::*;
use swarachakra_core::layout;
use swarachakra_core::message::ids;

const MR: &str = include_str!("fixtures/mr.toml");
const MASTER: &[u8] = b"format_version = 1\nlayouts = [\"x.toml\"]\n";
const KEY_SIZE: f32 = 100.0;
const ROW: usize = 11;
const KEYBOARD: RectPx = RectPx {
    x: 0.0,
    y: 0.0,
    width: 1400.0,
    height: 700.0,
};

fn layout_text(tables: &str, keys: &str) -> String {
    format!(
        "format_version = 1\n[layout]\nid = \"t\"\nname = \"T\"\nscript = \"Deva\"\n{tables}\n[screen.main]\nkeys = [{keys}]\n"
    )
}

fn parse(text: &str) -> Result<layout::Layout, Vec<&'static str>> {
    match layout::parse_layout(text.as_bytes()) {
        Ok(parsed) => Ok(parsed.value),
        Err(errors) => Err(errors.iter().map(|m| m.id).collect()),
    }
}

fn rejected_with(text: &str, id: &str) {
    match parse(text) {
        Ok(_) => panic!("accepted, expected {id}:\n{text}"),
        Err(found) => assert!(found.contains(&id), "expected {id}, got {found:?}"),
    }
}

fn engine(text: &str) -> Engine {
    let mut e = match Engine::new(MASTER, &[text.as_bytes()], b"format_version = 1\n") {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    let mut keys = Vec::new();
    for (i, key) in e.layout().screens["main"].keys.iter().enumerate() {
        let rect = RectPx {
            x: KEY_SIZE + (i % ROW) as f32 * KEY_SIZE,
            y: KEY_SIZE + (i / ROW) as f32 * KEY_SIZE,
            width: KEY_SIZE,
            height: KEY_SIZE,
        };
        keys.push((key.id.clone(), rect));
    }
    e.handle_event(Event::SetGeometry {
        screen: "main".to_string(),
        keyboard_rect: KEYBOARD,
        optical_center: PointPx { x: 700.0, y: 350.0 },
        keys,
        chakra_radius_px: 80.0,
    });
    e
}

fn wheel(e: &mut Engine, start_angle: f32, per_key: &[(&str, f32)]) {
    let per_key = per_key.iter().map(|(k, a)| (k.to_string(), *a)).collect();
    e.handle_event(Event::SetWheel {
        start_angle,
        per_key,
        compass: Vec::new(),
        share_empty: Vec::new(),
    });
}

fn marathi() -> Engine {
    let mut e = engine(MR);
    wheel(&mut e, -18.0, &[("dquote", 90.0)]);
    e
}

fn center(row: usize, column: usize) -> PointPx {
    PointPx {
        x: KEY_SIZE + (column as f32 + 0.5) * KEY_SIZE,
        y: KEY_SIZE + (row as f32 + 0.5) * KEY_SIZE,
    }
}

fn toward(from: PointPx, degrees: f32) -> PointPx {
    let radians = degrees.to_radians();
    PointPx {
        x: from.x + 50.0 * radians.sin(),
        y: from.y - 50.0 * radians.cos(),
    }
}

fn commits(actions: Vec<Action>) -> Vec<String> {
    let mut out = Vec::new();
    for action in actions {
        if let Action::Commit(text) = action {
            out.push(text);
        }
    }
    out
}

fn swipe(e: &mut Engine, row: usize, column: usize, degrees: Option<f32>) -> Vec<String> {
    let start = center(row, column);
    let end = degrees.map_or(start, |d| toward(start, d));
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
        t: 5,
    }));
    actions.extend(e.handle_event(Event::TouchUp {
        id: 1,
        x: end.x,
        y: end.y,
        t: 10,
    }));
    commits(actions)
}

fn highlight(e: &mut Engine, row: usize, column: usize, degrees: f32) -> Option<u8> {
    let start = center(row, column);
    let end = toward(start, degrees);
    e.handle_event(Event::TouchDown {
        id: 1,
        x: start.x,
        y: start.y,
        t: 0,
    });
    e.handle_event(Event::TouchMove {
        id: 1,
        x: end.x,
        y: end.y,
        t: 5,
    });
    let element = e.state().array.and_then(|c| c.highlighted);
    e.handle_event(Event::TouchCancel { id: 1, t: 10 });
    element
}

fn elements_of(n: usize, entry: &str) -> String {
    vec![format!("\"{entry}\""); n].join(", ")
}

#[test]
fn arrays_with_2_to_12_elements_parse_and_others_are_rejected() {
    for n in [2, 10, 12] {
        let tables = format!(
            "[array.c]\nelements = [{}]\n[defaults]\narray = \"c\"\n",
            elements_of(n, "x")
        );
        assert!(parse(&layout_text(&tables, "\"k\"")).is_ok(), "{n}");
    }
    for n in [1, 13] {
        let tables = format!("[array.c]\nelements = [{}]\n", elements_of(n, "x"));
        rejected_with(&layout_text(&tables, "\"k\""), ids::LAYOUT_ARRAY_LENGTH);
        let inline = format!(
            "[key.k]\nlabel = \"k\"\narray = [{}]\n",
            elements_of(n, "x")
        );
        rejected_with(&layout_text(&inline, "\"@k\""), ids::LAYOUT_ARRAY_LENGTH);
    }
    let blank = format!("[array.c]\nelements = [{}]\n", elements_of(4, ""));
    rejected_with(&layout_text(&blank, "\"k\""), ids::LAYOUT_ARRAY_ALL_EMPTY);
    for old in [
        "[chakra.c]\nring = [\"a\", \"b\"]\n",
        "[array.c]\nring = [\"a\", \"b\"]\n",
        "[array.c]\ndirections = 2\nelements = [\"a\", \"b\"]\n",
        "[array.c]\nstart_angle = 90\nelements = [\"a\", \"b\"]\n",
        "[key.k]\nlabel = \"k\"\nchakra = false\n",
    ] {
        rejected_with(&layout_text(old, "\"@k\""), ids::UNKNOWN_FIELD);
    }
    let list = "[key.k]\nlabel = \"k\"\narray = [\"a\", \"b\"]\n";
    let table = "[key.k]\nlabel = \"k\"\narray = { elements = [\"a\", \"b\"] }\n";
    let array_of = |text: &str| parse(&layout_text(text, "\"@k\"")).ok().map(|l| l.screens);
    let short = array_of(list).map(|s| s["main"].keys[0].array.clone());
    let long = array_of(table).map(|s| s["main"].keys[0].array.clone());
    assert_eq!(short, long);
}

#[test]
fn set_wheel_turns_the_wheel_and_defaults_to_zero() {
    let mut e = engine(MR);
    assert_eq!(highlight(&mut e, 0, 1, 0.0), Some(0));
    assert_eq!(highlight(&mut e, 0, 1, 180.0), Some(5));
    wheel(&mut e, -18.0, &[]);
    assert_eq!(highlight(&mut e, 0, 1, 90.0), Some(3));
    assert_eq!(highlight(&mut e, 0, 1, 270.0), Some(8));
    assert_eq!(swipe(&mut e, 0, 1, None), ["क"]);
}

#[test]
fn a_per_key_angle_and_pick_element() {
    let mut e = marathi();
    assert_eq!(swipe(&mut e, 1, 3, Some(90.0)), ["”"]);
    assert_eq!(swipe(&mut e, 1, 3, Some(270.0)), ["“"]);
    assert_eq!(swipe(&mut e, 1, 3, None), ["\""]);
    let mut list = engine(MR);
    let pick = |e: &mut Engine, key: &str, index| {
        let key = key.to_string();
        commits(e.handle_event(Event::PickElement { key, index, t: 0 }))
    };
    assert_eq!(pick(&mut list, "क", 2), ["कि"]);
    assert_eq!(pick(&mut list, "a", 1), ["आ"]);
    assert!(pick(&mut list, "a", 0).is_empty());
}

#[test]
fn an_empty_element_commits_nothing_and_keeps_other_directions() {
    let mut e = marathi();
    assert!(swipe(&mut e, 0, 0, Some(-18.0)).is_empty());
    let without_halant = MR.replacen("elements = [\"्\", ", "elements = [\"\", ", 1);
    let mut blank = engine(&without_halant);
    wheel(&mut blank, -18.0, &[]);
    assert!(swipe(&mut blank, 0, 1, Some(-18.0)).is_empty());
    for element in 1..10 {
        let degrees = -18.0 + 36.0 * element as f32;
        let full = swipe(&mut e, 0, 1, Some(degrees));
        assert_eq!(
            swipe(&mut blank, 0, 1, Some(degrees)),
            full,
            "element {element}"
        );
    }
}

#[test]
fn state_merges_consecutive_empty_elements() {
    let tables = "[key.k]\nlabel = \"k\"\narray = [\"\", \"a\", \"\", \"\", \"b\"]\n";
    let mut e = engine(&layout_text(tables, "\"@k\""));
    let start = center(0, 0);
    e.handle_event(Event::TouchDown {
        id: 1,
        x: start.x,
        y: start.y,
        t: 0,
    });
    let elements = e.state().array.expect("array").elements;
    let summary: Vec<(u8, u8, &str, f32, f32)> = elements
        .iter()
        .map(|s| (s.first, s.last, s.text.as_str(), s.from_deg, s.to_deg))
        .collect();
    assert_eq!(
        summary,
        [
            (0, 0, "", 324.0, 396.0),
            (1, 1, "a", 36.0, 108.0),
            (2, 3, "", 108.0, 252.0),
            (4, 4, "b", 252.0, 324.0),
        ]
    );
    let wrap = "[key.k]\nlabel = \"k\"\narray = [\"\", \"a\", \"b\", \"\"]\n";
    let mut e = engine(&layout_text(wrap, "\"@k\""));
    e.handle_event(Event::TouchDown {
        id: 1,
        x: start.x,
        y: start.y,
        t: 0,
    });
    let elements = e.state().array.expect("array").elements;
    let merged = elements.last().expect("ranges");
    assert_eq!(
        (merged.first, merged.last, merged.text.as_str()),
        (3, 0, "")
    );
    assert_eq!((merged.from_deg, merged.to_deg), (225.0, 405.0));
    assert_eq!(elements.len(), 3);
}

#[test]
fn array_mode_appends_or_replaces() {
    let mut e = marathi();
    assert_eq!(swipe(&mut e, 0, 1, Some(54.0)), ["कि"]);
    assert_eq!(swipe(&mut e, 0, 0, Some(18.0)), ["आ"]);
    let tables = "[array.m]\nmode = \"append\"\nelements = [\"1\", \"2\", \"3\", \"4\"]\n\
                  [array.r]\nelements = [\"1\", \"2\", \"3\", \"4\"]\n\
                  [key.k]\nlabel = \"k\"\narray = \"m\"\nmode = \"replace\"\n\
                  [key.j]\nlabel = \"j\"\narray = \"m\"\n\
                  [key.l]\nlabel = \"l\"\narray = \"r\"\n";
    let keys = "\"@k\", \"@j\", \"@l\"";
    let mut e = engine(&layout_text(tables, keys));
    assert_eq!(swipe(&mut e, 0, 0, Some(90.0)), ["2"]);
    assert_eq!(swipe(&mut e, 0, 1, Some(90.0)), ["j2"]);
    assert_eq!(swipe(&mut e, 0, 2, Some(90.0)), ["2"]);
}

#[test]
fn inline_arrays_and_templates_behave_identically() {
    let template = "[array.c]\nmode = \"append\"\nelements = [\"1\", \"\", \"3\", \"4\"]\n\
                    [key.k]\nlabel = \"k\"\narray = \"c\"\n";
    let inline = "[key.k]\nlabel = \"k\"\narray = { mode = \"append\", elements = [\"1\", \"\", \"3\", \"4\"] }\n";
    let mut a = engine(&layout_text(template, "\"@k\""));
    let mut b = engine(&layout_text(inline, "\"@k\""));
    let array_a = a.layout().screens["main"].keys[0].array.clone();
    let array_b = b.layout().screens["main"].keys[0].array.clone();
    assert_eq!(array_a, array_b);
    for degrees in [0.0, 90.0, 180.0, 270.0] {
        let expected = swipe(&mut a, 0, 0, Some(degrees));
        assert_eq!(swipe(&mut b, 0, 0, Some(degrees)), expected);
    }
}
