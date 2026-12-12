use std::collections::BTreeMap;
use std::fmt::Debug;
use std::ops::Bound;

use crate::layout::ConversionEngine;
use crate::limits::WORD_SOURCE_MAX_BYTES;
use crate::message::{ids, Message};
use crate::text;

pub trait Converter: Debug {
    fn add_source(&mut self, bytes: &[u8]) -> Result<(), Vec<Message>>;
    fn candidates(&self, reading: &str, limit: usize) -> Vec<String>;
}

pub fn converter(engine: ConversionEngine) -> Box<dyn Converter> {
    match engine {
        ConversionEngine::Table => Box::<Table>::default(),
    }
}

#[derive(Debug, Default)]
pub struct Table {
    entries: BTreeMap<String, BTreeMap<String, u64>>,
}

impl Converter for Table {
    fn add_source(&mut self, bytes: &[u8]) -> Result<(), Vec<Message>> {
        if bytes.len() > WORD_SOURCE_MAX_BYTES {
            let m = Message::new(ids::FILE_TOO_LARGE)
                .arg("limit", WORD_SOURCE_MAX_BYTES)
                .arg("size", bytes.len());
            return Err(vec![m]);
        }
        let Ok(source) = std::str::from_utf8(bytes) else {
            return Err(vec![Message::new(ids::NOT_UTF8)]);
        };
        let source = source.strip_prefix('\u{feff}').unwrap_or(source);
        let mut rows = Vec::new();
        for (i, line) in source.lines().enumerate() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let fields: Vec<&str> = line.split('\t').collect();
            let frequency = fields.get(2).and_then(|f| f.trim().parse::<u64>().ok());
            match (fields.as_slice(), frequency) {
                ([reading, candidate, _], Some(f))
                    if !reading.is_empty() && !candidate.is_empty() =>
                {
                    rows.push((text::nfc(reading), text::nfc(candidate), f));
                }
                _ => {
                    let m = Message::new(ids::CONVERSION_SOURCE_SYNTAX).arg("line", i + 1);
                    return Err(vec![m]);
                }
            }
        }
        for (reading, candidate, frequency) in rows {
            let count = self
                .entries
                .entry(reading)
                .or_default()
                .entry(candidate)
                .or_insert(0);
            *count = count.saturating_add(frequency);
        }
        Ok(())
    }

    fn candidates(&self, reading: &str, limit: usize) -> Vec<String> {
        let reading = text::nfc(reading);
        let mut exact: Vec<(&str, u64)> = Vec::new();
        let mut longer: Vec<(&str, u64)> = Vec::new();
        let start = Bound::Included(reading.as_str());
        let matching = self
            .entries
            .range::<str, _>((start, Bound::Unbounded))
            .take_while(|(r, _)| r.starts_with(reading.as_str()));
        for (r, candidates) in matching {
            let list = if *r == reading {
                &mut exact
            } else {
                &mut longer
            };
            list.extend(candidates.iter().map(|(c, f)| (c.as_str(), *f)));
        }
        let mut out: Vec<String> = Vec::new();
        for mut list in [exact, longer] {
            list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
            for (candidate, _) in list {
                if out.len() < limit && !out.iter().any(|c| c == candidate) {
                    out.push(candidate.to_string());
                }
            }
        }
        out
    }
}
