use swarachakra_core::engine::*;
use swarachakra_core::layout::{WordFormat, WordRole};

const ONE: &[u8] = b"format_version = 1\nlayouts = [\"x.toml\"]\n";
const ROWS: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];
const WORDS: &str = "the\t100\ntie\t50\ntoe\t20\ncat\t30\ncar\t40\n";

fn layout() -> String {
    let keys: Vec<String> = ROWS
        .iter()
        .flat_map(|r| r.chars())
        .map(|c| format!("\"{c}\""))
        .collect();
    format!(
        "format_version = 1\n[layout]\nid = \"x\"\nname = \"X\"\nscript = \"Latn\"\nswipe_allowed = true\n\
         [screen.main]\nkeys = [{}]\n",
        keys.join(", ")
    )
}

fn settings(swipe: bool, auto_space: bool) -> String {
    format!("format_version = 1\n[layout.x]\nswipe = {swipe}\nauto_space = {auto_space}\n")
}

fn centre(c: char) -> (f32, f32) {
    for (row, keys) in ROWS.iter().enumerate() {
        if let Some(col) = keys.chars().position(|k| k == c) {
            return (col as f32 * 100.0 + 50.0, row as f32 * 100.0 + 50.0);
        }
    }
    panic!("no key {c}");
}

fn engine(settings: &str, words: bool) -> Engine {
    let layout = layout();
    let mut e = match Engine::new(ONE, &[layout.as_bytes()], settings.as_bytes()) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    if words {
        e.add_word_source("x", WordFormat::Freq, WordRole::Words, WORDS.as_bytes())
            .expect("words");
    }
    let mut keys = Vec::new();
    for (row, chars) in ROWS.iter().enumerate() {
        for (col, c) in chars.chars().enumerate() {
            let rect = RectPx {
                x: col as f32 * 100.0,
                y: row as f32 * 100.0,
                width: 100.0,
                height: 100.0,
            };
            keys.push((c.to_string(), rect));
        }
    }
    e.handle_event(Event::SetGeometry {
        screen: "main".to_string(),
        keyboard_rect: RectPx {
            x: 0.0,
            y: 0.0,
            width: 1000.0,
            height: 300.0,
        },
        optical_center: PointPx { x: 500.0, y: 150.0 },
        keys,
        chakra_radius_px: 150.0,
    });
    e
}

fn trace(e: &mut Engine, word: &str) -> Vec<Action> {
    let points: Vec<(f32, f32)> = word.chars().map(centre).collect();
    let (x0, y0) = points[0];
    let mut out = e.handle_event(Event::TouchDown {
        id: 1,
        x: x0,
        y: y0,
        t: 0,
    });
    let mut t = 0;
    for pair in points.windows(2) {
        let ((ax, ay), (bx, by)) = (pair[0], pair[1]);
        for step in 1..=10 {
            let f = step as f32 / 10.0;
            t += 5;
            out.extend(e.handle_event(Event::TouchMove {
                id: 1,
                x: ax + (bx - ax) * f,
                y: ay + (by - ay) * f,
                t,
            }));
        }
    }
    let (xn, yn) = points[points.len() - 1];
    out.extend(e.handle_event(Event::TouchUp {
        id: 1,
        x: xn,
        y: yn,
        t: t + 5,
    }));
    out
}

fn commits(actions: &[Action]) -> Vec<String> {
    actions
        .iter()
        .filter_map(|a| match a {
            Action::Commit(t) => Some(t.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn an_empty_lexicon_fails_without_committing() {
    let mut e = engine(&settings(true, false), false);
    let actions = trace(&mut e, "the");
    assert!(commits(&actions).is_empty(), "{actions:?}");
    assert!(actions.contains(&Action::Feedback(Feedback::SwipeFailed)));
}

#[test]
fn traced_paths_give_their_words() {
    let mut e = engine(&settings(true, false), true);
    for word in ["the", "car", "toe", "cat"] {
        let actions = trace(&mut e, word);
        assert_eq!(commits(&actions), [word], "{actions:?}");
    }
    let tapped = trace(&mut e, "q");
    assert_eq!(commits(&tapped), ["q"]);
}

#[test]
fn auto_space_decides_the_space_and_alternatives_follow() {
    let mut plain = engine(&settings(true, false), true);
    assert_eq!(commits(&trace(&mut plain, "the")), ["the"]);
    let mut spaced = engine(&settings(true, true), true);
    assert_eq!(commits(&trace(&mut spaced, "the")), ["the "]);
    let alternatives: Vec<String> = spaced
        .state()
        .suggestions
        .into_iter()
        .map(|s| s.text)
        .collect();
    assert!(
        !alternatives.is_empty() && !alternatives.contains(&"the".to_string()),
        "{alternatives:?}"
    );
    let picked = spaced.handle_event(Event::PickSuggestion { index: 0, t: 99 });
    assert_eq!(picked[0], Action::DeleteBefore("the ".to_string()));
    assert_eq!(picked[1], Action::Commit(format!("{} ", alternatives[0])));
}

#[test]
fn swipe_off_keeps_taps_and_chakras() {
    let mut e = engine(&settings(false, false), true);
    let actions = trace(&mut e, "the");
    assert!(
        !commits(&actions).contains(&"the".to_string()),
        "{actions:?}"
    );
}
