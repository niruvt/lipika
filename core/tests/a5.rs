use lipika_core::engine::*;
use lipika_core::layout;
use lipika_core::message::ids;

const ONE: &[u8] = b"format_version = 1\nlayouts = [\"x.toml\"]\n";
const TWO: &[u8] = b"format_version = 1\nlayouts = [\"marathi.toml\", \"english.toml\"]\n";
const DEFAULTS: &[u8] = b"format_version = 1\n";
const MARATHI: &[u8] = include_bytes!("../../packs/marathi/layout.toml");
const LATIN: &[u8] = include_bytes!("../../packs/english/layout.toml");
const JAPANESE: &[u8] = include_bytes!("../../packs/japanese/layout.toml");
const EMOJI_LAYOUT: &str = "format_version = 1\n[layout]\nid = \"x\"\nname = \"X\"\nscript = \"Deva\"\n\
                            [key.emoji]\naction = \"emoji\"\n[screen.main]\nkeys = [\"क\", \"@emoji\"]\n";
const LIST: &str = "# group: Smileys & Emotion\n# subgroup: face-smiling\n\
                    1F600 ; fully-qualified # 😀 E1.0 grinning face\n";

fn header(name: &str, short: Option<&str>) -> String {
    let short = short.map_or(String::new(), |s| format!("short_name = \"{s}\"\n"));
    format!(
        "format_version = 1\n[layout]\nid = \"x\"\nname = \"{name}\"\n{short}script = \"Deva\"\n\
         [screen.main]\nkeys = [\"क\"]\n"
    )
}

fn short_name(name: &str, short: Option<&str>) -> String {
    match layout::parse_layout(header(name, short).as_bytes()) {
        Ok(parsed) => parsed.value.short_name,
        Err(errors) => panic!("{name}: {errors:?}"),
    }
}

#[test]
fn test_75_short_name_and_layout_info() {
    assert_eq!(short_name("हिन्दी", None), "हि");
    assert_eq!(short_name("मराठी", None), "म");
    assert_eq!(short_name("മലയാളം", None), "മ");
    assert_eq!(short_name("English", Some("En")), "En");
    match layout::parse_layout(header("X", Some("Engl")).as_bytes()) {
        Ok(_) => panic!("a four-cluster short name was accepted"),
        Err(errors) => assert!(errors.iter().any(|m| m.id == ids::INVALID_VALUE)),
    }
    let latin = layout::parse_layout(LATIN).expect("english").value;
    assert_eq!(latin.short_name, "En");
    let e = match Engine::new(TWO, &[MARATHI, LATIN], DEFAULTS) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    let info = e.layout_info();
    let ids: Vec<&str> = info.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(ids, ["marathi", "english"]);
    assert_eq!(info[0].short_name, "म");
    assert!(info[0]
        .word_sources
        .iter()
        .any(|w| w.file == "mr-hunspell.dic.gz"));
    assert_eq!(info[0].affixes.as_deref(), Some("mr-hunspell.aff"));
    assert!(info[1]
        .word_sources
        .iter()
        .any(|w| w.file == "en-freq.txt.gz"));
    let master = b"format_version = 1\nlayouts = [\"japanese.toml\"]\n";
    let e = match Engine::new(master, &[JAPANESE], DEFAULTS) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    let info = e.layout_info();
    assert!(info[0]
        .conversion_sources
        .iter()
        .any(|s| s.file == "ja-skk-jisyo-l.txt.gz"));
}

#[test]
fn test_76_emoji_data_added_after_the_screen_opened() {
    let mut e = match Engine::new(ONE, &[EMOJI_LAYOUT.as_bytes()], DEFAULTS) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    let keys = ["क", "emoji"]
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
            width: 200.0,
            height: 100.0,
        },
        optical_center: PointPx { x: 100.0, y: 50.0 },
        keys,
        chakra_radius_px: 200.0,
    });
    e.handle_event(Event::TouchDown {
        id: 1,
        x: 150.0,
        y: 50.0,
        t: 0,
    });
    e.handle_event(Event::TouchUp {
        id: 1,
        x: 150.0,
        y: 50.0,
        t: 10,
    });
    let before = e.state().emoji.expect("emoji screen");
    assert!(!before.loaded);
    assert!(before.categories.is_empty());
    e.add_emoji_list(LIST.as_bytes()).expect("list");
    let after = e.state().emoji.expect("emoji screen still open");
    assert!(after.loaded);
    assert_eq!(after.categories.len(), 1);
    assert!(after.emojis.iter().any(|i| i.text == "😀"));
}

fn one(master: &[u8], layout: &[u8]) -> Engine {
    match Engine::new(master, &[layout], DEFAULTS) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    }
}

#[test]
fn lexicon_caches_of_single_layouts_add_up() {
    let mut marathi = one(
        b"format_version = 1\nlayouts = [\"marathi.toml\"]\n",
        MARATHI,
    );
    let words = "घर\t9\nघराला\t3\n".as_bytes();
    let format = layout::WordFormat::Freq;
    let role = layout::WordRole::Words;
    marathi
        .add_word_source("marathi", format, role, words)
        .expect("marathi words");
    let mut latin = one(b"format_version = 1\nlayouts = [\"english.toml\"]\n", LATIN);
    latin
        .add_word_source("english", format, role, b"hello\t9\n")
        .expect("latin words");
    let mut both = match Engine::new(TWO, &[MARATHI, LATIN], DEFAULTS) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    both.load_compiled_lexicon(&marathi.compile_lexicon())
        .expect("marathi cache");
    both.load_compiled_lexicon(&latin.compile_lexicon())
        .expect("latin cache");
    assert!(both.lexicon("marathi").is_some_and(|l| l.is_known("घर")));
    assert!(both.lexicon("english").is_some_and(|l| l.is_known("hello")));
}
