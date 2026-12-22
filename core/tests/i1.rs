use swarachakra_core::conversion::{converter, Converter};
use swarachakra_core::engine::*;
use swarachakra_core::layout::{
    ConversionEngine, Inflection, InflectionClass, WordFormat, WordRole,
};
use swarachakra_core::state::SuggestionKind;

const ONE: &[u8] = b"format_version = 1\nlayouts = [\"x.toml\"]\n";
const KEY: [u8; 32] = [7; 32];
const KEYS: [&str; 22] = [
    "घ", "र", "ा", "ल", "त", "च", "न", "े", "म", "ु", "ग", "्", "य", "ी", "ख", "क", "ड", "प", "व",
    ".", "space", "bksp",
];
const CLASSES: &str = "[inflection]\n\
    [[inflection.class]]\nname = \"obl\"\nadd = \"ा\"\nendings = [\"ला\", \"त\", \"चा\", \"ने\"]\n\
    [[inflection.class]]\nname = \"oblique-aa\"\nstrip = \"ा\"\nadd = \"्या\"\ncondition = [\"ा\"]\n\
    endings = [\"ला\", \"ने\", \"चा\"]\n\
    [[inflection.class]]\nname = \"k\"\nstarts = [\"क\"]\n";
const WORDS: &str = "घर\t40\tobl\nमुलगा\t30\toblique-aa\nमुलगी\t20\nमुलाखत\t50\nचल\t10\tk\n";
const AFFIXES: &str = "SET UTF-8\nSFX A Y 3\nSFX A ा ्याला ा\nSFX A ा ्याने ा\nSFX A ा ्याचा ा\n";

fn layout(classes: &str) -> String {
    let keys: Vec<String> = KEYS
        .iter()
        .map(|k| match *k {
            "space" | "bksp" => format!("\"@{k}\""),
            _ => format!("\"{k}\""),
        })
        .collect();
    format!(
        "format_version = 1\n[layout]\nid = \"x\"\nname = \"X\"\nscript = \"Deva\"\n\
         [key.space]\naction = \"space\"\n[key.bksp]\naction = \"backspace\"\n\
         [screen.main]\nkeys = [{}]\n{classes}",
        keys.join(", ")
    )
}

fn engine(classes: &str, settings: &str) -> Engine {
    let layout = layout(classes);
    let mut e = match Engine::new(ONE, &[layout.as_bytes()], settings.as_bytes()) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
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
            width: 2200.0,
            height: 100.0,
        },
        optical_center: PointPx { x: 1100.0, y: 50.0 },
        keys,
        chakra_radius_px: 200.0,
    });
    e.handle_event(Event::SetDay { day: 20_000 });
    e
}

fn on() -> String {
    "format_version = 1\n[layout.x]\nsuggestions = true\nlearning = true\n".to_string()
}

fn with_words(classes: &str) -> Engine {
    let mut e = engine(classes, &on());
    e.add_word_source("x", WordFormat::Freq, WordRole::Words, WORDS.as_bytes())
        .expect("words");
    e
}

fn context(e: &mut Engine, before: &str) {
    e.handle_event(Event::Context {
        field: FieldInfo::default(),
        before_cursor: before.to_string(),
        has_selection: false,
    });
}

fn texts(e: &Engine) -> Vec<String> {
    e.state().suggestions.into_iter().map(|s| s.text).collect()
}

fn pick(e: &mut Engine, text: &str) -> Vec<Action> {
    let list = texts(e);
    let at = list
        .iter()
        .position(|t| t == text)
        .unwrap_or_else(|| panic!("{text} not in {list:?}"));
    e.handle_event(Event::PickSuggestion {
        index: u8::try_from(at).expect("index"),
        t: 0,
    })
}

fn tap(e: &mut Engine, id: &str) -> Vec<Action> {
    let i = KEYS.iter().position(|k| *k == id).expect("key");
    let x = i as f32 * 100.0 + 50.0;
    let mut out = e.handle_event(Event::TouchDown {
        id: 1,
        x,
        y: 50.0,
        t: 10_000,
    });
    out.extend(e.handle_event(Event::TouchUp {
        id: 1,
        x,
        y: 50.0,
        t: 10_010,
    }));
    out
}

fn edits(actions: &[Action]) -> Vec<Action> {
    actions
        .iter()
        .filter(|a| matches!(a, Action::Commit(_) | Action::DeleteBefore(_)))
        .cloned()
        .collect()
}

#[test]
fn endings_of_a_known_word_attach_with_their_stem_changes() {
    let mut e = with_words(CLASSES);
    context(&mut e, "मी घर");
    assert_eq!(texts(&e), ["+ला", "+त", "+चा", "+ने"]);
    assert!(e
        .state()
        .suggestions
        .iter()
        .all(|s| s.kind == SuggestionKind::Suffix));
    assert_eq!(
        edits(&pick(&mut e, "+ला")),
        [Action::Commit("ाला ".to_string())]
    );

    let mut boy = with_words(CLASSES);
    context(&mut boy, "मुलगा");
    assert_eq!(
        edits(&pick(&mut boy, "+ला")),
        [
            Action::DeleteBefore("ा".to_string()),
            Action::Commit("्याला ".to_string())
        ]
    );
}

