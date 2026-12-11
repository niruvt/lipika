use super::*;

use crate::layout::{Ring, RingMode};
use crate::state::{Placement, SlotRange};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ChakraTouch {
    pub(super) key: KeyRef,
    pub(super) down: PointPx,
    pub(super) center: PointPx,
    pub(super) placement: Placement,
    pub(super) radius: f32,
    pub(super) directions: u8,
    pub(super) start_angle: f32,
    pub(super) inside: bool,
    pub(super) highlighted: Option<u8>,
}

pub fn slot_at(
    from: PointPx,
    to: PointPx,
    directions: u8,
    start_angle: f32,
    dead_radius: f32,
) -> Option<u8> {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    if directions == 0 || dx.hypot(dy) < dead_radius {
        return None;
    }
    let angle = dx.atan2(-dy).to_degrees() - start_angle;
    let step = 360.0 / f32::from(directions);
    let slot = (angle / step).round().rem_euclid(f32::from(directions));
    u8::try_from(slot as u32).ok()
}

pub fn slot_ranges(ring: &Ring) -> Vec<SlotRange> {
    let n = ring.ring.len();
    if n == 0 {
        return Vec::new();
    }
    let step = 360.0 / n as f32;
    let start = ring.start_angle as f32;
    let mut out: Vec<SlotRange> = Vec::new();
    for (i, text) in ring.ring.iter().enumerate() {
        let slot = i as u8;
        if let Some(last) = out.last_mut() {
            if text.is_empty() && last.text.is_empty() {
                last.last = slot;
                last.to_deg += step;
                continue;
            }
        }
        let from = start + i as f32 * step - step / 2.0;
        out.push(SlotRange {
            from_deg: from,
            to_deg: from + step,
            first: slot,
            last: slot,
            text: text.clone(),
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
        let ring = key.chakra.as_ref()?;
        let geometry = self.geometry.get(&self.screen)?;
        let radius = geometry.chakra_radius_px;
        let mut chakra = ChakraTouch {
            key: key_ref,
            down,
            center: down,
            placement: Placement::AtTouch,
            radius,
            directions: ring.directions,
            start_angle: ring.start_angle as f32,
            inside: false,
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
        let (n, start) = (chakra.directions, chakra.start_angle);
        chakra.highlighted = slot_at(from, at, n, start, dead);
    }

    pub(super) fn chakra_output(&self, chakra: &ChakraTouch) -> Option<String> {
        let key = self.key(chakra.key)?;
        let own = key.text().unwrap_or("");
        let output = match chakra.highlighted {
            None => own.to_string(),
            Some(slot) => {
                let ring = key.chakra.as_ref()?;
                let entry = ring.ring.get(usize::from(slot))?;
                if entry.is_empty() {
                    return None;
                }
                match ring.mode {
                    RingMode::Append => format!("{own}{entry}"),
                    RingMode::Replace => entry.clone(),
                }
            }
        };
        let output = text::nfc(&output);
        if output.is_empty() {
            return None;
        }
        Some(output)
    }

    fn hysteresis(&self) -> f32 {
        self.settings.global.hysteresis as f32
    }
}
