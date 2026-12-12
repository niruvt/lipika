use swarachakra_core::engine::*;
use swarachakra_core::layout::{WordFormat, WordRole};
use swarachakra_core::message::ids;

const ONE: &[u8] = b"format_version = 1\nlayouts = [\"x.toml\"]\n";
const KEY: [u8; 32] = [7; 32];
const OTHER_KEY: [u8; 32] = [8; 32];
const KEYS: [&str; 10] = ["क", "र", "घ", "ा", "त", "म", "ी", "space", "hide", "bksp"];
const LAYOUT: &str = "format_version = 1\n[layout]\nid = \"x\"\nname = \"X\"\nscript = \"Deva\"\n\
                      [key.space]\naction = \"space\"\n[key.hide]\naction = \"hide\"\n\
                      [key.bksp]\naction = \"backspace\"\n[screen.main]\n\
                      keys = [\"क\", \"र\", \"घ\", \"ा\", \"त\", \"म\", \"ी\", \"@space\", \"@hide\", \"@bksp\"]\n";

fn settings(learning: bool, incognito: bool) -> String {
    format!(
        "format_version = 1\n[global]\nincognito = {incognito}\n[layout.x]\nlearning = {learning}\nsuggestions = true\n"
    )
}

fn engine(settings: &str) -> Engine {
    let mut e = match Engine::new(ONE, &[LAYOUT.as_bytes()], settings.as_bytes()) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    e.add_word_source(
        "x",
        WordFormat::Freq,
        WordRole::Words,
        "घर\t10\n".as_bytes(),
    )
    .expect("words");
    e.add_word_source(
        "x",
        WordFormat::Freq,
        WordRole::Suffixes,
        "ात\t5\n".as_bytes(),
    )
    .expect("suffixes");
    let keys = KEYS
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let rect = RectPx {
                x: i as f32 * 100.0,
                y: 0.0,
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
            width: 1000.0,
            height: 100.0,
        },
        optical_center: PointPx { x: 500.0, y: 50.0 },
        keys,
        chakra_radius_px: 200.0,
    });
    e.handle_event(Event::SetDay { day: 20_000 });
    e
}

fn tap(e: &mut Engine, id: &str) -> Vec<Action> {
    let i = KEYS.iter().position(|k| *k == id).expect("key");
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

fn type_text(e: &mut Engine, keys: &[&str]) -> Vec<Action> {
    keys.iter().flat_map(|k| tap(e, k)).collect()
}

fn field(e: &mut Engine, purpose: FieldPurpose, no_learning: bool) {
    e.handle_event(Event::Context {
        field: FieldInfo {
            purpose,
            no_learning,
        },
        before_cursor: String::new(),
        has_selection: false,
    });
}

fn saved(actions: &[Action]) -> Option<Vec<u8>> {
    actions.iter().find_map(|a| match a {
        Action::SaveUserData(blob) => Some(blob.clone()),
        _ => None,
    })
}

fn error_ids(result: Result<(), Vec<swarachakra_core::Message>>) -> Vec<&'static str> {
    result
        .err()
        .unwrap_or_default()
        .iter()
        .map(|m| m.id)
        .collect()
}

#[test]
fn words_are_learned_only_when_allowed() {
    let mut e = engine(&settings(true, false));
    e.load_user_data(&[], &KEY).expect("empty store");
    type_text(&mut e, &["क", "र", "space"]);
    assert_eq!(e.export_user_data(), "word\tकर\t1\t20000\n");
    for (learning, incognito, purpose, no_learning) in [
        (false, false, FieldPurpose::Normal, false),
        (true, true, FieldPurpose::Normal, false),
        (true, false, FieldPurpose::Password, false),
        (true, false, FieldPurpose::Normal, true),
    ] {
        let mut e = engine(&settings(learning, incognito));
        field(&mut e, purpose, no_learning);
        type_text(&mut e, &["क", "र", "space"]);
        assert_eq!(
            e.export_user_data(),
            "",
            "{learning} {incognito} {purpose:?} {no_learning}"
        );
    }
}

#[test]
fn the_blob_round_trips_and_rejects_wrong_keys_and_damage() {
    let mut e = engine(&settings(true, false));
    e.load_user_data(&[], &KEY).expect("empty store");
    type_text(&mut e, &["क", "र", "space", "म", "ी", "space"]);
    let blob = saved(&tap(&mut e, "hide")).expect("saved on hide");
    assert!(blob.starts_with(b"SCUD"));
    let mut fresh = engine(&settings(true, false));
    fresh.load_user_data(&blob, &KEY).expect("right key");
    assert_eq!(fresh.export_user_data(), e.export_user_data());
    let mut other = engine(&settings(true, false));
    assert_eq!(
        error_ids(other.load_user_data(&blob, &OTHER_KEY)),
        [ids::USER_DATA_DECRYPT]
    );
    assert_eq!(other.export_user_data(), "");
    let mut flipped = blob.clone();
    let last = flipped.len() - 1;
    flipped[last] ^= 1;
    assert_eq!(
        error_ids(fresh.load_user_data(&flipped, &KEY)),
        [ids::USER_DATA_DECRYPT]
    );
    assert_eq!(fresh.export_user_data(), e.export_user_data());
    assert_eq!(
        error_ids(fresh.load_user_data(b"XXXX", &KEY)),
        [ids::USER_DATA_INVALID]
    );
}

#[test]
fn saving_waits_for_enough_changes() {
    let mut e = engine(&settings(true, false));
    e.load_user_data(&[], &KEY).expect("empty store");
    let mut saves = 0;
    for _ in 0..15 {
        let actions = type_text(&mut e, &["क", "र", "space"]);
        saves += usize::from(saved(&actions).is_some());
    }
    assert_eq!(saves, 1);
    let mut keyless = engine(&settings(true, false));
    type_text(&mut keyless, &["क", "र", "space"]);
    assert!(saved(&tap(&mut keyless, "hide")).is_none());
}

#[test]
fn wipe_leaves_an_empty_store() {
    let mut e = engine(&settings(true, false));
    e.load_user_data(&[], &KEY).expect("empty store");
    type_text(&mut e, &["क", "र", "space"]);
    e.wipe_user_data();
    assert_eq!(e.export_user_data(), "");
    let blob = saved(&e.handle_event(Event::Timer { t: 100 })).expect("saved after wipe");
    let mut fresh = engine(&settings(true, false));
    fresh.load_user_data(&blob, &KEY).expect("load");
    assert_eq!(fresh.export_user_data(), "");
}

#[test]
fn suffix_usage_and_bigrams_are_recorded() {
    let mut e = engine(&settings(true, false));
    e.load_user_data(&[], &KEY).expect("empty store");
    type_text(&mut e, &["म", "ी", "space", "घ", "र", "ा", "त", "space"]);
    let exported = e.export_user_data();
    assert!(exported.contains("word\tघरात\t1\t20000\n"), "{exported}");
    assert!(
        exported.contains("suffix\tघर\tात\t1\t20000\n"),
        "{exported}"
    );
    assert!(
        exported.contains("bigram\tमी\tघरात\t1\t20000\n"),
        "{exported}"
    );
    e.handle_event(Event::Context {
        field: FieldInfo::default(),
        before_cursor: "मी ".to_string(),
        has_selection: false,
    });
    let next: Vec<String> = e.state().suggestions.into_iter().map(|s| s.text).collect();
    assert_eq!(next.first().map(String::as_str), Some("घरात"));
}
