use super::*;

use crate::layout::{KeyAction, LongPress, Opens, ScreenReturn};

impl Engine {
    pub(super) fn touch_down(&mut self, id: u32, x: f32, y: f32, t: u64) -> Vec<Action> {
        let hit = self.hit(x, y);
        self.swipe_result = None;
        if self.swipe_active() {
            if let Some(key) = self.swipe_key(x, y) {
                let mut path = swipe::Path::default();
                path.add(PointPx { x, y }, Some(&key));
                self.swipes.insert(id, path);
            }
        }
        let down = PointPx { x, y };
        let radius = self.geometry().map_or(0.0, |g| g.chakra_radius_px);
        let mut touch = Touch {
            key: hit,
            chakra: None,
            down,
            dead_radius: radius * self.settings.global.dead_zone as f32,
            long_press_at: None,
            long_pressed: false,
        };
        let Some(key_ref) = hit else {
            self.touches.insert(id, touch);
            return Vec::new();
        };
        self.pressed = Some(key_ref);
        let mut actions = vec![Action::StateChanged];
        if self.is_backspace(key_ref) {
            self.touches.insert(id, touch);
            let at = t.saturating_add(BACKSPACE_REPEAT_DELAY_MS);
            self.touch_hold = Some(TouchHold {
                id,
                repeats: 0,
                next_at: at,
            });
            actions.push(Action::Feedback(Feedback::KeyTap));
            actions.extend(self.backspace_tap(t));
            actions.push(Action::RequestTimer { at });
            return actions;
        }
        touch.chakra = self.open_chakra(key_ref, down);
        let has_long_press = self.key(key_ref).is_some_and(|k| k.long_press.is_some());
        if touch.chakra.is_none() && has_long_press {
            let delay = u64::from(self.settings.global.long_press_ms);
            let at = t.saturating_add(delay);
            touch.long_press_at = Some(at);
            actions.push(Action::RequestTimer { at });
        }
        self.touches.insert(id, touch);
        actions
    }

    pub(super) fn touch_move(&mut self, id: u32, x: f32, y: f32) -> Vec<Action> {
        let Some(mut touch) = self.touches.get(&id).copied() else {
            return Vec::new();
        };
        let at = PointPx { x, y };
        if self.swipes.contains_key(&id) {
            let key = self.swipe_key(x, y);
            if let Some(path) = self.swipes.get_mut(&id) {
                path.add(at, key.as_deref());
                if path.is_swipe() {
                    touch.long_press_at = None;
                    self.touches.insert(id, touch);
                }
            }
        }
        if touch.long_press_at.is_some() && chakra::distance(touch.down, at) > touch.dead_radius {
            touch.long_press_at = None;
            self.touches.insert(id, touch);
        }
        let Some(mut ring) = touch.chakra else {
            return Vec::new();
        };
        let before = ring.highlighted;
        self.move_chakra(&mut ring, at);
        touch.chakra = Some(ring);
        self.touches.insert(id, touch);
        if ring.highlighted == before {
            return Vec::new();
        }
        let mut actions = vec![Action::StateChanged];
        if ring.highlighted.is_some() {
            actions.push(Action::Feedback(Feedback::ChakraSelect));
        }
        actions
    }

    pub(super) fn touch_up(&mut self, id: u32) -> Vec<Action> {
        let Some(touch) = self.touches.remove(&id) else {
            return Vec::new();
        };
        self.release(touch.key);
        let path = self.swipes.remove(&id);
        if let Some(path) = path.filter(|p| p.is_swipe() && p.length() > touch.dead_radius) {
            return self.finish_swipe(&path);
        }
        if self.touch_hold.is_some_and(|h| h.id == id) {
            self.touch_hold = None;
            let mut actions = vec![Action::StateChanged];
            actions.extend(self.backspace_released());
            return actions;
        }
        if touch.long_pressed {
            return vec![Action::StateChanged];
        }
        let Some(key_ref) = touch.key else {
            return Vec::new();
        };
        let mut actions = vec![Action::StateChanged];
        match touch.chakra {
            Some(ring) => actions.extend(self.release_chakra(&ring)),
            None => actions.extend(self.tap(key_ref)),
        }
        actions
    }

    fn release_chakra(&mut self, ring: &ChakraTouch) -> Vec<Action> {
        let mut actions = vec![Action::Feedback(Feedback::KeyTap)];
        if let Some(output) = self.chakra_output(ring) {
            actions.push(Action::Commit(output));
            self.end_one_shot(&mut actions);
        }
        actions
    }

    pub(super) fn touch_cancel(&mut self, id: u32) -> Vec<Action> {
        self.swipes.remove(&id);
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
        let mut actions = self.fire_long_presses(t);
        actions.extend(self.repeat_backspace(t));
        actions.extend(self.open_due_choice(t));
        actions
    }

