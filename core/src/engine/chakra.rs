use super::*;

use crate::layout::{Array, ArrayMode};
use crate::state::{ElementRange, Placement};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ChakraTouch {
    pub(super) key: KeyRef,
    pub(super) down: PointPx,
    pub(super) center: PointPx,
    pub(super) placement: Placement,
    pub(super) radius: f32,
    pub(super) count: u8,
    pub(super) start_angle: f32,
    pub(super) inside: bool,
    pub(super) moved: bool,
    pub(super) shared: bool,
    pub(super) highlighted: Option<u8>,
}

pub fn element_at(
    from: PointPx,
    to: PointPx,
    count: u8,
    start_angle: f32,
    dead_radius: f32,
) -> Option<u8> {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    if count == 0 || dx.hypot(dy) < dead_radius {
        return None;
    }
    let angle = dx.atan2(-dy).to_degrees() - start_angle;
    let step = 360.0 / f32::from(count);
    let element = (angle / step).round().rem_euclid(f32::from(count));
    u8::try_from(element as u32).ok()
}

pub fn shared_ranges(array: &Array, start_angle: f32) -> Vec<ElementRange> {
    let n = array.elements.len();
    let filled: Vec<usize> = (0..n).filter(|&i| !array.elements[i].is_empty()).collect();
    if filled.is_empty() || filled.len() == n {
        return element_ranges(array, start_angle);
    }
    let step = 360.0 / n as f32;
    let slot = |i: usize| {
        let from = start_angle + i as f32 * step - step / 2.0;
        (from, from + step)
    };
    let width = 360.0 / filled.len() as f32;
    let mut low = f32::MIN;
    let mut high = f32::MAX;
    for (j, &i) in filled.iter().enumerate() {
        let (from, to) = slot(i);
        low = low.max(to - (j as f32 + 1.0) * width);
        high = high.min(from - j as f32 * width);
    }
    let spans: Vec<(f32, f32)> = if low <= high + 1e-3 {
        let a = (low + high) / 2.0;
        (0..filled.len())
            .map(|j| (a + j as f32 * width, a + (j as f32 + 1.0) * width))
            .collect()
    } else {
        filled
            .iter()
            .enumerate()
            .map(|(j, &i)| {
                let previous = filled[(j + filled.len() - 1) % filled.len()];
                let next = filled[(j + 1) % filled.len()];
                let before = (i + n - previous - 1) % n;
                let after = (next + n - i - 1) % n;
                let (from, to) = slot(i);
                (
                    from - before as f32 * step / 2.0,
                    to + after as f32 * step / 2.0,
                )
            })
            .collect()
    };
    filled
        .iter()
        .zip(spans)
        .map(|(&i, (from, to))| {
            let text = array.elements[i].clone();
            ElementRange {
                from_deg: from.rem_euclid(360.0),
                to_deg: from.rem_euclid(360.0) + (to - from),
                first: i as u8,
                last: i as u8,
                combining: text::starts_with_mark(&text),
                text,
                spoken: String::new(),
            }
        })
        .collect()
}

pub fn range_at(
    ranges: &[ElementRange],
    from: PointPx,
    to: PointPx,
    dead_radius: f32,
) -> Option<u8> {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    if dx.hypot(dy) < dead_radius {
        return None;
    }
    let angle = dx.atan2(-dy).to_degrees();
    ranges
        .iter()
        .find(|r| (angle - r.from_deg).rem_euclid(360.0) < r.to_deg - r.from_deg)
        .map(|r| r.first)
}

pub fn element_ranges(array: &Array, start_angle: f32) -> Vec<ElementRange> {
    let n = array.elements.len();
    if n == 0 {
        return Vec::new();
    }
    let step = 360.0 / n as f32;
    let start = start_angle;
    let mut out: Vec<ElementRange> = Vec::new();
    for (i, text) in array.elements.iter().enumerate() {
        let slot = i as u8;
        if let Some(last) = out.last_mut() {
            if text.is_empty() && last.text.is_empty() {
                last.last = slot;
                last.to_deg += step;
                continue;
            }
        }
        let from = start + i as f32 * step - step / 2.0;
        out.push(ElementRange {
            from_deg: from,
            to_deg: from + step,
            first: slot,
            last: slot,
            text: text.clone(),
            combining: text::starts_with_mark(text),
            spoken: String::new(),
        });
    }
    let wraps = out.len() > 1 && out[0].text.is_empty() && out[out.len() - 1].text.is_empty();
    if wraps {
        let first = out.remove(0);
        if let Some(last) = out.last_mut() {
            last.last = first.last;
            last.to_deg += first.to_deg - first.from_deg;
        }
    }
    for range in &mut out {
        let width = range.to_deg - range.from_deg;
        range.from_deg = range.from_deg.rem_euclid(360.0);
        range.to_deg = range.from_deg + width;
    }
    out
}

