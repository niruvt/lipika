use std::borrow::Cow;
use std::collections::BTreeMap;
use std::io::Read;

use flate2::read::MultiGzDecoder;

use crate::layout::WordFormat;
use crate::limits::WORD_SOURCE_MAX_BYTES;
use crate::message::{ids, Message};
use crate::text;

const GZIP_MAGIC: [u8; 2] = [0x1f, 0x8b];
const FREQ_SEPARATORS: [char; 3] = ['\t', ',', ' '];

type Pairs = Vec<(String, u64)>;
pub(crate) type Entries = Vec<(String, u64, String)>;

pub(crate) fn unpack(bytes: &[u8]) -> Result<String, Vec<Message>> {
    if bytes.len() > WORD_SOURCE_MAX_BYTES {
        return Err(vec![too_large(bytes.len())]);
    }
    let raw = if bytes.starts_with(&GZIP_MAGIC) {
        Cow::Owned(gunzip(bytes)?)
    } else {
        Cow::Borrowed(bytes)
    };
    let Ok(source) = std::str::from_utf8(&raw) else {
        return Err(vec![Message::new(ids::NOT_UTF8)]);
    };
    Ok(source
        .strip_prefix('\u{feff}')
        .unwrap_or(source)
        .to_string())
}

pub fn read_source(format: WordFormat, bytes: &[u8]) -> Result<Pairs, Vec<Message>> {
    let entries = read_entries(format, bytes)?;
    Ok(entries
        .into_iter()
        .map(|(entry, f, _)| (entry, f))
        .collect())
}

pub(crate) fn read_entries(format: WordFormat, bytes: &[u8]) -> Result<Entries, Vec<Message>> {
    let text = unpack(bytes)?;
    let source = text.as_str();
    let plain_entries = |pairs: Pairs| -> Entries {
        pairs
            .into_iter()
            .map(|(e, f)| (e, f, String::new()))
            .collect()
    };
    let entries = match format {
        WordFormat::Plain => plain_entries(plain(source)),
        WordFormat::Freq => freq(source)?,
        WordFormat::Hunspell => hunspell(source),
        WordFormat::Aosp => plain_entries(aosp(source)?),
        WordFormat::Wordnet => plain_entries(wordnet(source)),
        WordFormat::Corpus => plain_entries(corpus(source)),
        WordFormat::Ngram => plain_entries(ngram(source)?),
    };
    Ok(entries
        .into_iter()
        .map(|(entry, frequency, classes)| (text::nfc(&entry), frequency, classes))
        .filter(|(entry, _, _)| !entry.is_empty())
        .collect())
}

fn too_large(size: usize) -> Message {
    Message::new(ids::FILE_TOO_LARGE)
        .arg("limit", WORD_SOURCE_MAX_BYTES)
        .arg("size", size)
}

fn gunzip(bytes: &[u8]) -> Result<Vec<u8>, Vec<Message>> {
    let mut out = Vec::new();
    let limit = u64::try_from(WORD_SOURCE_MAX_BYTES)
        .unwrap_or(u64::MAX)
        .saturating_add(1);
    let read = MultiGzDecoder::new(bytes).take(limit).read_to_end(&mut out);
    if read.is_err() {
        return Err(vec![Message::new(ids::WORD_SOURCE_GZIP)]);
    }
    if out.len() > WORD_SOURCE_MAX_BYTES {
        return Err(vec![too_large(out.len())]);
    }
    Ok(out)
}

fn syntax(format: &str, line: usize) -> Vec<Message> {
    let m = Message::new(ids::WORD_SOURCE_SYNTAX)
        .arg("format", format)
        .arg("line", line + 1);
    vec![m]
}

fn plain(source: &str) -> Pairs {
    let entries: Vec<&str> = source
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let total = entries.len() as u64;
    entries
        .into_iter()
        .zip(0u64..)
        .map(|(entry, rank)| (entry.to_string(), total - rank))
        .collect()
}

