use std::cmp::Ordering;

use crate::conversion::{Converter, Segment, Table};
use crate::layout::Inflection;
use crate::learn::Store;
use crate::lexicon::read::unpack;
use crate::message::{ids, Message};

const WORDS_HEADER: &str = "# lipika-lattice 1";
const MATRIX_HEADER: &str = "# lipika-matrix ";
const LONGEST_WORD: usize = 32;
const UNKNOWN_COST: i32 = 20_000;
const TABLE_COST: i32 = 7_000;
const LEARNED_BONUS: i32 = 4_000;
const TABLE_RANK_BONUS: i32 = 2_000;
const TABLE_RANKS: usize = 8;
const LEARNED_MAX: u32 = 5;
const NOUN_ID: u16 = 1358;
const CANDIDATES_MAX: usize = 64;
const EDGE_ID: u16 = 0;

#[derive(Debug, Clone, Copy)]
struct Word {
    reading: (u32, u16),
    surface: (u32, u16),
    id: u16,
    cost: i16,
    functional: bool,
}

#[derive(Debug, Clone)]
struct Node {
    start: usize,
    end: usize,
    surface: String,
    id: u16,
    cost: i32,
    functional: bool,
}

type Step = (i64, Option<(usize, usize)>, Node);

#[derive(Debug, Default)]
pub struct Lattice {
    readings: String,
    surfaces: String,
    words: Vec<Word>,
    rows: usize,
    cols: usize,
    matrix: Vec<i16>,
    table: Table,
}

impl Lattice {
    pub fn with_classes(inflection: &Inflection) -> Self {
        Self {
            table: Table::with_classes(inflection),
            ..Self::default()
        }
    }

