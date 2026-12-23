use std::collections::BTreeMap;
use std::ops::Bound;

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use zeroize::Zeroizing;

use crate::limits::{
    LEARNED_BIGRAMS_MAX, LEARNED_CONVERSIONS_MAX, LEARNED_SUFFIXES_MAX, LEARNED_WORDS_MAX,
    USER_DATA_MAX_BYTES,
};
use crate::message::{ids, Message};

pub const KEY_BYTES: usize = 32;
const MAGIC: &[u8; 4] = b"SCUD";
const VERSION: u16 = 1;
const NONCE_BYTES: usize = 24;
const HEADER_BYTES: usize = MAGIC.len() + 2;
const AGE_DAYS: u64 = 30;
pub const RECENTS_MAX: usize = 32;

pub type Key = Zeroizing<[u8; KEY_BYTES]>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Usage {
    pub count: u32,
    pub day: u32,
}

type Pair = (String, String);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Store {
    words: BTreeMap<String, Usage>,
    suffixes: BTreeMap<Pair, Usage>,
    bigrams: BTreeMap<Pair, Usage>,
    recents: Vec<String>,
    conversions: BTreeMap<Pair, Usage>,
}

impl Store {
    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
            && self.suffixes.is_empty()
            && self.bigrams.is_empty()
            && self.recents.is_empty()
            && self.conversions.is_empty()
    }

    pub fn learn_conversion(&mut self, reading: &str, text: &str, day: u32) {
        let key = (reading.to_string(), text.to_string());
        bump(
            self.conversions
                .entry(key)
                .or_insert(Usage { count: 0, day }),
            day,
        );
        prune(&mut self.conversions, LEARNED_CONVERSIONS_MAX, day);
    }

    pub fn conversion_count(&self, reading: &str, text: &str) -> u32 {
        if self.conversions.is_empty() {
            return 0;
        }
        self.conversions
            .get(&(reading.to_string(), text.to_string()))
            .map_or(0, |u| u.count)
    }

    pub fn learn_word(&mut self, word: &str, day: u32) {
        bump(
            self.words
                .entry(word.to_string())
                .or_insert(Usage { count: 0, day }),
            day,
        );
        prune(&mut self.words, LEARNED_WORDS_MAX, day);
    }

    pub fn learn_suffix(&mut self, stem: &str, suffix: &str, day: u32) {
        let key = (stem.to_string(), suffix.to_string());
        bump(
            self.suffixes.entry(key).or_insert(Usage { count: 0, day }),
            day,
        );
        prune(&mut self.suffixes, LEARNED_SUFFIXES_MAX, day);
    }

    pub fn learn_bigram(&mut self, first: &str, second: &str, day: u32) {
        let key = (first.to_string(), second.to_string());
        bump(
            self.bigrams.entry(key).or_insert(Usage { count: 0, day }),
            day,
        );
        prune(&mut self.bigrams, LEARNED_BIGRAMS_MAX, day);
    }

    pub fn use_recent(&mut self, emoji: &str) {
        self.recents.retain(|r| r != emoji);
        self.recents.insert(0, emoji.to_string());
        self.recents.truncate(RECENTS_MAX);
    }

    pub fn recents(&self) -> &[String] {
        &self.recents
    }

    pub fn word_count(&self, word: &str) -> u32 {
        self.words.get(word).map_or(0, |u| u.count)
    }

    pub fn suffix_count(&self, stem: &str, suffix: &str) -> u32 {
        let key = (stem.to_string(), suffix.to_string());
        self.suffixes.get(&key).map_or(0, |u| u.count)
    }

    pub fn completions(&self, prefix: &str, limit: usize) -> Vec<(&str, u32)> {
        let mut found: Vec<(&str, u32)> = self
            .words
            .range::<str, _>((Bound::Included(prefix), Bound::Unbounded))
            .take_while(|(w, _)| w.starts_with(prefix))
            .map(|(w, u)| (w.as_str(), u.count))
            .collect();
        found.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        found.truncate(limit);
        found
    }

    pub fn next_words(&self, previous: &str, limit: usize) -> Vec<(&str, u32)> {
        let start = (previous.to_string(), String::new());
        let mut found: Vec<(&str, u32)> = self
            .bigrams
            .range(start..)
            .take_while(|((first, _), _)| first == previous)
            .map(|((_, second), u)| (second.as_str(), u.count))
            .collect();
        found.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        found.truncate(limit);
        found
    }

    pub fn export(&self) -> String {
        let mut out = String::new();
        for (word, u) in &self.words {
            out.push_str(&format!("word\t{word}\t{}\t{}\n", u.count, u.day));
        }
        for ((stem, suffix), u) in &self.suffixes {
            out.push_str(&format!(
                "suffix\t{stem}\t{suffix}\t{}\t{}\n",
                u.count, u.day
            ));
        }
        for ((first, second), u) in &self.bigrams {
            out.push_str(&format!(
                "bigram\t{first}\t{second}\t{}\t{}\n",
                u.count, u.day
            ));
        }
        for emoji in &self.recents {
            out.push_str(&format!("recent\t{emoji}\n"));
        }
        for ((reading, text), u) in &self.conversions {
            out.push_str(&format!(
                "conversion\t{reading}\t{text}\t{}\t{}\n",
                u.count, u.day
            ));
        }
        out
    }

    fn encode(&self) -> Zeroizing<Vec<u8>> {
        let mut out = Zeroizing::new(Vec::new());
        put(&mut out, self.words.len() as u64);
        for (word, u) in &self.words {
            put_text(&mut out, word);
            put_usage(&mut out, *u);
        }
        for map in [&self.suffixes, &self.bigrams] {
            put(&mut out, map.len() as u64);
            for ((a, b), u) in map {
                put_text(&mut out, a);
                put_text(&mut out, b);
                put_usage(&mut out, *u);
            }
        }
        put(&mut out, self.recents.len() as u64);
        for emoji in &self.recents {
            put_text(&mut out, emoji);
        }
        if !self.conversions.is_empty() {
            put(&mut out, self.conversions.len() as u64);
            for ((a, b), u) in &self.conversions {
                put_text(&mut out, a);
                put_text(&mut out, b);
                put_usage(&mut out, *u);
            }
        }
        out
    }

    fn decode(bytes: &[u8]) -> Option<Self> {
        let mut r = Reader { bytes, at: 0 };
        let mut store = Store::default();
        for _ in 0..r.count(LEARNED_WORDS_MAX)? {
            let word = r.text()?;
            store.words.insert(word, r.usage()?);
        }
        for (map, limit) in [
            (&mut store.suffixes, LEARNED_SUFFIXES_MAX),
            (&mut store.bigrams, LEARNED_BIGRAMS_MAX),
        ] {
            for _ in 0..r.count(limit)? {
                let pair = (r.text()?, r.text()?);
                map.insert(pair, r.usage()?);
            }
        }
        for _ in 0..r.count(RECENTS_MAX)? {
            store.recents.push(r.text()?);
        }
        if r.at < bytes.len() {
            for _ in 0..r.count(LEARNED_CONVERSIONS_MAX)? {
                let pair = (r.text()?, r.text()?);
                store.conversions.insert(pair, r.usage()?);
            }
        }
        (r.at == bytes.len()).then_some(store)
    }
}

