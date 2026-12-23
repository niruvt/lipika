use std::collections::BTreeMap;
use std::fmt::Debug;
use std::ops::Bound;

use crate::layout::{ConversionEngine, Inflection};
use crate::learn::Store;
use crate::lexicon::read::unpack;
use crate::message::{ids, Message};
use crate::text;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    pub reading: String,
    pub candidates: Vec<String>,
}

pub trait Converter: Debug {
    fn add_source(&mut self, bytes: &[u8]) -> Result<(), Vec<Message>>;
    fn candidates(&self, reading: &str, limit: usize) -> Vec<String>;

    fn segmented(&self) -> bool {
        false
    }

    fn segments(&self, reading: &str, _fixed: &[usize], _store: &Store) -> Vec<Segment> {
        vec![Segment {
            reading: reading.to_string(),
            candidates: self.candidates(reading, SEGMENT_CANDIDATES),
        }]
    }
}

const SEGMENT_CANDIDATES: usize = 64;

pub fn converter(engine: ConversionEngine, inflection: &Inflection) -> Box<dyn Converter> {
    match engine {
        ConversionEngine::Table => Box::new(Table::with_classes(inflection)),
        ConversionEngine::Lattice => Box::new(crate::lattice::Lattice::with_classes(inflection)),
    }
}

type Okuri = BTreeMap<String, Vec<(String, String, u64)>>;

#[derive(Debug, Default)]
pub struct Table {
    entries: BTreeMap<String, BTreeMap<String, u64>>,
    okuri: Okuri,
    starts: BTreeMap<String, Vec<String>>,
}

impl Table {
    pub fn with_classes(inflection: &Inflection) -> Self {
        let starts = inflection
            .classes
            .iter()
            .filter(|c| !c.starts.is_empty())
            .map(|c| (c.name.clone(), c.starts.clone()))
            .collect();
        Self {
            starts,
            ..Self::default()
        }
    }

    fn add_plain(&mut self, reading: String, candidate: String, frequency: u64) {
        let count = self
            .entries
            .entry(reading)
            .or_default()
            .entry(candidate)
            .or_insert(0);
        *count = count.saturating_add(frequency);
    }

    fn okuri_candidates(&self, reading: &str) -> Vec<(String, u64)> {
        let mut out = Vec::new();
        for (i, _) in reading.char_indices().skip(1) {
            let (stem, ending) = reading.split_at(i);
            let Some(entries) = self.okuri.get(stem) else {
                continue;
            };
            for (class, candidate, frequency) in entries {
                let allowed = self
                    .starts
                    .get(class)
                    .is_some_and(|list| list.iter().any(|s| ending.starts_with(s.as_str())));
                if allowed {
                    out.push((format!("{candidate}{ending}"), *frequency));
                }
            }
        }
        out
    }
}

fn syntax(line: usize) -> Vec<Message> {
    vec![Message::new(ids::CONVERSION_SOURCE_SYNTAX).arg("line", line + 1)]
}

fn table_rows(source: &str) -> Result<Vec<(String, String, u64)>, Vec<Message>> {
    let mut rows = Vec::new();
    for (i, line) in source.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let frequency = fields.get(2).and_then(|f| f.trim().parse::<u64>().ok());
        match (fields.as_slice(), frequency) {
            ([reading, candidate, _], Some(f)) if !reading.is_empty() && !candidate.is_empty() => {
                rows.push((text::nfc(reading), text::nfc(candidate), f));
            }
            _ => return Err(syntax(i)),
        }
    }
    Ok(rows)
}

type SkkRow = (String, Option<String>, Vec<String>);

fn skk_rows(source: &str) -> Result<Vec<SkkRow>, Vec<Message>> {
    let mut rows = Vec::new();
    for (i, line) in source.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with(';') {
            continue;
        }
        let Some((reading, rest)) = line.split_once(" /") else {
            return Err(syntax(i));
        };
        let candidates: Vec<String> = rest
            .split('/')
            .map(|c| c.split(';').next().unwrap_or("").trim())
            .filter(|c| !c.is_empty())
            .map(text::nfc)
            .collect();
        let reading = reading.trim();
        if reading.is_empty() || candidates.is_empty() {
            return Err(syntax(i));
        }
        let mut chars = reading.chars();
        let last = chars.next_back();
        let stem: String = chars.collect();
        let okuri = last.filter(|c| c.is_ascii_lowercase() && !stem.is_empty() && !stem.is_ascii());
        match okuri {
            Some(letter) => rows.push((text::nfc(&stem), Some(letter.to_string()), candidates)),
            None => rows.push((text::nfc(reading), None, candidates)),
        }
    }
    Ok(rows)
}

fn is_skk(source: &str) -> bool {
    source
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with(';') && !l.starts_with('#'))
        .is_some_and(|l| !l.contains('\t') && l.contains(" /"))
}

impl Converter for Table {
    fn add_source(&mut self, bytes: &[u8]) -> Result<(), Vec<Message>> {
        let source = unpack(bytes)?;
        if is_skk(&source) {
            for (reading, okuri, candidates) in skk_rows(&source)? {
                let n = candidates.len() as u64;
                for (candidate, rank) in candidates.into_iter().zip(0u64..) {
                    let frequency = n - rank;
                    match &okuri {
                        Some(letter) => self.okuri.entry(reading.clone()).or_default().push((
                            letter.clone(),
                            candidate,
                            frequency,
                        )),
                        None => self.add_plain(reading.clone(), candidate, frequency),
                    }
                }
            }
            return Ok(());
        }
        for (reading, candidate, frequency) in table_rows(&source)? {
            self.add_plain(reading, candidate, frequency);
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
        let okuri = self.okuri_candidates(&reading);
        let okuri: Vec<(&str, u64)> = okuri.iter().map(|(c, f)| (c.as_str(), *f)).collect();
        for mut list in [exact, okuri, longer] {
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
