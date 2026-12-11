use super::*;

impl Engine {
    pub(super) fn key_down(&mut self, key: &PhysKey, repeat: bool) -> Vec<Action> {
        if *key != PhysKey::Backspace {
            return vec![Action::PassThrough];
        }
        if repeat {
            self.physical_repeats = self.physical_repeats.saturating_add(1);
        } else {
            self.physical_repeats = 0;
        }
        let actions = self.delete(self.escalated(self.physical_repeats));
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
        Vec::new()
    }
}