pub fn fits(rect: RectPx, center: PointPx, radius: f32) -> bool {
    center.x - radius >= rect.x
        && center.y - radius >= rect.y
        && center.x + radius <= rect.x + rect.width
        && center.y + radius <= rect.y + rect.height
}

pub fn distance(a: PointPx, b: PointPx) -> f32 {
    (a.x - b.x).hypot(a.y - b.y)
}

impl Engine {
    pub(super) fn open_chakra(&self, key_ref: KeyRef, down: PointPx) -> Option<ChakraTouch> {
        if self.swipe_active() {
            return None;
        }
        let key = self.key(key_ref)?;
        if key.action.is_some() || key.opens.is_some() {
            return None;
        }
        let array = key.array.as_ref()?;
        let geometry = self.geometry()?;
        let radius = geometry.chakra_radius_px;
        let mut chakra = ChakraTouch {
            key: key_ref,
            down,
            center: down,
            placement: Placement::AtTouch,
            radius,
            count: u8::try_from(array.elements.len()).ok()?,
            start_angle: self.start_angle(&key.id),
            inside: false,
            moved: false,
            shared: self.shares_empty(&key.id),
            highlighted: None,
        };
        if !fits(geometry.keyboard_rect, down, radius) {
            chakra.center = geometry.optical_center;
            chakra.placement = Placement::Moved;
            chakra.inside = distance(down, chakra.center) < radius * (1.0 - self.hysteresis());
        }
        Some(chakra)
    }

    pub(super) fn move_chakra(&self, chakra: &mut ChakraTouch, at: PointPx) {
        let h = self.hysteresis();
        if chakra.placement == Placement::Moved {
            let d = distance(at, chakra.center);
            if chakra.inside && d > chakra.radius * (1.0 + h) {
                chakra.inside = false;
            } else if !chakra.inside && d < chakra.radius * (1.0 - h) {
                chakra.inside = true;
            }
        }
        let from = if chakra.inside {
            chakra.center
        } else {
            chakra.down
        };
        let dead = self.settings.global.dead_zone as f32 * chakra.radius;
        if distance(chakra.down, at) > dead {
            chakra.moved = true;
        }
        if !chakra.moved {
            chakra.highlighted = None;
            return;
        }
        let (n, start) = (chakra.count, chakra.start_angle);
        let shared = self
            .key(chakra.key)
            .and_then(|k| k.array.as_ref())
            .filter(|_| chakra.shared)
            .map(|array| shared_ranges(array, start));
        chakra.highlighted = match shared {
            Some(ranges) => range_at(&ranges, from, at, dead),
            None => element_at(from, at, n, start, dead),
        };
    }

    pub(super) fn chakra_output(&self, chakra: &ChakraTouch) -> Option<String> {
        let key = self.key(chakra.key)?;
        match chakra.highlighted {
            None => {
                let own = text::nfc(key.text().unwrap_or(""));
                (!own.is_empty()).then_some(own)
            }
            Some(index) => element_output(key, index),
        }
    }

    fn hysteresis(&self) -> f32 {
        self.settings.global.hysteresis as f32
    }
}

pub(super) fn element_output(key: &Key, index: u8) -> Option<String> {
    let own = key.text().unwrap_or("");
    let array = key.array.as_ref()?;
    let element = array.elements.get(usize::from(index))?;
    if element.is_empty() {
        return None;
    }
    let output = match array.mode {
        ArrayMode::Append => format!("{own}{element}"),
        ArrayMode::Replace => element.clone(),
    };
    let output = text::nfc(&output);
    if output.is_empty() {
        return None;
    }
    Some(output)
}
