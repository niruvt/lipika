use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Choice {
    before: String,
    cluster: String,
    options: Vec<ChoiceOption>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ChoiceOption {
    shown: String,
    removed: String,
    kept: String,
}

impl Engine {
    pub(super) fn backspace_tap(&mut self, t: u64) -> Vec<Action> {
        let plain = self.has_selection
            || self.backspace_mode() != BackspaceMode::Grapheme
            || !self.reading.is_empty()
            || self.searching();
        if plain {
            self.deferred = None;
            self.backspace_tapped = None;
            return self.delete(false);
        }
        if let Some(choice) = self.open_choice().cloned() {
            self.choice = None;
            self.backspace_tapped = Some(t);
            return vec![Action::DeleteBefore(choice.cluster), Action::StateChanged];
        }
        let quick = u64::from(self.settings.global.backspace_quick_ms);
        let series = self
            .backspace_tapped
            .is_some_and(|p| t.saturating_sub(p) <= quick);
        self.backspace_tapped = Some(t);
        if series {
            let count = if self.deferred.take().is_some() { 2 } else { 1 };
            let mut rest = self.before_cursor.as_str();
            for _ in 0..count {
                rest = &rest[..text::last_unit(rest)];
            }
            let gone = &self.before_cursor[rest.len()..];
            if gone.is_empty() {
                return Vec::new();
            }
            return vec![Action::DeleteBefore(gone.to_string())];
        }
        self.deferred = None;
        let cluster = &self.before_cursor[text::last_cluster(&self.before_cursor)..];
        let standard = &self.layout().standard_conjuncts;
        if text::is_conjunct(cluster) && !text::is_standard(cluster, standard) {
            self.deferred = Some(t);
            return vec![Action::RequestTimer {
                at: t.saturating_add(quick),
            }];
        }
        self.delete(false)
    }

    pub(super) fn backspace_held(&mut self) {
        self.deferred = None;
        self.backspace_tapped = None;
    }

    pub(super) fn backspace_released(&self) -> Vec<Action> {
        match self.deferred {
            Some(at) => {
                let quick = u64::from(self.settings.global.backspace_quick_ms);
                vec![Action::RequestTimer {
                    at: at.saturating_add(quick),
                }]
            }
            None => Vec::new(),
        }
    }

    pub(super) fn open_due_choice(&mut self, t: u64) -> Vec<Action> {
        let Some(at) = self.deferred else {
            return Vec::new();
        };
        let quick = u64::from(self.settings.global.backspace_quick_ms);
        let held = self.touch_hold.is_some() || self.physical_held;
        if held || t < at.saturating_add(quick) {
            return Vec::new();
        }
        self.deferred = None;
        self.choice = self.build_choice();
        vec![Action::StateChanged]
    }

    fn build_choice(&self) -> Option<Choice> {
        let before = &self.before_cursor;
        let start = text::last_cluster(before);
        let cluster = &before[start..];
        let prefix = &before[..start];
        let word = prefix
            .char_indices()
            .rev()
            .find(|(_, c)| c.is_whitespace())
            .map_or(0, |(i, c)| i + c.len_utf8());
        let base = &prefix[word..];
        let units = text::choice_units(cluster, &self.layout().standard_conjuncts);
        let mut options = Vec::new();
        let mut kept_len = 0;
        for unit in &units {
            let kept = &cluster[..kept_len];
            let shown = format!("{base}{kept}");
            if !shown.is_empty() {
                options.push(ChoiceOption {
                    shown,
                    removed: cluster[kept_len..].to_string(),
                    kept: kept.to_string(),
                });
            }
            kept_len += unit.len();
        }
        (!options.is_empty()).then(|| Choice {
            before: before.clone(),
            cluster: cluster.to_string(),
            options,
        })
    }

    pub(super) fn open_choice(&self) -> Option<&Choice> {
        self.choice
            .as_ref()
            .filter(|c| c.before == self.before_cursor)
    }

    pub(super) fn choice_candidates(&self) -> Option<Vec<suggest::Candidate>> {
        let choice = self.open_choice()?;
        let list = choice
            .options
            .iter()
            .map(|o| suggest::Candidate {
                shown: o.shown.clone(),
                kind: SuggestionKind::DeleteChoice,
                delete: o.removed.clone(),
                commit: o.kept.clone(),
            })
            .collect();
        Some(list)
    }

    pub(super) fn pick_choice(&mut self, chosen: suggest::Candidate) -> Vec<Action> {
        self.choice = None;
        self.deferred = None;
        self.backspace_tapped = None;
        self.picked_choice = Some(chosen.commit);
        vec![Action::DeleteBefore(chosen.delete), Action::StateChanged]
    }

    pub(super) fn dismiss(&mut self) -> Vec<Action> {
        self.deferred = None;
        if self.choice.take().is_some() {
            vec![Action::StateChanged]
        } else {
            Vec::new()
        }
    }
}
