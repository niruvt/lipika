mod parse;

use std::collections::BTreeMap;

use crate::message::ids;

pub use parse::parse_layout;

pub const FORMAT_VERSION: i64 = 1;

pub const MAX_ROW_WIDTH: f64 = 12.0;

pub const DEFAULT_WIDTH: f64 = 1.0;

pub const DEFAULT_SWIPEABLE: bool = true;

pub const COMPASS: [&str; 8] = ["n", "ne", "e", "se", "s", "sw", "w", "nw"];

#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub id: String,
    pub name: String,
    pub display_names: BTreeMap<String, String>,
    pub script: String,
    pub direction: TextDirection,
    pub swipe_allowed: bool,
    pub word_sources: Vec<WordSource>,
    pub chakras: BTreeMap<String, ChakraTemplate>,
    pub screens: BTreeMap<String, Screen>,
    pub swipe_screens: Option<BTreeMap<String, Screen>>,
    pub physical: Option<Physical>,
    pub ipa: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextDirection {
    Ltr,
    Rtl,
}

impl TextDirection {
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "ltr" => Some(Self::Ltr),
            "rtl" => Some(Self::Rtl),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordSource {
    pub file: String,
    pub format: String,
    pub role: WordRole,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordRole {
    Words,
    Suffixes,
    Ngrams,
}

impl WordRole {
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "words" => Some(Self::Words),
            "suffixes" => Some(Self::Suffixes),
            "ngrams" => Some(Self::Ngrams),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChakraTemplate {
    pub directions: u8,
    pub ring: Vec<String>,
    pub physical: [u8; 8],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Screen {
    pub rows: Vec<Row>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub keys: Vec<Key>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    pub content: KeyContent,
    pub label: Option<String>,
    pub chakra: Option<String>,
    pub shade: Option<String>,
    pub swipeable: bool,
    pub width: f64,
    pub opens: Option<Opens>,
    pub action: Option<KeyAction>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyContent {
    Text(String),
    Defined(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opens {
    pub screen: String,
    pub return_mode: ScreenReturn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenReturn {
    AfterOne,
    Stay,
    Toggle,
}

impl ScreenReturn {
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "after_one" => Some(Self::AfterOne),
            "stay" => Some(Self::Stay),
            "toggle" => Some(Self::Toggle),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    Backspace,
    Enter,
    Space,
    NextLayout,
    NextInputMethod,
    Hide,
}

impl KeyAction {
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "backspace" => Some(Self::Backspace),
            "enter" => Some(Self::Enter),
            "space" => Some(Self::Space),
            "next_layout" => Some(Self::NextLayout),
            "next_input_method" => Some(Self::NextInputMethod),
            "hide" => Some(Self::Hide),
            _ => None,
        }
    }

    pub fn label_id(self) -> &'static str {
        match self {
            Self::Backspace => ids::LABEL_BACKSPACE,
            Self::Enter => ids::LABEL_ENTER,
            Self::Space => ids::LABEL_SPACE,
            Self::NextLayout => ids::LABEL_NEXT_LAYOUT,
            Self::NextInputMethod => ids::LABEL_NEXT_INPUT_METHOD,
            Self::Hide => ids::LABEL_HIDE,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Physical {
    pub source: PhysicalSource,
    pub map: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalSource {
    Os,
    Map,
}

impl PhysicalSource {
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "os" => Some(Self::Os),
            "map" => Some(Self::Map),
            _ => None,
        }
    }
}