    fn add_words(&mut self, source: &str) -> Result<(), Vec<Message>> {
        let mut added = Vec::new();
        for (i, line) in source.lines().enumerate() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fields: Vec<&str> = line.split('\t').collect();
            let [reading, surface, id, cost, kind] = fields.as_slice() else {
                return Err(syntax(i));
            };
            let (Ok(id), Ok(cost)) = (id.parse::<u16>(), cost.parse::<i16>()) else {
                return Err(syntax(i));
            };
            let (Ok(r_len), Ok(s_len)) =
                (u16::try_from(reading.len()), u16::try_from(surface.len()))
            else {
                return Err(syntax(i));
            };
            if reading.is_empty() || surface.is_empty() || !matches!(*kind, "c" | "f") {
                return Err(syntax(i));
            }
            let r_at = offset(&self.readings).ok_or_else(|| syntax(i))?;
            self.readings.push_str(reading);
            let s_at = offset(&self.surfaces).ok_or_else(|| syntax(i))?;
            self.surfaces.push_str(surface);
            added.push(Word {
                reading: (r_at, r_len),
                surface: (s_at, s_len),
                id,
                cost,
                functional: *kind == "f",
            });
        }
        self.words.extend(added);
        let readings = &self.readings;
        self.words.sort_by(|a, b| {
            slice(readings, a.reading)
                .cmp(slice(readings, b.reading))
                .then(a.cost.cmp(&b.cost))
        });
        Ok(())
    }

    fn add_matrix(&mut self, source: &str) -> Result<(), Vec<Message>> {
        let mut lines = source.lines().enumerate();
        let Some((_, header)) = lines.next() else {
            return Err(syntax(0));
        };
        let sizes: Vec<usize> = header
            .strip_prefix(MATRIX_HEADER)
            .unwrap_or("")
            .split_whitespace()
            .filter_map(|n| n.parse().ok())
            .collect();
        let [rows, cols] = sizes.as_slice() else {
            return Err(syntax(0));
        };
        let mut matrix = Vec::with_capacity(rows.saturating_mul(*cols));
        for (i, line) in lines {
            if line.is_empty() {
                continue;
            }
            let before = matrix.len();
            for n in line.split(' ') {
                matrix.push(n.parse::<i16>().map_err(|_| syntax(i))?);
            }
            if matrix.len() - before != *cols {
                return Err(syntax(i));
            }
        }
        if matrix.len() != rows * cols {
            return Err(syntax(rows + 1));
        }
        self.rows = *rows;
        self.cols = *cols;
        self.matrix = matrix;
        Ok(())
    }

    fn lookup(&self, reading: &str) -> &[Word] {
        let key = reading.as_bytes();
        let order = |w: &Word| slice(&self.readings, w.reading).as_bytes().cmp(key);
        let start = self.words.partition_point(|w| order(w) == Ordering::Less);
        let end = self
            .words
            .partition_point(|w| order(w) != Ordering::Greater);
        &self.words[start..end]
    }

    fn connect(&self, left: u16, right: u16) -> i32 {
        let (l, r) = (usize::from(left), usize::from(right));
        if l < self.rows && r < self.cols {
            i32::from(self.matrix[l * self.cols + r])
        } else {
            0
        }
    }

    fn nodes(
        &self,
        reading: &str,
        bounds: &[usize],
        forced: &[usize],
        store: &Store,
    ) -> Vec<Vec<Node>> {
        let n = bounds.len() - 1;
        let mut starts: Vec<Vec<Node>> = vec![Vec::new(); n];
        for i in 0..n {
            let limit = forced.iter().copied().find(|&f| f > i).unwrap_or(n);
            for j in (i + 1)..=limit.min(i + LONGEST_WORD) {
                let part = &reading[bounds[i]..bounds[j]];
                let ranked = self.table.candidates(part, TABLE_RANKS);
                for word in self.lookup(part) {
                    let surface = slice(&self.surfaces, word.surface).to_string();
                    let rank_bonus = ranked.iter().position(|c| *c == surface).map_or(0, |r| {
                        TABLE_RANK_BONUS / (i32::try_from(r).unwrap_or(i32::MAX - 1) + 1)
                    });
                    let cost = i32::from(word.cost) - rank_bonus - bonus(store, part, &surface);
                    starts[i].push(Node {
                        start: i,
                        end: j,
                        surface,
                        id: word.id,
                        cost,
                        functional: word.functional,
                    });
                }
                for surface in ranked {
                    if starts[i].iter().any(|n| n.end == j && n.surface == surface) {
                        continue;
                    }
                    let cost = TABLE_COST + 500 * i32::try_from(starts[i].len()).unwrap_or(0)
                        - bonus(store, part, &surface);
                    starts[i].push(Node {
                        start: i,
                        end: j,
                        surface,
                        id: NOUN_ID,
                        cost,
                        functional: false,
                    });
                }
            }
            if !starts[i].iter().any(|n| n.end == i + 1) {
                starts[i].push(Node {
                    start: i,
                    end: i + 1,
                    surface: reading[bounds[i]..bounds[i + 1]].to_string(),
                    id: NOUN_ID,
                    cost: UNKNOWN_COST,
                    functional: false,
                });
            }
        }
        starts
    }

    fn best_path(&self, reading: &str, forced: &[usize], store: &Store) -> (Vec<usize>, Vec<Node>) {
        let bounds = char_bounds(reading);
        let n = bounds.len() - 1;
        let starts = self.nodes(reading, &bounds, forced, store);
        let mut best: Vec<Vec<Step>> = vec![Vec::new(); n + 1];
        for i in 0..n {
            for node in &starts[i] {
                let from = if i == 0 {
                    Some((i64::from(self.connect(EDGE_ID, node.id)), None))
                } else {
                    best[i]
                        .iter()
                        .enumerate()
                        .map(|(k, (total, _, prev))| {
                            (
                                total + i64::from(self.connect(prev.id, node.id)),
                                Some((i, k)),
                            )
                        })
                        .min_by_key(|(total, _)| *total)
                };
                if let Some((total, back)) = from {
                    best[node.end].push((total + i64::from(node.cost), back, node.clone()));
                }
            }
        }
        let last = best[n]
            .iter()
            .enumerate()
            .map(|(k, (total, _, node))| (total + i64::from(self.connect(node.id, EDGE_ID)), k))
            .min_by_key(|(total, _)| *total);
        let mut path = Vec::new();
        let mut at = last.map(|(_, k)| (n, k));
        while let Some((pos, k)) = at {
            let (_, back, node) = &best[pos][k];
            path.push(node.clone());
            at = *back;
        }
        path.reverse();
        (bounds, path)
    }

    fn alternatives(&self, reading: &str, head: &str, tail: &str, store: &Store) -> Vec<String> {
        let mut out = Vec::new();
        let mut words: Vec<(i32, String)> = self
            .lookup(head)
            .iter()
            .map(|w| {
                let surface = slice(&self.surfaces, w.surface).to_string();
                (i32::from(w.cost) - bonus(store, head, &surface), surface)
            })
            .collect();
        words.sort_by_key(|(cost, _)| *cost);
        for (_, surface) in words {
            out.push(format!("{surface}{tail}"));
        }
        for surface in self.table.candidates(head, 32) {
            out.push(format!("{surface}{tail}"));
        }
        if !tail.is_empty() {
            for w in self.lookup(reading) {
                out.push(slice(&self.surfaces, w.surface).to_string());
            }
        }
        out.push(reading.to_string());
        out.push(katakana(reading));
        out
    }
}

