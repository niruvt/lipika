mod parse;

use std::collections::BTreeMap;

use crate::message::ids;
use crate::settings::BackspaceMode;

pub use parse::parse_layout;

pub const FORMAT_VERSION: i64 = 1;

pub const MIN_DIRECTIONS: u8 = 2;

pub const MAX_DIRECTIONS: u8 = 12;

pub const DEFAULT_SWIPEABLE: bool = true;

pub const GAP: &str = "gap";

pub const LONG_PRESS_SCREEN_PREFIX: &str = "long_press.";

pub const COMPASS: [&str; 8] = ["n", "ne", "e", "se", "s", "sw", "w", "nw"];

#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub id: String,
    pub name: String,
    pub display_names: BTreeMap<String, String>,
    pub script: String,
    pub direction: TextDirection,
    pub swipe_allowed: bool,
    pub directions: Option<u8>,
    pub start_angle: f64,
    pub backspace: BackspaceMode,
    pub backspace_modes: Vec<BackspaceMode>,
    pub word_sources: Vec<WordSource>,
    pub groups: BTreeMap<String, Vec<String>>,
    pub modes: Vec<PreviewMode>,
    pub chakras: BTreeMap<String, Ring>,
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

#[derive(Debug, Clone, PartialEq)]
pub struct Ring {
    pub directions: u8,
    pub start_angle: f64,
    pub mode: RingMode,
    pub ring: Vec<String>,
    pub physical: [u8; 8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RingMode {
    Replace,
    Append,
}

impl RingMode {
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "replace" => Some(Self::Replace),
            "append" => Some(Self::Append),
            _ => None,
        }
    }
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
    pub chakra: Option<Ring>,
    pub swipeable: bool,
    pub opens: Option<Opens>,
    pub action: Option<KeyAction>,
    pub long_press: Option<LongPress>,
}

impl Key {
    pub fn text(&self) -> Option<&str> {
        if self.action.is_some() || self.opens.is_some() {
            return None;
        }
        match &self.content {
            KeyContent::Text(text) => Some(text),
            KeyContent::Defined(_) => self.label.as_deref(),
            KeyContent::Gap => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyContent {
    Text(String),
    Defined(String),
    Gap,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LongPress {
    Action(KeyAction),
    Lock,
    Keys(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewMode {
    pub name: String,
    pub starts_after: Vec<String>,
    pub keys: Vec<String>,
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
