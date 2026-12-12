use swarachakra_core::engine::*;
use swarachakra_core::message::ids;

const ONE: &str = "format_version = 1\nlayouts = [\"x.toml\"]\n";
const OFF_MASTER: &str = "format_version = 1\nlayouts = [\"x.toml\"]\nemoji = false\n";
const PLAIN: &str = "format_version = 1\n[global]\nui_locales = [\"mr\"]\n";
const LEARNING: &str =
    "format_version = 1\n[global]\nui_locales = [\"mr\"]\n[layout.x]\nlearning = true\n";
const OFF_SETTING: &str = "format_version = 1\n[global]\nemoji = false\n";
const ON_SETTING: &str = "format_version = 1\n[global]\nemoji = true\n";
const KEYS: [&str; 7] = ["g", "r", "ह", "स", "emoji", "bksp", "enter"];
const LAYOUT: &str = "format_version = 1\n[layout]\nid = \"x\"\nname = \"X\"\nscript = \"Deva\"\n\
                      [key.emoji]\naction = \"emoji\"\n[key.bksp]\naction = \"backspace\"\n\
                      [key.enter]\naction = \"enter\"\n\
                      [screen.main]\nkeys = [\"g\", \"r\", \"ह\", \"स\", \"@emoji\", \"@bksp\", \"@enter\"]\n";
const LIST: &str = "# group: Smileys & Emotion\n# subgroup: face-smiling\n\
                    1F600 ; fully-qualified # 😀 E1.0 grinning face\n\
                    263A FE0F ; fully-qualified # ☺️ E0.6 smiling face\n\
                    263A ; unqualified # ☺ E0.6 smiling face\n\
                    # group: People & Body\n\
                    1F44B ; fully-qualified # 👋 E0.6 waving hand\n\
                    1F44B 1F3FB ; fully-qualified # 👋🏻 E1.0 waving hand: light skin tone\n\
                    # group: Component\n\
                    1F3FB ; fully-qualified # 🏻 E1.0 light skin tone\n";
const NAMES_MR: &str = "# names\n😀\tहसरा चेहरा\tहसणे | चेहरा\n☺\tस्मित चेहरा\tस्मित\n";

fn engine(master: &str, settings: &str) -> Engine {
    let mut e = match Engine::new(master.as_bytes(), &[LAYOUT.as_bytes()], settings.as_bytes()) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    e.add_emoji_list(LIST.as_bytes()).expect("list");
    e.add_emoji_names("mr", NAMES_MR.as_bytes()).expect("names");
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
            width: 700.0,
            height: 100.0,
        },
        optical_center: PointPx { x: 350.0, y: 50.0 },
        keys,
        chakra_radius_px: 200.0,
    });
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

fn texts(e: &Engine) -> Vec<String> {
    let state = e.state().emoji.expect("emoji screen");
    state.emojis.into_iter().map(|i| i.text).collect()
}

fn commits(actions: &[Action]) -> Vec<&str> {
    actions
        .iter()
        .filter_map(|a| match a {
            Action::Commit(t) => Some(t.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_emoji_key_opens_categories_from_the_data() {
    let mut e = engine(ONE, PLAIN);
    assert!(e.state().emoji_enabled);
    assert!(e.state().emoji.is_none());
    assert!(tap(&mut e, "emoji").contains(&Action::StateChanged));
    let state = e.state().emoji.expect("open");
    assert_eq!(state.categories, ["Smileys & Emotion", "People & Body"]);
    assert_eq!(texts(&e), ["😀", "☺\u{FE0F}"]);
    assert_eq!(state.emojis[0].name, "हसरा चेहरा");
    e.handle_event(Event::EmojiCategory { index: 1 });
    let people = e.state().emoji.expect("open").emojis;
    assert_eq!(people[0].text, "👋");
    assert_eq!(people[0].variants, ["👋🏻"]);
    assert!(e.handle_event(Event::EmojiCategory { index: 9 }).is_empty());
    let picked = e.handle_event(Event::PickEmoji {
        text: "👋🏻".to_string(),
        t: 20,
    });
    assert_eq!(commits(&picked), ["👋🏻"]);
    e.handle_event(Event::CloseEmoji);
    assert!(e.state().emoji.is_none());
}

#[test]
fn search_takes_the_keys_instead_of_the_app() {
    let mut e = engine(ONE, PLAIN);
    tap(&mut e, "emoji");
    e.handle_event(Event::EmojiSearch { active: true });
    let typed: Vec<Action> = ["g", "r"].iter().flat_map(|k| tap(&mut e, k)).collect();
    assert!(commits(&typed).is_empty(), "{typed:?}");
    assert_eq!(e.state().emoji.expect("open").query.as_deref(), Some("gr"));
    assert_eq!(texts(&e), ["😀"]);
    tap(&mut e, "bksp");
    tap(&mut e, "bksp");
    assert_eq!(e.state().emoji.expect("open").query.as_deref(), Some(""));
    assert!(texts(&e).is_empty());
    tap(&mut e, "ह");
    tap(&mut e, "स");
    assert_eq!(texts(&e), ["😀"]);
    tap(&mut e, "enter");
    assert_eq!(e.state().emoji.expect("open").query, None);
    assert_eq!(commits(&tap(&mut e, "g")), ["g"]);
}

#[test]
fn recents_need_learning() {
    let mut plain = engine(ONE, PLAIN);
    tap(&mut plain, "emoji");
    plain.handle_event(Event::PickEmoji {
        text: "😀".to_string(),
        t: 0,
    });
    assert!(plain.state().emoji.expect("open").recents.is_empty());
    let mut learning = engine(ONE, LEARNING);
    tap(&mut learning, "emoji");
    for emoji in ["😀", "👋", "😀"] {
        learning.handle_event(Event::PickEmoji {
            text: emoji.to_string(),
            t: 0,
        });
    }
    assert_eq!(learning.state().emoji.expect("open").recents, ["😀", "👋"]);
}

#[test]
fn the_switch_comes_from_master_and_settings() {
    for (master, settings, on) in [
        (ONE, OFF_SETTING, false),
        (OFF_MASTER, PLAIN, false),
        (OFF_MASTER, ON_SETTING, true),
    ] {
        let mut e = engine(master, settings);
        assert_eq!(e.state().emoji_enabled, on);
        tap(&mut e, "emoji");
        assert_eq!(e.state().emoji.is_some(), on);
    }
}

#[test]
fn bad_emoji_data_is_rejected() {
    let mut e = engine(ONE, PLAIN);
    let bad = e.add_emoji_list("# group: X\n1F600 fully-qualified\n".as_bytes());
    let found: Vec<&str> = bad.err().unwrap_or_default().iter().map(|m| m.id).collect();
    assert_eq!(found, [ids::EMOJI_DATA_SYNTAX]);
    let bad = e.add_emoji_names("mr", "😀\n".as_bytes());
    let found: Vec<&str> = bad.err().unwrap_or_default().iter().map(|m| m.id).collect();
    assert_eq!(found, [ids::EMOJI_NAMES_SYNTAX]);
}
