use std::collections::BTreeSet;

use swarachakra_core::limits;
use swarachakra_core::message::ids;

use swarachakra_core::{Message, Translations};

const ENGLISH: &str = include_str!("../../i18n/en/core.ftl");
const MESSAGE_SOURCE: &str = include_str!("../src/message.rs");
const PSEUDO_LOCALE: &str = "en-XA";

fn catalog_ids(catalog: &str) -> BTreeSet<&str> {
    let mut found = BTreeSet::new();
    for line in catalog.lines() {
        if let Some((id, _)) = line.split_once(" = ") {
            found.insert(id.trim());
        }
    }
    found
}

fn declared_ids() -> BTreeSet<&'static str> {
    let mut found = BTreeSet::new();
    for line in MESSAGE_SOURCE.lines() {
        if let Some((_, rest)) = line.split_once(": &str = \"") {
            found.insert(rest.trim_end_matches("\";"));
        }
    }
    found
}

fn pseudo_catalog() -> String {
    let mut out = String::new();
    for line in ENGLISH.lines() {
        if let Some((id, text)) = line.split_once(" = ") {
            out.push_str(&format!("{id} = ⟦{text}⟧\n"));
        }
    }
    out
}

fn locales(list: &[&str]) -> Vec<String> {
    list.iter().map(|l| l.to_string()).collect()
}

#[test]
fn every_declared_id_is_in_all_and_in_the_english_catalog() {
    let declared = declared_ids();
    let all: BTreeSet<&str> = ids::ALL.iter().copied().collect();
    assert_eq!(declared, all);
    assert_eq!(all.len(), ids::ALL.len());
    assert_eq!(catalog_ids(ENGLISH), all);
    let t = Translations::new();
    for id in ids::ALL {
        assert!(t.has_message("en", id), "{id}");
    }
}

#[test]
fn english_renders_arguments() {
    let t = Translations::new();
    let m = Message::new(ids::OUT_OF_RANGE)
        .arg("path", "global.dead_zone")
        .arg("value", "0.95")
        .arg("min", "0")
        .arg("max", "0.9");
    let text = t.render(&m);
    for part in ["global.dead_zone", "0.95", "0.9", "allowed range"] {
        assert!(text.contains(part), "{text}");
    }
}

#[test]
fn missing_translation_falls_back_along_ui_locales_to_english() {
    let mut t = Translations::new();
    let english_duplicate = t.message(ids::LAYOUT_DUPLICATE_KEY, &[]);
    let mr = "layout-empty-screen = पडद्यावर ओळी नाहीत.\n";
    let loaded = t.load_translations("mr", mr.as_bytes());
    assert!(loaded.is_ok());
    let hi = "layout-duplicate-key = यह कुंजी पहले से है।\n";
    let loaded = t.load_translations("hi", hi.as_bytes());
    assert!(loaded.is_ok());
    t.set_ui_locales(&locales(&["mr-IN", "hi"]));
    let screen = t.message(ids::LAYOUT_EMPTY_SCREEN, &[]);
    assert!(screen.contains("पडद्यावर"), "{screen}");
    let duplicate = t.message(ids::LAYOUT_DUPLICATE_KEY, &[]);
    assert!(duplicate.contains("कुंजी"), "{duplicate}");
    t.set_ui_locales(&locales(&["mr"]));
    assert_eq!(t.message(ids::LAYOUT_DUPLICATE_KEY, &[]), english_duplicate);
    let none = t.message(ids::SETTINGS_NO_LAYOUT_ENABLED, &[]);
    assert!(none.starts_with("No layout"), "{none}");
}

#[test]
fn pseudo_locale_renders_every_id() {
    let mut t = Translations::new();
    let pseudo = pseudo_catalog();
    let loaded = t.load_translations(PSEUDO_LOCALE, pseudo.as_bytes());
    assert!(loaded.is_ok());
    t.set_ui_locales(&locales(&[PSEUDO_LOCALE]));
    for id in ids::ALL {
        assert!(t.has_message(PSEUDO_LOCALE, id), "{id}");
        let text = t.message(id, &[]);
        let wrapped = text.starts_with('⟦') && text.ends_with('⟧');
        assert!(wrapped, "{id}: {text}");
    }
}

#[test]
fn unknown_id_renders_as_itself() {
    let t = Translations::new();
    assert_eq!(t.message("no-such-message", &[]), "no-such-message");
}

#[test]
fn catalog_loading_errors_are_messages() {
    let mut t = Translations::new();
    let broken = b"ok = fine\n= no id\n";
    let errors = t.load_translations("mr", broken).unwrap_err();
    assert_eq!(errors[0].id, ids::I18N_CATALOG_SYNTAX);
    assert_eq!(errors[0].get("line"), Some("2"));
    let errors = t.load_translations("not a locale!", b"").unwrap_err();
    assert_eq!(errors[0].id, ids::I18N_INVALID_LOCALE);
    let errors = t.load_translations("mr", &[0xff, 0xfe]).unwrap_err();
    assert_eq!(errors[0].id, ids::NOT_UTF8);
    let big = vec![b' '; limits::TRANSLATION_CATALOG_MAX_BYTES + 1];
    let errors = t.load_translations("mr", &big).unwrap_err();
    assert_eq!(errors[0].id, ids::FILE_TOO_LARGE);
}
