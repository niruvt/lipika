use std::time::{Duration, Instant};

use swarachakra_core::engine::*;
use swarachakra_core::layout::{WordFormat, WordRole};
use swarachakra_core::{parse_layout, parse_settings};

const MASTER: &[u8] = b"format_version = 1\nlayouts = [\"devanagari.toml\", \"latin.toml\"]\n";
const DEVANAGARI: &[u8] = include_bytes!("../../layouts/devanagari.toml");
const LATIN: &[u8] = include_bytes!("../../layouts/latin.toml");
const CATALOG: &[u8] = include_bytes!("../../i18n/en/core.ftl");
const SPEECH: &[u8] = include_bytes!("../../speech/und.tsv");
const SETTINGS: &[u8] = b"format_version = 1\n[global]\nenabled = [\"devanagari\", \"latin\"]\n\
    [layout.devanagari]\nsuggestions = true\nlearning = true\n\
    [layout.latin]\nsuggestions = true\nlearning = true\nswipe = true\nauto_space = true\n";
const WORDS: &[u8] =
    "घर\t50\nघरी\t20\nकमल\t30\nthe\t100\nthat\t60\nthis\t40\nkeyboard\t9\n".as_bytes();
const ROUNDS: usize = 300;
const KEY_SIZE: f32 = 100.0;
const COLUMNS: usize = 10;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }

    fn mutate(&mut self, seed: &[u8]) -> Vec<u8> {
        let mut out = seed.to_vec();
        for _ in 0..1 + self.below(8) {
            let at = self.below(out.len() + 1);
            match self.below(5) {
                0 if at < out.len() => out[at] = self.next() as u8,
                1 if at < out.len() => {
                    out.remove(at);
                }
                2 => out.insert(at, self.next() as u8),
                3 => out.truncate(at),
                _ => {
                    let from = self.below(out.len());
                    let piece: Vec<u8> = out
                        .iter()
                        .skip(from)
                        .take(self.below(64))
                        .copied()
                        .collect();
                    let at = at.min(out.len());
                    out.splice(at..at, piece);
                }
            }
        }
        out
    }

    fn input(&mut self, seed: &[u8]) -> Vec<u8> {
        if self.below(4) == 0 {
            let len = self.below(512);
            self.bytes(len)
        } else {
            self.mutate(seed)
        }
    }
}

fn engine() -> Engine {
    let mut e = match Engine::new(MASTER, &[DEVANAGARI, LATIN], SETTINGS) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    for layout in ["devanagari", "latin"] {
        e.add_word_source(layout, WordFormat::Freq, WordRole::Words, WORDS)
            .expect("words");
    }
    e
}

fn geometry(e: &Engine) -> Vec<Event> {
    let layout = e.layout();
    let screens = layout.swipe_screens.as_ref().unwrap_or(&layout.screens);
    screens
        .iter()
        .chain(layout.screens.iter())
        .map(|(name, screen)| {
            let keys = screen
                .keys
                .iter()
                .enumerate()
                .map(|(i, key)| {
                    let rect = RectPx {
                        x: (i % COLUMNS) as f32 * KEY_SIZE,
                        y: (i / COLUMNS) as f32 * KEY_SIZE,
                        width: KEY_SIZE,
                        height: KEY_SIZE,
                    };
                    (key.id.clone(), rect)
                })
                .collect();
            Event::SetGeometry {
                screen: name.clone(),
                keyboard_rect: RectPx {
                    x: 0.0,
                    y: 0.0,
                    width: KEY_SIZE * COLUMNS as f32,
                    height: KEY_SIZE * 6.0,
                },
                optical_center: PointPx { x: 500.0, y: 300.0 },
                keys,
                chakra_radius_px: 150.0,
            }
        })
        .collect()
}

fn random_event(rng: &mut Rng, t: &mut u64) -> Event {
    *t += 1 + rng.below(40) as u64;
    let t = *t;
    let id = rng.below(3) as u32;
    let x = rng.below(1200) as f32 - 100.0;
    let y = rng.below(700) as f32 - 50.0;
    match rng.below(16) {
        0..=2 => Event::TouchDown { id, x, y, t },
        3..=6 => Event::TouchMove { id, x, y, t },
        7..=9 => Event::TouchUp { id, x, y, t },
        10 => Event::TouchCancel { id, t },
        11 => Event::Timer { t },
        12 => Event::PickSuggestion {
            index: rng.below(20) as u8,
            t,
        },
        13 => Event::Context {
            field: FieldInfo::default(),
            before_cursor: ["", "घर ", "the ", "a"][rng.below(4)].to_string(),
            has_selection: false,
        },
        14 => Event::KeyDown {
            key: [
                PhysKey::Char('a'),
                PhysKey::Backspace,
                PhysKey::Enter,
                PhysKey::Space,
            ][rng.below(4)]
            .clone(),
            mods: Mods::default(),
            repeat: false,
            t,
        },
        _ => Event::SetDay {
            day: rng.below(1000) as u32,
        },
    }
}

fn event_log(seed: u64, len: usize) -> Vec<Event> {
    let mut rng = Rng(seed);
    let mut t = 0;
    let mut log = geometry(&engine());
    log.extend((0..len).map(|_| random_event(&mut rng, &mut t)));
    log
}

