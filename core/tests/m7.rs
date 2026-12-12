use std::io::Write;

use flate2::write::GzEncoder;
use flate2::Compression;
use swarachakra_core::engine::*;
use swarachakra_core::layout::{WordFormat, WordRole};
use swarachakra_core::lexicon::read_source;
use swarachakra_core::message::ids;
use swarachakra_core::settings::BackspaceMode;
use swarachakra_core::text;

const ONE: &[u8] = b"format_version = 1\nlayouts = [\"x.toml\"]\n";
const DEFAULTS: &[u8] = b"format_version = 1\n";

const PLAIN: &[u8] = include_bytes!("fixtures/words/plain.txt");
const FREQ_TSV: &[u8] = include_bytes!("fixtures/words/freq.tsv");
const FREQ_CSV: &[u8] = include_bytes!("fixtures/words/freq.csv");
const FREQ_SPACE: &[u8] = include_bytes!("fixtures/words/freq.txt");
const HUNSPELL: &[u8] = include_bytes!("fixtures/words/hunspell.dic");
const AOSP: &[u8] = include_bytes!("fixtures/words/aosp.combined");
const WORDNET_INDEX: &[u8] = include_bytes!("fixtures/words/index.noun");
const WORDNET_DATA: &[u8] = include_bytes!("fixtures/words/data.noun");
const CORPUS: &[u8] = include_bytes!("fixtures/words/corpus.txt");
const NGRAM: &[u8] = include_bytes!("fixtures/words/ngram.tsv");

const THAI: &str = "ภาษาไทยง่ายนิดเดียว";
const LAO: &str = "ພາສາລາວງ່າຍດາຍ";
const KHMER: &str = "ភាសាខ្មែរងាយស្រួល";
const BURMESE: &str = "မြန်မာဘာသာစကား";

type Case = (WordFormat, &'static [u8], Vec<(String, u64)>);

fn layout(script: &str, keys: &[String]) -> String {
    let list: Vec<String> = keys.iter().map(|k| format!("\"{k}\"")).collect();
    format!(
        "format_version = 1\n[layout]\nid = \"x\"\nname = \"X\"\nscript = \"{script}\"\n\
         [key.bksp]\naction = \"backspace\"\n\
         [screen.main]\nkeys = [{}, \"@bksp\"]\n",
        list.join(", ")
    )
}

fn latin() -> String {
    let mut keys: Vec<String> = ('a'..='z').map(String::from).collect();
    keys.push("'".to_string());
    layout("Latn", &keys)
}

fn engine(layout: &str) -> Engine {
    match Engine::new(ONE, &[layout.as_bytes()], DEFAULTS) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    }
}

fn pairs(format: WordFormat, bytes: &[u8]) -> Vec<(String, u64)> {
    match read_source(format, bytes) {
        Ok(pairs) => pairs,
        Err(errors) => panic!("{format:?} rejected: {errors:?}"),
    }
}

fn expected(list: &[(&str, u64)]) -> Vec<(String, u64)> {
    list.iter().map(|(w, f)| (w.to_string(), *f)).collect()
}

fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(bytes).expect("compress");
    encoder.finish().expect("compress")
}

fn add(e: &mut Engine, format: WordFormat, role: WordRole, bytes: &[u8]) {
    if let Err(errors) = e.add_word_source("x", format, role, bytes) {
        panic!("word source rejected: {errors:?}");
    }
}

fn error_ids(result: Result<(), Vec<swarachakra_core::Message>>) -> Vec<&'static str> {
    match result {
        Ok(()) => Vec::new(),
        Err(found) => found.iter().map(|m| m.id).collect(),
    }
}

fn unique_chars(texts: &[&str]) -> Vec<String> {
    let mut chars: Vec<String> = texts
        .iter()
        .flat_map(|t| t.chars())
        .map(String::from)
        .collect();
    chars.sort();
    chars.dedup();
    chars
}

#[test]
fn every_v1_reader_yields_its_pairs() {
    let cases: Vec<Case> = vec![
        (
            WordFormat::Plain,
            PLAIN,
            expected(&[("the", 4), ("of", 3), ("naïve", 2), ("and", 1)]),
        ),
        (
            WordFormat::Freq,
            FREQ_TSV,
            expected(&[("the", 500), ("of", 300), ("ice cream", 7)]),
        ),
        (
            WordFormat::Freq,
            FREQ_CSV,
            expected(&[("the", 500), ("of", 300)]),
        ),
        (
            WordFormat::Freq,
            FREQ_SPACE,
            expected(&[("the", 500), ("of", 300)]),
        ),
        (
            WordFormat::Hunspell,
            HUNSPELL,
            expected(&[("hello", 1), ("world", 1), ("up/down", 1)]),
        ),
        (
            WordFormat::Aosp,
            AOSP,
            expected(&[("the", 222), ("of", 200)]),
        ),
        (
            WordFormat::Wordnet,
            WORDNET_INDEX,
            expected(&[("ice", 1), ("cream", 1), ("dog", 1)]),
        ),
        (
            WordFormat::Wordnet,
            WORDNET_DATA,
            expected(&[("dog", 1), ("domestic", 1), ("dog", 1)]),
        ),
        (
            WordFormat::Corpus,
            CORPUS,
            expected(&[("and", 1), ("cat", 1), ("hat", 1), ("the", 2)]),
        ),
        (
            WordFormat::Ngram,
            NGRAM,
            expected(&[("of the", 40), ("in the", 30)]),
        ),
    ];
    for (format, bytes, want) in cases {
        assert_eq!(pairs(format, bytes), want, "{format:?}");
        assert_eq!(pairs(format, &gzip(bytes)), want, "gzip {format:?}");
    }
}