fn freq(source: &str) -> Result<Entries, Vec<Message>> {
    let mut pairs = Vec::new();
    let mut first = true;
    for (i, line) in source.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let header = std::mem::take(&mut first);
        let fields: Vec<&str> = line.split('\t').collect();
        if let [entry, count, classes] = fields.as_slice() {
            if let Ok(count) = count.trim().parse::<u64>() {
                pairs.push((entry.trim().to_string(), count, classes.trim().to_string()));
                continue;
            }
        }
        let parsed = FREQ_SEPARATORS.iter().find_map(|sep| {
            let (entry, count) = line.rsplit_once(*sep)?;
            let count = count.trim().parse::<u64>().ok()?;
            Some((entry.trim().to_string(), count, String::new()))
        });
        match parsed {
            Some(pair) => pairs.push(pair),
            None if header => {}
            None => return Err(syntax("freq", i)),
        }
    }
    Ok(pairs)
}

fn hunspell(source: &str) -> Entries {
    let mut pairs = Vec::new();
    let mut first = true;
    for line in source.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if std::mem::take(&mut first) && line.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let field = line.split(char::is_whitespace).next().unwrap_or("");
        let (word, flags) = stem(field);
        pairs.push((word, 1, flags));
    }
    pairs
}

fn stem(field: &str) -> (String, String) {
    let mut out = String::new();
    let mut chars = field.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.extend(chars.next()),
            '/' => return (out, chars.collect()),
            _ => out.push(c),
        }
    }
    (out, String::new())
}

fn aosp(source: &str) -> Result<Pairs, Vec<Message>> {
    let mut pairs = Vec::new();
    for (i, line) in source.lines().enumerate() {
        let fields: BTreeMap<&str, &str> = line
            .trim()
            .split(',')
            .filter_map(|field| field.split_once('='))
            .collect();
        let Some(word) = line.trim().strip_prefix("word=").and(fields.get("word")) else {
            continue;
        };
        match fields.get("f").and_then(|f| f.parse::<u64>().ok()) {
            Some(frequency) => pairs.push((word.to_string(), frequency)),
            None => return Err(syntax("aosp", i)),
        }
    }
    Ok(pairs)
}

fn wordnet(source: &str) -> Pairs {
    let mut pairs = Vec::new();
    for line in source.lines() {
        if line.starts_with(' ') || line.trim().is_empty() {
            continue;
        }
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let lemmas: Vec<&str> = if is_offset(tokens[0]) {
            let count = tokens
                .get(3)
                .and_then(|n| usize::from_str_radix(n, 16).ok())
                .unwrap_or(0);
            (0..count)
                .filter_map(|k| tokens.get(4 + 2 * k).copied())
                .collect()
        } else {
            vec![tokens[0]]
        };
        for lemma in lemmas {
            let lemma = lemma.split('(').next().unwrap_or(lemma);
            for word in lemma.split('_').filter(|w| !w.is_empty()) {
                pairs.push((word.to_string(), 1));
            }
        }
    }
    pairs
}

fn is_offset(token: &str) -> bool {
    token.len() == 8 && token.chars().all(|c| c.is_ascii_digit())
}

fn corpus(source: &str) -> Pairs {
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    for word in text::words(source) {
        *counts.entry(text::nfc(word)).or_insert(0) += 1;
    }
    counts.into_iter().collect()
}

fn ngram(source: &str) -> Result<Pairs, Vec<Message>> {
    let mut pairs = Vec::new();
    for (i, line) in source.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let parsed = line.rsplit_once('\t').and_then(|(words, count)| {
            let count = count.trim().parse::<u64>().ok()?;
            let words: Vec<&str> = words.split_whitespace().collect();
            (words.len() >= 2).then(|| (words.join(" "), count))
        });
        match parsed {
            Some(pair) => pairs.push(pair),
            None => return Err(syntax("ngram", i)),
        }
    }
    Ok(pairs)
}
