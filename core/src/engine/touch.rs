use super::*;

use crate::layout::{KeyAction, KeyContent, Opens, ScreenReturn};

impl Engine {
    pub(super) fn touch_down(&mut self, id: u32, x: f32, y: f32, t: u64) -> Vec<Action> {
        let hit = self.hit(x, y);
        let mut touch = Touch {
            key: hit,
            chakra: None,
        };
        let Some(key_ref) = hit else {
            self.touches.insert(id, touch);
            return Vec::new();
        };
        self.pressed = Some(key_ref);
        let mut actions = vec![Action::StateChanged];
        if !self.is_backspace(key_ref) {
            touch.chakra = self.open_chakra(key_ref, PointPx { x, y });
        }
        self.touches.insert(id, touch);
        if self.is_backspace(key_ref) {
            let at = t.saturating_add(BACKSPACE_REPEAT_DELAY_MS);
            self.touch_hold = Some(TouchHold {
                id,
                repeats: 0,
                next_at: at,
            });
            actions.push(Action::Feedback(Feedback::KeyTap));
            actions.extend(self.delete(false));
            actions.push(Action::RequestTimer { at });
        }
        actions
    }

    pub(super) fn touch_move(&mut self, id: u32, x: f32, y: f32) -> Vec<Action> {
        let Some(mut touch) = self.touches.get(&id).copied() else {
            return Vec::new();
        };
        let Some(mut chakra) = touch.chakra else {
            return Vec::new();
        };
        let before = chakra.highlighted;
        self.move_chakra(&mut chakra, PointPx { x, y });
        touch.chakra = Some(chakra);
        self.touches.insert(id, touch);
        if chakra.highlighted == before {
            return Vec::new();
        }
        let mut actions = vec![Action::StateChanged];
        if chakra.highlighted.is_some() {
            actions.push(Action::Feedback(Feedback::ChakraSelect));
        }
        actions
    }

    pub(super) fn touch_up(&mut self, id: u32) -> Vec<Action> {
        let Some(touch) = self.touches.remove(&id) else {
            return Vec::new();
        };
        self.release(touch.key);
        if self.touch_hold.is_some_and(|h| h.id == id) {
            self.touch_hold = None;
            return vec![Action::StateChanged];
        }
        let Some(key_ref) = touch.key else {
            return Vec::new();
        };
        let mut actions = vec![Action::StateChanged];
        match touch.chakra {
            Some(chakra) => actions.extend(self.release_chakra(&chakra)),
            None => actions.extend(self.tap(key_ref)),
        }
        actions
    }

    fn release_chakra(&mut self, chakra: &ChakraTouch) -> Vec<Action> {
        let mut actions = vec![Action::Feedback(Feedback::KeyTap)];
        if let Some(output) = self.chakra_output(chakra) {
            actions.push(Action::Commit(output));
            self.end_one_shot(&mut actions);
        }
        actions
    }

    pub(super) fn touch_cancel(&mut self, id: u32) -> Vec<Action> {
        let Some(touch) = self.touches.remove(&id) else {
            return Vec::new();
        };
        self.release(touch.key);
        if self.touch_hold.is_some_and(|h| h.id == id) {
            self.touch_hold = None;
        }
        vec![Action::StateChanged]
    }

    pub(super) fn timer(&mut self, t: u64) -> Vec<Action> {
        let Some(mut hold) = self.touch_hold else {
            return Vec::new();
        };
        if t < hold.next_at {
            return Vec::new();
        }
        hold.repeats = hold.repeats.saturating_add(1);
        hold.next_at = t.saturating_add(BACKSPACE_REPEAT_INTERVAL_MS);
        self.touch_hold = Some(hold);
        let mut actions = self.delete(self.escalated(hold.repeats));
        actions.push(Action::RequestTimer { at: hold.next_at });
        actions
    }

    fn hit(&self, x: f32, y: f32) -> Option<KeyRef> {
        let geometry = self.geometry.get(&self.screen)?;
        let found = geometry.keys.iter().find(|(_, rect)| rect.contains(x, y));
        found.map(|(key_ref, _)| *key_ref)
    }

    fn release(&mut self, hit: Option<KeyRef>) {
        if hit.is_some() && self.pressed == hit {
            self.pressed = None;
        }
    }

    fn is_backspace(&self, key_ref: KeyRef) -> bool {
        let action = self.key(key_ref).and_then(|k| k.action);
        action == Some(KeyAction::Backspace)
    }

    fn tap(&mut self, key_ref: KeyRef) -> Vec<Action> {
        let Some(key) = self.key(key_ref).cloned() else {
            return Vec::new();
        };
        let mut actions = vec![Action::Feedback(Feedback::KeyTap)];
        if let Some(opens) = &key.opens {
            self.open_screen(opens);
            actions.push(Action::StateChanged);
            return actions;
        }
        let performed = self.perform(&key);
        let typed = performed.iter().any(|a| matches!(a, Action::Commit(_)));
        actions.extend(performed);
        if typed {
            self.end_one_shot(&mut actions);
        }
        actions
    }

    fn perform(&self, key: &Key) -> Vec<Action> {
        match key.action {
            Some(KeyAction::Backspace) => self.delete(false),
            Some(KeyAction::Enter) => vec![Action::Commit("\n".to_string())],
            Some(KeyAction::Space) => vec![Action::Commit(" ".to_string())],
            Some(KeyAction::NextLayout) => vec![Action::NextLayout],
            Some(KeyAction::NextInputMethod) => vec![Action::NextInputMethod],
            Some(KeyAction::Hide) => vec![Action::Hide],
            None => match &key.content {
                KeyContent::Text(text) => vec![Action::Commit(text.clone())],
                KeyContent::Defined(_) => Vec::new(),
            },
        }
    }

    fn open_screen(&mut self, opens: &Opens) {
        if self.screen == opens.screen {
            if opens.return_mode != ScreenReturn::Stay {
                self.go_back();
            }
            return;
        }
        let previous = std::mem::replace(&mut self.screen, opens.screen.clone());
        self.previous = Some(previous);
        self.one_shot = opens.return_mode == ScreenReturn::AfterOne;
    }

    fn go_back(&mut self) {
        let previous = self.previous.take();
        self.screen = previous.unwrap_or_else(|| MAIN_SCREEN.to_string());
        self.one_shot = false;
    }

    fn end_one_shot(&mut self, actions: &mut Vec<Action>) {
        if self.one_shot {
            self.go_back();
            actions.push(Action::StateChanged);
        }
    }
}
