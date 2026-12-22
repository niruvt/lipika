use swarachakra_core::engine::*;
use swarachakra_core::layout::{WordFormat, WordRole};
use swarachakra_core::state::SuggestionKind;

const ONE: &[u8] = b"format_version = 1\nlayouts = [\"x.toml\"]\n";
const ON: &str = "format_version = 1\n[layout.x]\nsuggestions = true\n";
const OFF: &str = "format_version = 1\n";

const WORDS: &str = "करतो\t80\nकरणे\t50\nकरा\t20\nकरून\t10\nघर\t40\nपाणी\t5\n";
const SUFFIXES: &str = "ात\t90\nाचा\t60\nाला\t30\nाने\t10\n";
const NGRAMS: &str = "मी घरी\t50\nमी जातो\t30\nआज मी येतो\t9\nमी पाणी\t1\n";

fn layout() -> String {
    let mut chars: Vec<String> = [WORDS, SUFFIXES, NGRAMS]
        .iter()
        .flat_map(|t| t.chars())
        .filter(|c| !c.is_ascii() && !c.is_whitespace())
        .map(String::from)
        .collect();
    chars.sort();
    chars.dedup();
    let keys: Vec<String> = chars.iter().map(|c| format!("\"{c}\"")).collect();
    format!(
        "format_version = 1\n[layout]\nid = \"x\"\nname = \"X\"\nscript = \"Deva\"\n\
         [key.bksp]\naction = \"backspace\"\n[screen.main]\nkeys = [{}, \"@bksp\"]\n",
        keys.join(", ")
    )
}

fn engine(settings: &str) -> Engine {
    let layout = layout();
    let mut e = match Engine::new(ONE, &[layout.as_bytes()], settings.as_bytes()) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    let sources = [
        (WordRole::Words, WORDS),
        (WordRole::Suffixes, SUFFIXES),
        (WordRole::Ngrams, NGRAMS),
    ];
    for (role, text) in sources {
        let format = if role == WordRole::Ngrams {
            WordFormat::Ngram
        } else {
            WordFormat::Freq
        };
        if let Err(errors) = e.add_word_source("x", format, role, text.as_bytes()) {
            panic!("{role:?} rejected: {errors:?}");
        }
    }
    e
}

fn context(e: &mut Engine, before: &str, purpose: FieldPurpose) -> Vec<Action> {
    e.handle_event(Event::Context {
        field: FieldInfo {
            purpose,
            no_learning: false,
        },
        before_cursor: before.to_string(),
        has_selection: false,
    })
}

fn shown(e: &Engine) -> Vec<(String, SuggestionKind)> {
    e.state()
        .suggestions
        .into_iter()
        .map(|s| (s.text, s.kind))
        .collect()
}

fn texts(e: &Engine) -> Vec<String> {
    shown(e).into_iter().map(|(t, _)| t).collect()
}

#[test]
fn completions_rank_by_frequency_when_suggestions_are_on() {
    let mut e = engine(ON);
    let actions = context(&mut e, "मी कर", FieldPurpose::Normal);
    assert!(actions.contains(&Action::StateChanged));
    assert_eq!(texts(&e), ["करतो", "करणे", "करा", "करून"]);
    assert!(shown(&e)
        .iter()
        .all(|(_, k)| *k == SuggestionKind::Completion));
    let picked = e.handle_event(Event::PickSuggestion { index: 1, t: 0 });
    assert_eq!(
        picked,
        [
            Action::DeleteBefore("कर".to_string()),
            Action::Commit("करणे ".to_string()),
            Action::StateChanged,
        ]
    );
    assert!(e
        .handle_event(Event::PickSuggestion { index: 7, t: 0 })
        .is_empty());

    let mut off = engine(OFF);
    context(&mut off, "मी कर", FieldPurpose::Normal);
    assert!(texts(&off).is_empty());
    let mut secret = engine(ON);
    context(&mut secret, "कर", FieldPurpose::Password);
    assert!(texts(&secret).is_empty());
    context(&mut secret, "कर.", FieldPurpose::Normal);
    assert!(texts(&secret).is_empty());
}

#[test]
fn suffixes_attach_to_a_known_word() {
    let mut e = engine(ON);
    context(&mut e, "घर", FieldPurpose::Normal);
    assert_eq!(
        shown(&e),
        [
            ("+ात".to_string(), SuggestionKind::Suffix),
            ("+ाचा".to_string(), SuggestionKind::Suffix),
            ("+ाला".to_string(), SuggestionKind::Suffix),
            ("+ाने".to_string(), SuggestionKind::Suffix),
        ]
    );
    let picked = e.handle_event(Event::PickSuggestion { index: 1, t: 0 });
    assert_eq!(
        picked,
        [Action::Commit("ाचा ".to_string()), Action::StateChanged]
    );
    let mut mixed = engine(ON);
    mixed
        .add_word_source(
            "x",
            WordFormat::Freq,
            WordRole::Words,
            "घरात\t3\nघराचा\t2\n".as_bytes(),
        )
        .expect("words");
    context(&mut mixed, "घर", FieldPurpose::Normal);
    assert_eq!(
        shown(&mixed),
        [
            ("घरात".to_string(), SuggestionKind::Completion),
            ("+ात".to_string(), SuggestionKind::Suffix),
            ("घराचा".to_string(), SuggestionKind::Completion),
            ("+ाचा".to_string(), SuggestionKind::Suffix),
            ("+ाला".to_string(), SuggestionKind::Suffix),
            ("+ाने".to_string(), SuggestionKind::Suffix),
        ]
    );
}

#[test]
fn next_words_follow_a_space() {
    let mut e = engine(ON);
    assert_eq!(swarachakra_core::text::words("आज मी "), ["आज", "मी"]);
    context(&mut e, "मी ", FieldPurpose::Normal);
    assert_eq!(texts(&e), ["घरी", "जातो", "पाणी"]);
    assert!(shown(&e)
        .iter()
        .all(|(_, k)| *k == SuggestionKind::NextWord));
    context(&mut e, "आज मी ", FieldPurpose::Normal);
    assert_eq!(texts(&e), ["येतो", "घरी", "जातो", "पाणी"]);
    let picked = e.handle_event(Event::PickSuggestion { index: 0, t: 0 });
    assert_eq!(
        picked,
        [Action::Commit("येतो ".to_string()), Action::StateChanged]
    );
    let endings = texts(&e);
    assert!(
        !endings.is_empty() && endings.iter().all(|t| t.starts_with('+')),
        "{endings:?}"
    );
}
