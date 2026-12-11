use crate::engine::{KeyRef, PointPx};

#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub screen: String,
    pub pressed: Option<KeyRef>,
    pub chakra: Option<OpenChakra>,
    pub suggestions: Vec<Suggestion>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OpenChakra {
    pub key: KeyRef,
    pub center_px: PointPx,
    pub placement: Placement,
    pub highlighted: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    AtTouch,
    Moved,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub text: String,
    pub kind: SuggestionKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuggestionKind {
    Completion,
    Suffix,
    NextWord,
}
