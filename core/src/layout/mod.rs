mod parse;

use std::collections::BTreeMap;

use crate::message::ids;
use crate::settings::BackspaceMode;

pub use parse::parse_layout;

pub const FORMAT_VERSION: i64 = 1;
pub const LAYOUT_FORMAT: i64 = FORMAT_VERSION;

pub const MIN_ELEMENTS: usize = 2;

pub const MAX_ELEMENTS: usize = 12;

pub const DEFAULT_SWIPEABLE: bool = true;

pub const LONG_PRESS_SCREEN_PREFIX: &str = "long_press.";

#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub id: String,
    pub name: String,
    pub display_names: BTreeMap<String, String>,
    pub short_name: String,
    pub script: String,
    pub direction: TextDirection,
    pub swipe_allowed: bool,
    pub backspace: BackspaceMode,
    pub backspace_modes: Vec<BackspaceMode>,
    pub word_sources: Vec<WordSource>,
    pub conversion: Option<Conversion>,
    pub languages: Vec<String>,
    pub speech: BTreeMap<String, BTreeMap<String, String>>,
    pub groups: BTreeMap<String, Vec<String>>,
    pub preview: Option<Preview>,
    pub arrays: BTreeMap<String, Array>,
    pub screens: BTreeMap<String, Screen>,
    pub swipe_screens: Option<BTreeMap<String, Screen>>,
    pub physical: Option<Physical>,
    pub ipa: BTreeMap<String, Vec<String>>,
    pub standard_conjuncts: Vec<String>,
    pub inflection: Inflection,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutInfo {
    pub id: String,
    pub name: String,
    pub display_names: BTreeMap<String, String>,
    pub short_name: String,
    pub word_sources: Vec<WordSource>,
    pub conversion_sources: Vec<ConversionSource>,
    pub affixes: Option<String>,
}

impl Layout {
    pub fn info(&self) -> LayoutInfo {
        LayoutInfo {
            id: self.id.clone(),
            name: self.name.clone(),
            display_names: self.display_names.clone(),
            short_name: self.short_name.clone(),
            word_sources: self.word_sources.clone(),
            conversion_sources: self
                .conversion
                .as_ref()
                .map(|c| c.sources.clone())
                .unwrap_or_default(),
            affixes: self.inflection.affixes.clone(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Inflection {
    pub affixes: Option<String>,
    pub classes: Vec<InflectionClass>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InflectionClass {
    pub name: String,
    pub strip: String,
    pub add: String,
    pub condition: Vec<String>,
    pub endings: Vec<String>,
    pub starts: Vec<String>,
    pub attached: bool,
    pub applies_to_all: bool,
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
pub struct Conversion {
    pub engine: ConversionEngine,
    pub sources: Vec<ConversionSource>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversionEngine {
    Table,
    Lattice,
}

impl ConversionEngine {
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "table" => Some(Self::Table),
            "lattice" => Some(Self::Lattice),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversionSource {
    pub file: String,
    pub format: ConversionFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversionFormat {
    Table,
    Skk,
    LatticeWords,
    LatticeMatrix,
}

impl ConversionFormat {
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "table" => Some(Self::Table),
            "skk" => Some(Self::Skk),
            "lattice_words" => Some(Self::LatticeWords),
            "lattice_matrix" => Some(Self::LatticeMatrix),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordSource {
    pub file: String,
    pub format: WordFormat,
    pub role: WordRole,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordFormat {
    Plain,
    Freq,
    Hunspell,
    Aosp,
    Wordnet,
    Corpus,
    Ngram,
}

impl WordFormat {
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "plain" => Some(Self::Plain),
            "freq" => Some(Self::Freq),
            "hunspell" => Some(Self::Hunspell),
            "aosp" => Some(Self::Aosp),
            "wordnet" => Some(Self::Wordnet),
            "corpus" => Some(Self::Corpus),
            "ngram" => Some(Self::Ngram),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordRole {
    Words,
    Suffixes,
    Ngrams,
    Affixes,
}

impl WordRole {
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "words" => Some(Self::Words),
            "suffixes" => Some(Self::Suffixes),
            "ngrams" => Some(Self::Ngrams),
            "affixes" => Some(Self::Affixes),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Array {
    pub mode: ArrayMode,
    pub elements: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrayMode {
    Replace,
    Append,
}

impl ArrayMode {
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
    pub keys: Vec<Key>,
}

impl Screen {
    pub fn key(&self, id: &str) -> Option<&Key> {
        self.keys.iter().find(|k| k.id == id)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    pub id: String,
    pub source: Option<String>,
    pub content: KeyContent,
    pub label: Option<String>,
    pub combining: bool,
    pub array: Option<Array>,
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
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyContent {
    Text(String),
    Defined(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LongPress {
    Action(KeyAction),
    Lock,
    Keys(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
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
    PreviousLayout,
    NextInputMethod,
    Layouts,
    Hide,
    Emoji,
}

impl KeyAction {
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "backspace" => Some(Self::Backspace),
            "enter" => Some(Self::Enter),
            "space" => Some(Self::Space),
            "next_layout" => Some(Self::NextLayout),
            "previous_layout" => Some(Self::PreviousLayout),
            "next_input_method" => Some(Self::NextInputMethod),
            "layouts" => Some(Self::Layouts),
            "hide" => Some(Self::Hide),
            "emoji" => Some(Self::Emoji),
            _ => None,
        }
    }

    pub fn label_id(self) -> &'static str {
        match self {
            Self::Backspace => ids::LABEL_BACKSPACE,
            Self::Enter => ids::LABEL_ENTER,
            Self::Space => ids::LABEL_SPACE,
            Self::NextLayout => ids::LABEL_NEXT_LAYOUT,
            Self::PreviousLayout => ids::LABEL_PREVIOUS_LAYOUT,
            Self::NextInputMethod => ids::LABEL_NEXT_INPUT_METHOD,
            Self::Layouts => ids::LABEL_LAYOUTS,
            Self::Hide => ids::LABEL_HIDE,
            Self::Emoji => ids::LABEL_EMOJI,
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