pub fn seal(store: &Store, key: &Key) -> Option<Vec<u8>> {
    let mut nonce = [0u8; NONCE_BYTES];
    getrandom::fill(&mut nonce).ok()?;
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&VERSION.to_le_bytes());
    let cipher = XChaCha20Poly1305::new(key.as_slice().into());
    let plain = store.encode();
    let payload = Payload {
        msg: plain.as_slice(),
        aad: &out,
    };
    let sealed = cipher.encrypt(XNonce::from_slice(&nonce), payload).ok()?;
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&sealed);
    Some(out)
}

pub fn open(blob: &[u8], key: &Key) -> Result<Store, Vec<Message>> {
    if blob.is_empty() {
        return Ok(Store::default());
    }
    if blob.len() > USER_DATA_MAX_BYTES {
        let m = Message::new(ids::FILE_TOO_LARGE)
            .arg("limit", USER_DATA_MAX_BYTES)
            .arg("size", blob.len());
        return Err(vec![m]);
    }
    let invalid = || vec![Message::new(ids::USER_DATA_INVALID)];
    if blob.len() < HEADER_BYTES + NONCE_BYTES || !blob.starts_with(MAGIC) {
        return Err(invalid());
    }
    let version = u16::from_le_bytes([blob[4], blob[5]]);
    if version != VERSION {
        return Err(invalid());
    }
    let (header, rest) = blob.split_at(HEADER_BYTES);
    let (nonce, sealed) = rest.split_at(NONCE_BYTES);
    let cipher = XChaCha20Poly1305::new(key.as_slice().into());
    let payload = Payload {
        msg: sealed,
        aad: header,
    };
    let Ok(plain) = cipher.decrypt(XNonce::from_slice(nonce), payload) else {
        return Err(vec![Message::new(ids::USER_DATA_DECRYPT)]);
    };
    let plain = Zeroizing::new(plain);
    Store::decode(&plain).ok_or_else(invalid)
}