#[test]
fn inflected_forms_are_recognised_completed_and_learned_by_stem() {
    let e = with_words(CLASSES);
    let lexicon = e.lexicon("x").expect("lexicon");
    let found = lexicon.analyse("मुलग्याला");
    assert!(
        found
            .iter()
            .any(|a| a.stem == "मुलगा" && a.class == "oblique-aa" && a.ending == "ला"),
        "{found:?}"
    );
    assert!(lexicon.is_known("मुलग्याला"));
    assert!(!lexicon.is_known("मुलगील"));

    let mut e = with_words(CLASSES);
    e.load_user_data(&[], &KEY).expect("store");
    context(&mut e, "मुल");
    let before = texts(&e);
    assert!(before.contains(&"मुलग्याला".to_string()), "{before:?}");
    assert_eq!(before[0], "मुलाखत");
    pick(&mut e, "मुलग्याला");
    let exported = e.export_user_data();
    assert!(exported.contains("word\tमुलगा\t1\t20000\n"), "{exported}");
    context(&mut e, "आज मुल");
    let after = texts(&e);
    let boy = after
        .iter()
        .position(|t| t.starts_with("मुलग"))
        .expect("a मुलगा form");
    let interview = after.iter().position(|t| t == "मुलाखत").expect("मुलाखत");
    assert!(boy < interview, "{after:?}");
}

#[test]
fn hunspell_rules_match_hand_written_classes_and_starts_are_open() {
    let mut aff = engine("", &on());
    aff.add_word_source(
        "x",
        WordFormat::Hunspell,
        WordRole::Affixes,
        AFFIXES.as_bytes(),
    )
    .expect("affixes");
    aff.add_word_source(
        "x",
        WordFormat::Hunspell,
        WordRole::Words,
        "1\nमुलगा/A\n".as_bytes(),
    )
    .expect("dic");
    let hand = with_words(CLASSES);
    let forms = |e: &Engine| -> Vec<String> {
        let mut f: Vec<String> = e
            .lexicon("x")
            .expect("lexicon")
            .forms("मुलगा")
            .into_iter()
            .map(|f| f.form)
            .collect();
        f.sort();
        f
    };
    assert_eq!(forms(&aff), forms(&hand));
    assert_eq!(forms(&aff).len(), 3);
    assert!(aff.lexicon("x").expect("lexicon").is_known("मुलग्याने"));

    let lexicon = hand.lexicon("x").expect("lexicon");
    assert!(lexicon
        .analyse("चलकर")
        .iter()
        .any(|a| a.stem == "चल" && a.ending == "कर"));
    assert!(lexicon.analyse("चलमर").is_empty());
}

#[test]
fn skk_okurigana_splits_the_reading_by_class() {
    let class = |name: &str, starts: &[&str]| InflectionClass {
        name: name.to_string(),
        strip: String::new(),
        add: String::new(),
        condition: Vec::new(),
        endings: Vec::new(),
        starts: starts.iter().map(|s| s.to_string()).collect(),
        attached: true,
        applies_to_all: false,
    };
    let inflection = Inflection {
        affixes: None,
        classes: vec![class("r", &["ら", "り", "る", "れ", "ろ", "っ"])],
    };
    let mut table = converter(ConversionEngine::Table, &inflection);
    let skk = ";; okuri-ari entries.\nおくr /送/贈/\n;; okuri-nasi entries.\nおく /奥/\n";
    table.add_source(skk.as_bytes()).expect("skk");
    assert_eq!(table.candidates("おくらなかった", 8)[0], "送らなかった");
    assert_eq!(table.candidates("おくる", 8), ["送る", "贈る"]);
    assert!(table.candidates("おくさ", 8).is_empty());
    assert_eq!(table.candidates("おく", 8)[0], "奥");
}

#[test]
fn a_provisional_space_follows_picks_and_yields_to_attaching_text() {
    let fresh = || {
        let mut e = with_words(CLASSES);
        context(&mut e, "मी घ");
        e
    };
    let mut e = fresh();
    pick(&mut e, "घर");
    assert_eq!(texts(&e)[0], "+ला");
    assert_eq!(
        edits(&pick(&mut e, "+ला")),
        [
            Action::DeleteBefore(" ".to_string()),
            Action::Commit("ाला ".to_string())
        ]
    );

    let mut mark = fresh();
    pick(&mut mark, "घर");
    assert_eq!(
        edits(&tap(&mut mark, "ा")),
        [
            Action::DeleteBefore(" ".to_string()),
            Action::Commit("ा".to_string())
        ]
    );

    let mut stop = fresh();
    pick(&mut stop, "घर");
    assert_eq!(
        edits(&tap(&mut stop, ".")),
        [
            Action::DeleteBefore(" ".to_string()),
            Action::Commit(".".to_string())
        ]
    );

    let mut letter = fresh();
    pick(&mut letter, "घर");
    assert_eq!(
        edits(&tap(&mut letter, "क")),
        [Action::Commit("क".to_string())]
    );

    let mut back = fresh();
    pick(&mut back, "घर");
    assert_eq!(
        edits(&tap(&mut back, "bksp")),
        [Action::DeleteBefore(" ".to_string())]
    );
}
