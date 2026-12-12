use super::*;

impl Engine {
    pub(super) fn key_down(&mut self, key: &PhysKey, repeat: bool, t: u64) -> Vec<Action> {
        if *key != PhysKey::Backspace {
            return vec![Action::PassThrough];
        }
        self.physical_held = true;
        let actions = if repeat {
            self.physical_repeats = self.physical_repeats.saturating_add(1);
            self.backspace_held();
            self.delete(self.escalated(self.physical_repeats))
        } else {
            self.physical_repeats = 0;
            self.backspace_tap(t)
        };
        if actions.is_empty() {
            return vec![Action::PassThrough];
        }
        actions
    }

    pub(super) fn key_up(&mut self, key: &PhysKey) -> Vec<Action> {
        if *key != PhysKey::Backspace {
            return vec![Action::PassThrough];
        }
        self.physical_repeats = 0;
        self.physical_held = false;
        self.backspace_released()
    }
}
