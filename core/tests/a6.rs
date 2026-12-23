use lipika_core::engine::*;
use lipika_core::layout::KeyAction;

const MARATHI: &[u8] = include_bytes!("../../packs/marathi/layout.toml");
const HINDI: &[u8] = include_bytes!("../../packs/hindi/layout.toml");
const LATIN: &[u8] = include_bytes!("../../packs/english/layout.toml");
const THREE: &[u8] =
    b"format_version = 1\nlayouts = [\"marathi.toml\", \"hindi.toml\", \"english.toml\"]\n";
const ROW: usize = 11;
const KEY_SIZE: f32 = 100.0;

fn engine(settings: &str) -> Engine {
    let mut e = match Engine::new(THREE, &[MARATHI, HINDI, LATIN], settings.as_bytes()) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    for _ in 0..e.state().layout_count {
        geometry(&mut e);
        press(&mut e, KeyAction::NextLayout);
    }
    e
}

fn geometry(e: &mut Engine) {
    let keys = e.layout().screens["main"]
        .keys
        .iter()
        .enumerate()
        .map(|(i, key)| {
            let rect = RectPx {
                x: (i % ROW) as f32 * KEY_SIZE,
                y: (i / ROW) as f32 * KEY_SIZE,
                width: KEY_SIZE,
                height: KEY_SIZE,
            };
            (key.id.clone(), rect)
        })
        .collect();
    e.handle_event(Event::SetGeometry {
        screen: "main".to_string(),
        keyboard_rect: RectPx {
            x: 0.0,
            y: 0.0,
            width: 1100.0,
            height: 1100.0,
        },
        optical_center: PointPx { x: 550.0, y: 550.0 },
        keys,
        chakra_radius_px: 80.0,
    });
}

fn press(e: &mut Engine, action: KeyAction) {
    let keys = &e.layout().screens["main"].keys;
    let Some(i) = keys.iter().position(|k| k.action == Some(action)) else {
        panic!("no {action:?} key on {}", e.state().layout);
    };
    let x = ((i % ROW) as f32 + 0.5) * KEY_SIZE;
    let y = ((i / ROW) as f32 + 0.5) * KEY_SIZE;
    e.handle_event(Event::TouchDown { id: 1, x, y, t: 0 });
    e.handle_event(Event::TouchUp { id: 1, x, y, t: 10 });
}

#[test]
fn test_77_layout_arrows() {
    let mut e = engine("format_version = 1\n");
    assert_eq!(e.state().layout, "marathi");
    assert_eq!(e.state().layout_count, 3);
    press(&mut e, KeyAction::PreviousLayout);
    assert_eq!(e.state().layout, "english");
    press(&mut e, KeyAction::PreviousLayout);
    assert_eq!(e.state().layout, "hindi");
    press(&mut e, KeyAction::NextLayout);
    assert_eq!(e.state().layout, "english");
    press(&mut e, KeyAction::NextLayout);
    assert_eq!(e.state().layout, "marathi");
    let two = "format_version = 1\n[global]\nenabled = [\"english\", \"marathi\"]\nlayout_order = [\"english\", \"marathi\"]\n";
    let mut e = engine(two);
    assert_eq!(e.state().layout_count, 2);
    let first = e.state().layout;
    press(&mut e, KeyAction::PreviousLayout);
    assert_ne!(e.state().layout, first);
    press(&mut e, KeyAction::PreviousLayout);
    assert_eq!(e.state().layout, first);
    let one = "format_version = 1\n[global]\nenabled = [\"hindi\"]\n";
    let e = engine(one);
    assert_eq!(e.state().layout, "hindi");
    assert_eq!(e.state().layout_count, 1);
}

#[test]
fn every_layout_has_both_arrows_beside_space() {
    for (name, bytes) in [("marathi", MARATHI), ("hindi", HINDI), ("english", LATIN)] {
        let parsed = lipika_core::layout::parse_layout(bytes)
            .expect("layout")
            .value;
        let main = &parsed.screens["main"];
        for action in [KeyAction::PreviousLayout, KeyAction::NextLayout] {
            assert!(
                main.keys.iter().any(|k| k.action == Some(action)),
                "{name}: {action:?}"
            );
        }
    }
}