#[test]
fn parsers_survive_damaged_input() {
    let mut rng = Rng(0x5eed_0001);
    for _ in 0..ROUNDS {
        let _ = parse_layout(&rng.input(DEVANAGARI));
        let _ = parse_layout(&rng.input(LATIN));
        let _ = parse_settings(&rng.input(SETTINGS));
        let _ = Engine::new(&rng.input(MASTER), &[DEVANAGARI, LATIN], SETTINGS);
    }
}

#[test]
fn every_loader_survives_damaged_input() {
    let mut rng = Rng(0x5eed_0002);
    let mut e = engine();
    let compiled = e.compile_lexicon();
    let formats = [
        WordFormat::Plain,
        WordFormat::Freq,
        WordFormat::Hunspell,
        WordFormat::Aosp,
        WordFormat::Wordnet,
        WordFormat::Corpus,
        WordFormat::Ngram,
    ];
    let roles = [WordRole::Words, WordRole::Suffixes, WordRole::Ngrams];
    let key = [3u8; 32];
    for round in 0..ROUNDS {
        let format = formats[round % formats.len()];
        let role = roles[rng.below(roles.len())];
        let _ = e.add_word_source("latin", format, role, &rng.input(WORDS));
        let _ = e.load_translations("en", &rng.input(CATALOG));
        let _ = e.add_speech_source("en", &rng.input(SPEECH));
        let _ = e.add_conversion_source("latin", &rng.input(b"ka\t\xe0\xa4\x95\t5\n"));
        let _ = e.add_emoji_list(
            &rng.input(b"1F600 ; fully-qualified # \xf0\x9f\x98\x80 E1.0 grinning face\n"),
        );
        let _ = e.add_emoji_names("en", &rng.input("😀\tgrinning face\n".as_bytes()));
        let _ = e.load_compiled_lexicon(&rng.input(&compiled));
        let mut blob = b"SCUD\x01\x00".to_vec();
        let tail = rng.below(96);
        blob.extend(rng.bytes(tail));
        let _ = e.load_user_data(&rng.input(&blob), &key);
    }
}

#[test]
fn event_streams_never_panic() {
    for seed in 1..=8u64 {
        let mut e = engine();
        for event in event_log(seed, 600) {
            let _ = e.handle_event(event);
            let _ = e.state();
        }
    }
}

#[test]
fn the_same_event_log_gives_the_same_actions() {
    for seed in [11u64, 12, 13] {
        let log = event_log(seed, 800);
        let run = |log: &[Event]| -> Vec<Vec<Action>> {
            let mut e = engine();
            log.iter()
                .map(|event| e.handle_event(event.clone()))
                .collect()
        };
        assert_eq!(run(&log), run(&log), "seed {seed}");
    }
}

#[test]
fn handle_event_stays_fast() {
    let mut e = engine();
    let mut times: Vec<Duration> = event_log(21, 3000)
        .into_iter()
        .map(|event| {
            let start = Instant::now();
            let _ = e.handle_event(event);
            start.elapsed()
        })
        .collect();
    times.sort();
    let p99 = times[times.len() * 99 / 100];
    assert!(p99 < Duration::from_millis(25), "p99 {p99:?}");
}

fn synthetic_words(count: usize) -> Vec<u8> {
    let mut rng = Rng(0x5eed_0003);
    let letters: Vec<char> = "qwertyuiopasdfghjklzxcvbnm".chars().collect();
    let mut out = String::new();
    for i in 0..count {
        let len = 2 + rng.below(8);
        let word: String = (0..len)
            .map(|_| letters[rng.below(letters.len())])
            .collect();
        out.push_str(&format!("{word}\t{}\n", 1 + i % 1000));
    }
    out.into_bytes()
}

#[test]
fn big_lexicons_decode_and_load_in_time() {
    let master = b"format_version = 1\nlayouts = [\"latin.toml\"]\n";
    let settings = b"format_version = 1\n[layout.latin]\nswipe = true\n";
    let mut e = match Engine::new(master, &[LATIN], settings) {
        Ok(e) => e,
        Err(errors) => panic!("engine rejected: {errors:?}"),
    };
    e.add_word_source(
        "latin",
        WordFormat::Freq,
        WordRole::Words,
        &synthetic_words(100_000),
    )
    .expect("words");
    let compiled = e.compile_lexicon();
    let start = Instant::now();
    e.load_compiled_lexicon(&compiled).expect("compiled");
    let load = start.elapsed();
    assert!(load < Duration::from_secs(3), "load {load:?}");

    for event in geometry(&e) {
        e.handle_event(event);
    }
    let mut slowest = Duration::ZERO;
    for (n, y) in [(0u64, 50.0f32), (1, 150.0), (2, 250.0)] {
        let t = 10_000 * (n + 1);
        e.handle_event(Event::TouchDown {
            id: 0,
            x: 50.0,
            y,
            t,
        });
        for step in 1..=40u64 {
            let x = 50.0 + step as f32 * 22.0;
            let wobble = (step % 3) as f32 * 30.0;
            e.handle_event(Event::TouchMove {
                id: 0,
                x,
                y: y + wobble,
                t: t + step,
            });
        }
        let start = Instant::now();
        e.handle_event(Event::TouchUp {
            id: 0,
            x: 930.0,
            y,
            t: t + 50,
        });
        slowest = slowest.max(start.elapsed());
    }
    assert!(slowest < Duration::from_millis(500), "decode {slowest:?}");
}
