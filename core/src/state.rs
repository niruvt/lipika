use crate::engine::{KeyRef, PointPx};

#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub layout: String,
    pub screen: String,
    pub pressed: Option<KeyRef>,
    pub chakra: Option<OpenChakra>,
    pub preview: Option<Preview>,
    pub suggestions: Vec<Suggestion>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    pub name: String,
    pub prefix: String,
    pub keys: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OpenChakra {
    pub key: KeyRef,
    pub center_px: PointPx,
    pub placement: Placement,
    pub highlighted: Option<u8>,
    pub slots: Vec<SlotRange>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SlotRange {
    pub from_deg: f32,
    pub to_deg: f32,
    pub first: u8,
    pub last: u8,
    pub text: String,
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