    fn fire_long_presses(&mut self, t: u64) -> Vec<Action> {
        let due: Vec<u32> = self
            .touches
            .iter()
            .filter(|(_, touch)| touch.long_press_at.is_some_and(|at| at <= t))
            .map(|(id, _)| *id)
            .collect();
        let mut actions = Vec::new();
        for id in due {
            let Some(touch) = self.touches.get_mut(&id) else {
                continue;
            };
            touch.long_press_at = None;
            touch.long_pressed = true;
            if let Some(key_ref) = touch.key {
                actions.extend(self.long_press(key_ref));
            }
        }
        actions
    }

    fn long_press(&mut self, key_ref: KeyRef) -> Vec<Action> {
        let Some(key) = self.key(key_ref).cloned() else {
            return Vec::new();
        };
        let mut actions = vec![Action::Feedback(Feedback::KeyTap)];
        match (&key.long_press, &key.opens) {
            (Some(LongPress::Action(action)), _) => actions.extend(self.action(*action)),
            (Some(LongPress::Lock), Some(opens)) => {
                self.lock_screen(opens);
                actions.push(Action::StateChanged);
            }
            (Some(LongPress::Keys(page)), _) => {
                self.open_page(page);
                actions.push(Action::StateChanged);
            }
            _ => {}
        }
        actions
    }

    fn repeat_backspace(&mut self, t: u64) -> Vec<Action> {
        let Some(mut hold) = self.touch_hold else {
            return Vec::new();
        };
        if t < hold.next_at {
            return Vec::new();
        }
        hold.repeats = hold.repeats.saturating_add(1);
        hold.next_at = t.saturating_add(BACKSPACE_REPEAT_INTERVAL_MS);
        self.touch_hold = Some(hold);
        self.backspace_held();
        let mut actions = self.delete(self.escalated(hold.repeats));
        actions.push(Action::RequestTimer { at: hold.next_at });
        actions
    }

    pub(super) fn hit(&self, x: f32, y: f32) -> Option<KeyRef> {
        let geometry = self.geometry()?;
        let found = geometry.keys.iter().find(|(_, rect)| rect.contains(x, y));
        let id = found.map(|(id, _)| id)?;
        self.key_ref(id)
    }

    pub(super) fn pick_element(&mut self, id: &str, index: u8) -> Vec<Action> {
        let Some(key_ref) = self.key_ref(id) else {
            return Vec::new();
        };
        let Some(key) = self.key(key_ref) else {
            return Vec::new();
        };
        let mut actions = vec![Action::Feedback(Feedback::KeyTap)];
        if let Some(output) = chakra::element_output(key, index) {
            actions.push(Action::Commit(output));
            self.end_one_shot(&mut actions);
        }
        actions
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

    fn perform(&mut self, key: &Key) -> Vec<Action> {
        if let Some(action) = key.action {
            return self.action(action);
        }
        match key.text() {
            Some(text) => vec![Action::Commit(text.to_string())],
            None => Vec::new(),
        }
    }

    fn action(&mut self, action: KeyAction) -> Vec<Action> {
        self.preview = None;
        match action {
            KeyAction::Backspace => self.delete(false),
            KeyAction::Enter => vec![Action::Commit("\n".to_string())],
            KeyAction::Space => vec![Action::Commit(" ".to_string())],
            KeyAction::NextLayout => {
                self.next_layout();
                vec![Action::StateChanged]
            }
            KeyAction::PreviousLayout => {
                self.previous_layout();
                vec![Action::StateChanged]
            }
            KeyAction::NextInputMethod => vec![Action::NextInputMethod],
            KeyAction::Layouts => vec![Action::ShowLayouts],
            KeyAction::Emoji => self.open_emoji(),
            KeyAction::Hide => vec![Action::Hide],
        }
    }

    fn open_screen(&mut self, opens: &Opens) {
        if self.screen == opens.screen {
            if self.locked || opens.return_mode != ScreenReturn::Stay {
                self.go_back();
            }
            return;
        }
        let previous = std::mem::replace(&mut self.screen, opens.screen.clone());
        self.previous = Some(previous);
        self.one_shot = opens.return_mode == ScreenReturn::AfterOne;
        self.locked = false;
    }

    fn lock_screen(&mut self, opens: &Opens) {
        if self.screen != opens.screen {
            let previous = std::mem::replace(&mut self.screen, opens.screen.clone());
            self.previous = Some(previous);
        }
        self.one_shot = false;
        self.locked = true;
    }

    fn open_page(&mut self, page: &str) {
        let previous = std::mem::replace(&mut self.screen, page.to_string());
        self.previous = Some(previous);
        self.one_shot = true;
        self.locked = false;
    }

    fn go_back(&mut self) {
        let previous = self.previous.take();
        self.screen = previous.unwrap_or_else(|| MAIN_SCREEN.to_string());
        self.one_shot = false;
        self.locked = false;
    }

    fn end_one_shot(&mut self, actions: &mut Vec<Action>) {
        if self.one_shot {
            self.go_back();
            actions.push(Action::StateChanged);
        }
    }
}