fn bump(usage: &mut Usage, day: u32) {
    usage.count = usage.count.saturating_add(1);
    usage.day = usage.day.max(day);
}

fn score(u: &Usage, today: u32) -> u64 {
    let age = u64::from(today.saturating_sub(u.day));
    u64::from(u.count) * AGE_DAYS * 1000 / (AGE_DAYS + age)
}

fn prune<K: Ord + Clone>(map: &mut BTreeMap<K, Usage>, limit: usize, today: u32) {
    if map.len() <= limit {
        return;
    }
    let mut ranked: Vec<(K, Usage)> = std::mem::take(map).into_iter().collect();
    ranked.sort_by(|a, b| {
        score(&b.1, today)
            .cmp(&score(&a.1, today))
            .then(a.0.cmp(&b.0))
    });
    ranked.truncate(limit);
    *map = ranked.into_iter().collect();
}

fn put(out: &mut Vec<u8>, mut n: u64) {
    loop {
        let low = (n & 0x7f) as u8;
        n >>= 7;
        if n == 0 {
            out.push(low);
            return;
        }
        out.push(low | 0x80);
    }
}

fn put_text(out: &mut Vec<u8>, text: &str) {
    put(out, text.len() as u64);
    out.extend_from_slice(text.as_bytes());
}

fn put_usage(out: &mut Vec<u8>, u: Usage) {
    put(out, u64::from(u.count));
    put(out, u64::from(u.day));
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn number(&mut self) -> Option<u64> {
        let mut n: u64 = 0;
        for shift in (0..64).step_by(7) {
            let byte = *self.bytes.get(self.at)?;
            self.at += 1;
            n |= u64::from(byte & 0x7f).checked_shl(shift)?;
            if byte & 0x80 == 0 {
                return Some(n);
            }
        }
        None
    }

    fn count(&mut self, limit: usize) -> Option<usize> {
        let n = usize::try_from(self.number()?).ok()?;
        (n <= limit).then_some(n)
    }

    fn text(&mut self) -> Option<String> {
        let len = usize::try_from(self.number()?).ok()?;
        let end = self.at.checked_add(len)?;
        let bytes = self.bytes.get(self.at..end)?;
        self.at = end;
        std::str::from_utf8(bytes).ok().map(str::to_string)
    }

    fn usage(&mut self) -> Option<Usage> {
        let count = u32::try_from(self.number()?).ok()?;
        let day = u32::try_from(self.number()?).ok()?;
        Some(Usage { count, day })
    }
}