impl Converter for Lattice {
    fn add_source(&mut self, bytes: &[u8]) -> Result<(), Vec<Message>> {
        let source = unpack(bytes)?;
        if source.starts_with(WORDS_HEADER) {
            self.add_words(&source)
        } else if source.starts_with(MATRIX_HEADER) {
            self.add_matrix(&source)
        } else {
            self.table.add_source(bytes)
        }
    }

    fn candidates(&self, reading: &str, limit: usize) -> Vec<String> {
        let whole: String = self
            .segments(reading, &[], &Store::default())
            .iter()
            .filter_map(|s| s.candidates.first().cloned())
            .collect();
        let mut out = vec![whole];
        out.extend(self.table.candidates(reading, limit));
        out.push(katakana(reading));
        dedup(out, limit)
    }

    fn segmented(&self) -> bool {
        !self.matrix.is_empty()
    }

    fn segments(&self, reading: &str, fixed: &[usize], store: &Store) -> Vec<Segment> {
        if reading.is_empty() {
            return Vec::new();
        }
        let mut forced = Vec::new();
        let mut at = 0;
        let total = reading.chars().count();
        for len in fixed {
            at += len;
            if at >= total {
                break;
            }
            forced.push(at);
        }
        let (bounds, path) = self.best_path(reading, &forced, store);
        let fixed_end = forced.last().copied().unwrap_or(0);
        let mut groups: Vec<Vec<Node>> = Vec::new();
        for node in path {
            let start_new = match groups.last() {
                None => true,
                Some(group) => {
                    let begin = group[0].start;
                    if forced.iter().any(|&f| f > begin && f <= node.start) {
                        true
                    } else if node.start < fixed_end {
                        false
                    } else {
                        !node.functional
                    }
                }
            };
            match groups.last_mut() {
                Some(group) if !start_new => group.push(node),
                _ => groups.push(vec![node]),
            }
        }
        groups
            .into_iter()
            .map(|group| {
                let start = group[0].start;
                let end = group[group.len() - 1].end;
                let text = &reading[bounds[start]..bounds[end]];
                let head_end = group
                    .iter()
                    .skip(1)
                    .find(|n| n.functional)
                    .map_or(end, |n| n.start);
                let head = &reading[bounds[start]..bounds[head_end]];
                let tail: String = group
                    .iter()
                    .filter(|n| n.start >= head_end)
                    .map(|n| n.surface.as_str())
                    .collect();
                let best: String = group.iter().map(|n| n.surface.as_str()).collect();
                let mut candidates = vec![best];
                candidates.extend(self.alternatives(text, head, &tail, store));
                let mut learned: Vec<(u32, String)> = candidates
                    .iter()
                    .filter_map(|c| {
                        let count = store.conversion_count(text, c);
                        (count > 0).then(|| (count, c.clone()))
                    })
                    .collect();
                learned.sort_by_key(|(count, _)| std::cmp::Reverse(*count));
                let mut ordered: Vec<String> = learned.into_iter().map(|(_, c)| c).collect();
                ordered.extend(candidates);
                Segment {
                    reading: text.to_string(),
                    candidates: dedup(ordered, CANDIDATES_MAX),
                }
            })
            .collect()
    }
}

fn bonus(store: &Store, reading: &str, surface: &str) -> i32 {
    let count = store.conversion_count(reading, surface).min(LEARNED_MAX);
    LEARNED_BONUS * i32::try_from(count).unwrap_or(0)
}

fn dedup(list: Vec<String>, limit: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in list {
        if !item.is_empty() && !out.contains(&item) {
            out.push(item);
        }
        if out.len() == limit {
            break;
        }
    }
    out
}

pub(crate) fn katakana(text: &str) -> String {
    text.chars()
        .map(|c| match u32::from(c) {
            0x3041..=0x3096 => char::from_u32(u32::from(c) + 0x60).unwrap_or(c),
            _ => c,
        })
        .collect()
}

fn char_bounds(text: &str) -> Vec<usize> {
    let mut bounds: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
    bounds.push(text.len());
    bounds
}

fn offset(text: &str) -> Option<u32> {
    u32::try_from(text.len()).ok()
}

fn slice(text: &str, (at, len): (u32, u16)) -> &str {
    let at = at as usize;
    &text[at..at + usize::from(len)]
}

fn syntax(line: usize) -> Vec<Message> {
    vec![Message::new(ids::CONVERSION_SOURCE_SYNTAX).arg("line", line + 1)]
}
