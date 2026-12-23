use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Converting {
    segments: Vec<SegmentState>,
    focus: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SegmentState {
    reading: String,
    candidates: Vec<String>,
    chosen: usize,
}

impl SegmentState {
    fn text(&self) -> &str {
        self.candidates
            .get(self.chosen)
            .map_or(self.reading.as_str(), String::as_str)
    }
}

impl Converting {
    fn text(&self) -> String {
        self.segments.iter().map(SegmentState::text).collect()
    }

    fn lengths(&self) -> Vec<usize> {
        self.segments
            .iter()
            .map(|s| s.reading.chars().count())
            .collect()
    }
}

impl Engine {
    pub(super) fn segmented(&self) -> bool {
        self.converters
            .get(&self.layout().id)
            .is_some_and(|c| c.segmented())
    }

    pub(super) fn composing(&self) -> String {
        match &self.converting {
            Some(c) => c.text(),
            None => self.reading.clone(),
        }
    }

    fn segment_reading(&self, fixed: &[usize]) -> Vec<SegmentState> {
        let Some(converter) = self.converters.get(&self.layout().id) else {
            return Vec::new();
        };
        let empty = Store::default();
        let store = if self.learning_allowed() {
            &self.store
        } else {
            &empty
        };
        converter
            .segments(&self.reading, fixed, store)
            .into_iter()
            .map(|s| SegmentState {
                reading: s.reading,
                candidates: s.candidates,
                chosen: 0,
            })
            .collect()
    }

    pub(super) fn start_conversion(&mut self) -> Vec<Action> {
        let segments = self.segment_reading(&[]);
        if segments.is_empty() {
            return Vec::new();
        }
        let converting = Converting { segments, focus: 0 };
        let text = converting.text();
        self.converting = Some(converting);
        vec![Action::SetComposing(text), Action::StateChanged]
    }

    pub(super) fn converting_input(&mut self, action: Action) -> Vec<Action> {
        match action {
            Action::Commit(t) if t == " " => {
                if let Some(c) = self.converting.as_mut() {
                    if let Some(segment) = c.segments.get_mut(c.focus) {
                        let count = segment.candidates.len().max(1);
                        segment.chosen = (segment.chosen + 1) % count;
                    }
                }
                vec![Action::SetComposing(self.composing()), Action::StateChanged]
            }
            Action::Commit(t) if t == "\n" => vec![self.commit_conversion(), Action::StateChanged],
            Action::Commit(t) => {
                let done = self.commit_conversion();
                self.reading = text::nfc(&t);
                vec![
                    done,
                    Action::SetComposing(self.reading.clone()),
                    Action::StateChanged,
                ]
            }
            Action::DeleteBefore(_) => {
                self.converting = None;
                vec![
                    Action::SetComposing(self.reading.clone()),
                    Action::StateChanged,
                ]
            }
            other => vec![other],
        }
    }

    pub(super) fn commit_conversion(&mut self) -> Action {
        let Some(converting) = self.converting.take() else {
            return Action::Commit(std::mem::take(&mut self.reading));
        };
        if self.learning_allowed() {
            for segment in converting.segments.iter().filter(|s| s.chosen > 0) {
                self.store
                    .learn_conversion(&segment.reading, segment.text(), self.day);
                self.unsaved += 1;
            }
        }
        self.reading.clear();
        Action::Commit(converting.text())
    }

    pub(super) fn pick_conversion(&mut self, index: usize) -> Vec<Action> {
        let last = {
            let Some(c) = self.converting.as_mut() else {
                return Vec::new();
            };
            let Some(segment) = c.segments.get_mut(c.focus) else {
                return Vec::new();
            };
            if index >= segment.candidates.len() {
                return Vec::new();
            }
            segment.chosen = index;
            if c.focus + 1 < c.segments.len() {
                c.focus += 1;
                false
            } else {
                true
            }
        };
        if last {
            vec![self.commit_conversion(), Action::StateChanged]
        } else {
            vec![Action::SetComposing(self.composing()), Action::StateChanged]
        }
    }

    pub(super) fn focus_segment(&mut self, forward: bool) -> Vec<Action> {
        let Some(c) = self.converting.as_mut() else {
            return Vec::new();
        };
        let last = c.segments.len().saturating_sub(1);
        c.focus = if forward {
            (c.focus + 1).min(last)
        } else {
            c.focus.saturating_sub(1)
        };
        vec![Action::StateChanged]
    }

    pub(super) fn resize_segment(&mut self, grow: bool) -> Vec<Action> {
        let Some(c) = self.converting.as_ref() else {
            return Vec::new();
        };
        let lengths = c.lengths();
        let focus = c.focus;
        let before: usize = lengths[..focus].iter().sum();
        let room = self.reading.chars().count() - before;
        let current = lengths[focus];
        let wanted = if grow {
            current + 1
        } else {
            current.saturating_sub(1)
        };
        if wanted == 0 || wanted > room || wanted == current {
            return Vec::new();
        }
        let mut fixed: Vec<usize> = lengths[..focus].to_vec();
        fixed.push(wanted);
        let kept: Vec<usize> = c.segments[..focus].iter().map(|s| s.chosen).collect();
        let mut segments = self.segment_reading(&fixed);
        for (segment, chosen) in segments.iter_mut().zip(kept) {
            if chosen < segment.candidates.len() {
                segment.chosen = chosen;
            }
        }
        let focus = focus.min(segments.len().saturating_sub(1));
        self.converting = Some(Converting { segments, focus });
        vec![Action::SetComposing(self.composing()), Action::StateChanged]
    }

    pub(super) fn conversion_candidates_now(&self) -> Option<Vec<String>> {
        let c = self.converting.as_ref()?;
        Some(c.segments.get(c.focus)?.candidates.clone())
    }

    pub(super) fn conversion_state(&self) -> Option<ConversionState> {
        let c = self.converting.as_ref()?;
        Some(ConversionState {
            segments: c
                .segments
                .iter()
                .map(|s| ConversionSegment {
                    reading: s.reading.clone(),
                    text: s.text().to_string(),
                })
                .collect(),
            focus: c.focus,
        })
    }
}
