use crate::engine::{KeyId, PointPx};

#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub layout: String,
    pub screen: String,
    pub pressed: Option<KeyId>,
    pub array: Option<OpenArray>,
    pub preview: Option<Preview>,
    pub suggestions: Vec<Suggestion>,
    pub emoji_enabled: bool,
    pub layout_count: usize,
    pub emoji: Option<EmojiState>,
    pub conversion: Option<ConversionState>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversionState {
    pub segments: Vec<ConversionSegment>,
    pub focus: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversionSegment {
    pub reading: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmojiState {
    pub loaded: bool,
    pub categories: Vec<String>,
    pub category: usize,
    pub emojis: Vec<EmojiItem>,
    pub query: Option<String>,
    pub recents: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmojiItem {
    pub text: String,
    pub name: String,
    pub variants: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    pub prefix: String,
    pub keys: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OpenArray {
    pub key: KeyId,
    pub highlighted: Option<u8>,
    pub elements: Vec<ElementRange>,
    pub center_px: PointPx,
    pub placement: Placement,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ElementRange {
    pub from_deg: f32,
    pub to_deg: f32,
    pub first: u8,
    pub last: u8,
    pub text: String,
    pub combining: bool,
    pub spoken: String,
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
    Conversion,
    DeleteChoice,
}
