use swarachakra_core::engine::*;
use swarachakra_core::layout;
use swarachakra_core::message::ids;

const MR: &str = include_str!("../../layouts/mr.toml");
const KEY_SIZE: f32 = 100.0;
const KEYBOARD: RectPx = RectPx {
    x: 0.0,
    y: 0.0,
    width: 1400.0,
    height: 700.0,
};

fn layout_text(header: &str, tables: &str, keys: &str) -> String {
    format!(
        "format_version = 1\n[layout]\nid = \"t\"\nname = \"T\"\nscript = \"Deva\"\n{header}\n{tables}\n[[screen.main.row]]\nkeys = [{keys}]\n"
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

const MASTER: &[u8] = b"format_version = 1\nlayouts = [\"x.toml\"]\n";

fn engine(text: &str) -> Engine {
    let mut e = match Engine::new(MASTER, &[text.as_bytes()], b"format_version = 1\n") {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    let mut keys = Vec::new();
    for (row, keys_in_row) in e.layout().screens["main"].rows.iter().enumerate() {
        for column in 0..keys_in_row.keys.len() {
            let rect = RectPx {
                x: KEY_SIZE + column as f32 * KEY_SIZE,
                y: KEY_SIZE + row as f32 * KEY_SIZE,
                width: KEY_SIZE,
                height: KEY_SIZE,
            };
            keys.push((KeyRef { row, column }, rect));
        }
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
    let mut out = Vec::new();
    for action in actions {
        if let Action::Commit(text) = action {
            out.push(text);
        }
    }
    out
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
    let slot = e.state().chakra.and_then(|c| c.highlighted);
    e.handle_event(Event::TouchCancel { id: 1, t: 10 });
    slot
}

fn ring_of(n: usize, entry: &str) -> String {
    vec![format!("\"{entry}\""); n].join(", ")
}

#[test]
fn rings_with_2_to_12_slots_parse_and_others_are_rejected() {
    for n in [2, 10, 12] {
        let tables = format!(
            "[chakra.c]\nring = [{}]\n[defaults]\nchakra = \"c\"\n",
            ring_of(n, "x")
        );
        let header = format!("directions = {n}");
        assert!(
            parse(&layout_text(&header, &tables, "\"k\"")).is_ok(),
            "{n}"
        );
    }
    for n in [1, 13] {
        let tables = format!("[chakra.c]\nring = [{}]\n", ring_of(n, "x"));
        let header = format!("directions = {n}");
        rejected_with(&layout_text(&header, &tables, "\"k\""), ids::OUT_OF_RANGE);
        let own = format!(
            "[chakra.c]\ndirections = {n}\nring = [{}]\n",
            ring_of(n, "x")
        );
        rejected_with(&layout_text("", &own, "\"k\""), ids::OUT_OF_RANGE);
    }
    let short = format!("[chakra.c]\nring = [{}]\n", ring_of(3, "x"));
    rejected_with(
        &layout_text("directions = 4", &short, "\"k\""),
        ids::LAYOUT_RING_LENGTH,
    );
    let blank = format!("[chakra.c]\nring = [{}]\n", ring_of(4, ""));
    rejected_with(
        &layout_text("directions = 4", &blank, "\"k\""),
        ids::LAYOUT_RING_ALL_EMPTY,
    );
}

#[test]
fn rings_use_the_layout_slot_count_and_start_angle() {
    let mut e = engine(MR);
    let ring = e.layout().screens["main"].rows[0].keys[1].chakra.clone();
    let ring = ring.expect("क has a ring");
    assert_eq!((ring.directions, ring.start_angle), (10, -18.0));
    assert_eq!(highlight(&mut e, 0, 1, 90.0), Some(3));
    assert_eq!(highlight(&mut e, 0, 1, 270.0), Some(8));
    assert_eq!(swipe(&mut e, 0, 1, None), ["क"]);
}

#[test]
fn a_ring_can_override_slot_count_and_start_angle() {
    let mut e = engine(MR);
    assert_eq!(swipe(&mut e, 1, 3, Some(90.0)), ["”"]);
    assert_eq!(swipe(&mut e, 1, 3, Some(270.0)), ["“"]);
    assert_eq!(swipe(&mut e, 1, 3, None), ["\""]);
}

#[test]
fn an_empty_slot_commits_nothing_and_keeps_other_directions() {
    let mut e = engine(MR);
    assert!(swipe(&mut e, 0, 0, Some(-18.0)).is_empty());
    let without_halant = MR.replacen("ring = [\"्\", ", "ring = [\"\", ", 1);
    let mut blank = engine(&without_halant);
    assert!(swipe(&mut blank, 0, 1, Some(-18.0)).is_empty());
    for slot in 1..10 {
        let degrees = -18.0 + 36.0 * slot as f32;
        let full = swipe(&mut e, 0, 1, Some(degrees));
        assert_eq!(swipe(&mut blank, 0, 1, Some(degrees)), full, "slot {slot}");
    }
}

#[test]
fn state_merges_consecutive_empty_slots() {
    let tables = "[key.k]\nlabel = \"k\"\nchakra = { ring = [\"\", \"a\", \"\", \"\", \"b\"] }\n";
    let mut e = engine(&layout_text("directions = 5", tables, "\"@k\""));
    let start = center(0, 0);
    e.handle_event(Event::TouchDown {
        id: 1,
        x: start.x,
        y: start.y,
        t: 0,
    });
    let slots = e.state().chakra.expect("chakra").slots;
    let summary: Vec<(u8, u8, &str, f32, f32)> = slots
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
    let wrap = "[key.k]\nlabel = \"k\"\nchakra = { ring = [\"\", \"a\", \"b\", \"\"] }\n";
    let mut e = engine(&layout_text("directions = 4", wrap, "\"@k\""));
    e.handle_event(Event::TouchDown {
        id: 1,
        x: start.x,
        y: start.y,
        t: 0,
    });
    let slots = e.state().chakra.expect("chakra").slots;
    let merged = slots.last().expect("ranges");
    assert_eq!(
        (merged.first, merged.last, merged.text.as_str()),
        (3, 0, "")
    );
    assert_eq!((merged.from_deg, merged.to_deg), (225.0, 405.0));
    assert_eq!(slots.len(), 3);
}

#[test]
fn ring_mode_appends_or_replaces() {
    let mut e = engine(MR);
    assert_eq!(swipe(&mut e, 0, 1, Some(54.0)), ["कि"]);
    assert_eq!(swipe(&mut e, 0, 0, Some(18.0)), ["आ"]);
    let tables = "[chakra.m]\nmode = \"append\"\nring = [\"1\", \"2\", \"3\", \"4\"]\n\
                  [chakra.r]\nring = [\"1\", \"2\", \"3\", \"4\"]\n\
                  [key.k]\nlabel = \"k\"\nchakra = \"m\"\nmode = \"replace\"\n\
                  [key.j]\nlabel = \"j\"\nchakra = \"m\"\n\
                  [key.l]\nlabel = \"l\"\nchakra = \"r\"\n";
    let keys = "\"@k\", \"@j\", \"@l\"";
    let mut e = engine(&layout_text("directions = 4", tables, keys));
    assert_eq!(swipe(&mut e, 0, 0, Some(90.0)), ["2"]);
    assert_eq!(swipe(&mut e, 0, 1, Some(90.0)), ["j2"]);
    assert_eq!(swipe(&mut e, 0, 2, Some(90.0)), ["2"]);
}

#[test]
fn inline_rings_and_templates_behave_identically() {
    let template = "[chakra.c]\nmode = \"append\"\nring = [\"1\", \"\", \"3\", \"4\"]\n\
                    [key.k]\nlabel = \"k\"\nchakra = \"c\"\n";
    let inline = "[key.k]\nlabel = \"k\"\nchakra = { mode = \"append\", ring = [\"1\", \"\", \"3\", \"4\"] }\n";
    let mut a = engine(&layout_text("directions = 4", template, "\"@k\""));
    let mut b = engine(&layout_text("directions = 4", inline, "\"@k\""));
    let ring_a = a.layout().screens["main"].rows[0].keys[0].chakra.clone();
    let ring_b = b.layout().screens["main"].rows[0].keys[0].chakra.clone();
    assert_eq!(ring_a, ring_b);
    for degrees in [0.0, 90.0, 180.0, 270.0] {
        let expected = swipe(&mut a, 0, 0, Some(degrees));
        assert_eq!(swipe(&mut b, 0, 0, Some(degrees)), expected);
    }
}
