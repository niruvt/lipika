use super::*;

use crate::layout::KeyContent;
use crate::state::Placement;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ChakraTouch {
    pub(super) key: KeyRef,
    pub(super) down: PointPx,
    pub(super) center: PointPx,
    pub(super) placement: Placement,
    pub(super) radius: f32,
    pub(super) directions: u8,
    pub(super) inside: bool,
    pub(super) highlighted: Option<u8>,
}

pub fn slot_at(from: PointPx, to: PointPx, directions: u8, dead_radius: f32) -> Option<u8> {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    if directions == 0 || dx.hypot(dy) < dead_radius {
        return None;
    }
    let turn = std::f32::consts::TAU;
    let angle = dx.atan2(-dy).rem_euclid(turn);
    let step = turn / f32::from(directions);
    let slot = (angle / step).round() as u32 % u32::from(directions);
    u8::try_from(slot).ok()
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
        let template = self.layout.chakras.get(key.chakra.as_ref()?)?;
        let geometry = self.geometry.get(&self.screen)?;
        let radius = geometry.chakra_radius_px;
        let mut chakra = ChakraTouch {
            key: key_ref,
            down,
            center: down,
            placement: Placement::AtTouch,
            radius,
            directions: template.directions,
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
        chakra.highlighted = slot_at(from, at, chakra.directions, dead);
    }

    pub(super) fn chakra_output(&self, chakra: &ChakraTouch) -> Option<String> {
        let key = self.key(chakra.key)?;
        let base = match &key.content {
            KeyContent::Text(text) => text.as_str(),
            KeyContent::Defined(_) => "",
        };
        let mut output = base.to_string();
        if let Some(slot) = chakra.highlighted {
            let template = self.layout.chakras.get(key.chakra.as_ref()?)?;
            output.push_str(template.ring.get(usize::from(slot))?);
        }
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
