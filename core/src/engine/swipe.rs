use std::collections::BTreeMap;

use super::{PointPx, RectPx};
use crate::lexicon::Lexicon;
use crate::text;

pub const MAX_POINTS: usize = 1000;
pub const MIN_STEP_PX: f32 = 2.0;
pub const ALTERNATIVES: usize = 3;
const SAMPLES: usize = 32;
const MAX_CANDIDATES: usize = 4000;
const START_RADIUS_KEYS: f32 = 1.5;
const END_RADIUS_KEYS: f32 = 2.0;
const SHAPE_WEIGHT: f32 = 0.5;
const FREQUENCY_WEIGHT: f32 = 0.08;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Path {
    pub points: Vec<PointPx>,
    pub keys: Vec<String>,
}

impl Path {
    pub fn add(&mut self, at: PointPx, key: Option<&str>) {
        let far = self
            .points
            .last()
            .is_none_or(|p| (p.x - at.x).hypot(p.y - at.y) >= MIN_STEP_PX);
        if far && self.points.len() < MAX_POINTS {
            self.points.push(at);
        }
        if let Some(key) = key {
            if self.keys.last().is_none_or(|k| k != key) {
                self.keys.push(key.to_string());
            }
        }
    }

    pub fn length(&self) -> f32 {
        length(&self.points)
    }

    pub fn is_swipe(&self) -> bool {
        self.keys.len() >= 2
    }
}

pub struct Board {
    centres: BTreeMap<String, PointPx>,
    key_size: f32,
}

impl Board {
    pub fn new(keys: &[(String, RectPx)]) -> Self {
        let mut centres = BTreeMap::new();
        let mut widths: Vec<f32> = Vec::new();
        for (text, rect) in keys {
            let centre = PointPx {
                x: rect.x + rect.width / 2.0,
                y: rect.y + rect.height / 2.0,
            };
            centres.insert(text::nfc(text), centre);
            widths.push(rect.width.min(rect.height));
        }
        widths.sort_by(f32::total_cmp);
        let key_size = widths
            .get(widths.len() / 2)
            .copied()
            .unwrap_or(1.0)
            .max(1.0);
        Self { centres, key_size }
    }

    fn segment(&self, word: &str) -> Option<Vec<PointPx>> {
        let mut out: Vec<PointPx> = Vec::new();
        let mut rest = word;
        while !rest.is_empty() {
            let (len, centre) = self
                .centres
                .iter()
                .filter(|(t, _)| rest.starts_with(t.as_str()))
                .map(|(t, c)| (t.len(), *c))
                .max_by_key(|(len, _)| *len)?;
            if out.last() != Some(&centre) {
                out.push(centre);
            }
            rest = &rest[len..];
        }
        Some(out)
    }

    fn near(&self, at: PointPx, keys: f32) -> Vec<&str> {
        let limit = self.key_size * keys;
        self.centres
            .iter()
            .filter(|(_, c)| (c.x - at.x).hypot(c.y - at.y) <= limit)
            .map(|(t, _)| t.as_str())
            .collect()
    }
}

pub fn decode(board: &Board, lexicon: &Lexicon, path: &Path) -> Vec<String> {
    let (Some(&first), Some(&last)) = (path.points.first(), path.points.last()) else {
        return Vec::new();
    };
    let drawn = resample(&path.points);
    let end_limit = board.key_size * END_RADIUS_KEYS;
    let mut scored: Vec<(f32, &str)> = Vec::new();
    let mut seen = 0usize;
    for start in board.near(first, START_RADIUS_KEYS) {
        for (word, frequency) in lexicon.starting_with(start) {
            if seen >= MAX_CANDIDATES {
                break;
            }
            let Some(ideal) = board.segment(word) else {
                continue;
            };
            let Some(end) = ideal.last() else {
                continue;
            };
            if ideal.len() < 2 || (end.x - last.x).hypot(end.y - last.y) > end_limit {
                continue;
            }
            seen += 1;
            let template = resample(&ideal);
            let location = mean_distance(&drawn, &template) / board.key_size;
            let shape = mean_distance(&normalize(&drawn), &normalize(&template));
            let bonus = FREQUENCY_WEIGHT * (1.0 + frequency as f32).ln();
            scored.push((location + SHAPE_WEIGHT * shape - bonus, word));
        }
    }
    scored.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(b.1)));
    scored.dedup_by(|a, b| a.1 == b.1);
    scored
        .into_iter()
        .take(1 + ALTERNATIVES)
        .map(|(_, w)| w.to_string())
        .collect()
}

fn length(points: &[PointPx]) -> f32 {
    points
        .windows(2)
        .map(|w| (w[1].x - w[0].x).hypot(w[1].y - w[0].y))
        .sum()
}

fn resample(points: &[PointPx]) -> Vec<PointPx> {
    let total = length(points);
    if points.len() < 2 || total <= 0.0 {
        return vec![
            points
                .first()
                .copied()
                .unwrap_or(PointPx { x: 0.0, y: 0.0 });
            SAMPLES
        ];
    }
    let step = total / (SAMPLES - 1) as f32;
    let mut out = vec![points[0]];
    let mut carried = 0.0;
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        let segment = (b.x - a.x).hypot(b.y - a.y);
        let mut along = step - carried;
        while along <= segment && out.len() < SAMPLES {
            let f = along / segment;
            out.push(PointPx {
                x: a.x + (b.x - a.x) * f,
                y: a.y + (b.y - a.y) * f,
            });
            along += step;
        }
        carried = (carried + segment) % step;
    }
    while out.len() < SAMPLES {
        out.push(points[points.len() - 1]);
    }
    out
}

fn normalize(points: &[PointPx]) -> Vec<PointPx> {
    let n = points.len().max(1) as f32;
    let cx = points.iter().map(|p| p.x).sum::<f32>() / n;
    let cy = points.iter().map(|p| p.y).sum::<f32>() / n;
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for p in points {
        min_x = min_x.min(p.x);
        max_x = max_x.max(p.x);
        min_y = min_y.min(p.y);
        max_y = max_y.max(p.y);
    }
    let scale = (max_x - min_x).max(max_y - min_y).max(1.0);
    points
        .iter()
        .map(|p| PointPx {
            x: (p.x - cx) / scale,
            y: (p.y - cy) / scale,
        })
        .collect()
}

fn mean_distance(a: &[PointPx], b: &[PointPx]) -> f32 {
    let n = a.len().min(b.len()).max(1) as f32;
    a.iter()
        .zip(b)
        .map(|(p, q)| (p.x - q.x).hypot(p.y - q.y))
        .sum::<f32>()
        / n
}