#[test]
fn bad_sources_are_rejected() {
    let mixed = read_source(WordFormat::Freq, "1,000 19\nthe,5\n".as_bytes());
    assert_eq!(mixed.ok(), Some(expected(&[("1,000", 19), ("the", 5)])));
    let bad = read_source(WordFormat::Freq, b"the\t500\nof\tmany\n");
    let found: Vec<&str> = bad.err().unwrap_or_default().iter().map(|m| m.id).collect();
    assert_eq!(found, [ids::WORD_SOURCE_SYNTAX]);
    let broken = read_source(WordFormat::Plain, &[0x1f, 0x8b, 0, 0]);
    let found: Vec<&str> = broken
        .err()
        .unwrap_or_default()
        .iter()
        .map(|m| m.id)
        .collect();
    assert_eq!(found, [ids::WORD_SOURCE_GZIP]);
    let mut e = engine(&latin());
    let result = e.add_word_source("nope", WordFormat::Plain, WordRole::Words, PLAIN);
    assert_eq!(error_ids(result), [ids::WORD_SOURCE_UNKNOWN_LAYOUT]);
}

#[test]
fn untypable_entries_are_dropped_and_sources_merge() {
    let mut e = engine(&latin());
    add(&mut e, WordFormat::Plain, WordRole::Words, PLAIN);
    add(&mut e, WordFormat::Freq, WordRole::Words, FREQ_TSV);
    add(
        &mut e,
        WordFormat::Hunspell,
        WordRole::Words,
        &gzip(HUNSPELL),
    );
    add(&mut e, WordFormat::Freq, WordRole::Suffixes, b"ing\t9\n");
    add(&mut e, WordFormat::Ngram, WordRole::Ngrams, NGRAM);
    let lexicon = e.lexicon("x").expect("lexicon");
    assert_eq!(lexicon.frequency("the"), Some(504));
    assert_eq!(lexicon.frequency("of"), Some(303));
    assert_eq!(lexicon.frequency("naïve"), None);
    assert_eq!(lexicon.frequency("ice cream"), None);
    assert_eq!(lexicon.frequency("up/down"), None);
    assert_eq!(lexicon.frequency("hello"), Some(1));
    assert_eq!(lexicon.suffix_frequency("ing"), Some(9));
    assert_eq!(lexicon.ngram_frequency(&["of", "the"]), Some(40));
    assert_eq!(lexicon.complete("th", 3), [("the", 504)]);
    let all: Vec<&str> = lexicon.complete("", 10).iter().map(|(w, _)| *w).collect();
    assert_eq!(all, ["the", "of", "and", "hello", "world"]);
}

#[test]
fn compiled_lexicon_round_trips() {
    let mut e = engine(&latin());
    add(&mut e, WordFormat::Plain, WordRole::Words, PLAIN);
    add(&mut e, WordFormat::Corpus, WordRole::Words, CORPUS);
    add(&mut e, WordFormat::Freq, WordRole::Suffixes, b"ing\t9\n");
    add(&mut e, WordFormat::Ngram, WordRole::Ngrams, NGRAM);
    let bytes = e.compile_lexicon();
    let mut fresh = engine(&latin());
    assert!(fresh.load_compiled_lexicon(&bytes).is_ok());
    let (old, new) = (
        e.lexicon("x").expect("old"),
        fresh.lexicon("x").expect("new"),
    );
    assert_eq!(old, new);
    for prefix in ["", "t", "th", "a", "z"] {
        assert_eq!(old.complete(prefix, 5), new.complete(prefix, 5), "{prefix}");
    }
    assert_eq!(fresh.compile_lexicon(), bytes);
    let mut damaged = bytes.clone();
    damaged.truncate(bytes.len() - 1);
    assert_eq!(
        error_ids(fresh.load_compiled_lexicon(&damaged)),
        [ids::LEXICON_CACHE_INVALID]
    );
    let mut future = bytes.clone();
    future[4] = 99;
    assert_eq!(
        error_ids(fresh.load_compiled_lexicon(&future)),
        [ids::LEXICON_CACHE_VERSION]
    );
    assert_eq!(fresh.lexicon("x"), Some(old));
}

#[test]
fn words_without_spaces_are_split_by_the_segmenter() {
    for sample in [THAI, LAO, KHMER, BURMESE] {
        let words = text::words(sample);
        assert!(words.len() >= 2, "{sample}: {words:?}");
        let deleted = text::delete_before(sample, BackspaceMode::Word);
        assert!(
            !deleted.is_empty() && deleted.len() < sample.len(),
            "{sample}: {deleted}"
        );
        assert_eq!(Some(&deleted), words.last(), "{sample}");
    }
    let mut e = engine(&layout("Thai", &unique_chars(&[THAI])));
    add(&mut e, WordFormat::Corpus, WordRole::Words, THAI.as_bytes());
    let lexicon = e.lexicon("x").expect("lexicon");
    assert!(
        lexicon.len() >= 2,
        "{:?}",
        lexicon.words().collect::<Vec<_>>()
    );
    assert!(lexicon.words().all(|(w, _)| THAI.contains(w)));
}
