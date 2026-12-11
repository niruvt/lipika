//! Layout files (spec §3): TOML → typed [`Layout`] model.
//!
//! Attributes are resolved with the precedence `[key.id]` > row > `[defaults]`,
//! and all text is NFC-normalized on load. `label`, `width` and `shade` are
//! hints for the shell: they are type-checked and passed through unchanged.

mod parse;

use std::collections::BTreeMap;

pub use parse::parse_layout;

/// Supported `format_version` of layout files.
pub const FORMAT_VERSION: i64 = 1;

/// Rows whose total key width exceeds this produce a warning.
pub const MAX_ROW_WIDTH: f64 = 12.0;

/// Key width when no level sets one.
pub const DEFAULT_WIDTH: f64 = 1.0;

/// Whether a key is swipeable when no level sets it.
pub const DEFAULT_SWIPEABLE: bool = true;

/// Physical directions, clockwise from north; the index into
/// [`ChakraTemplate::physical`].
pub const COMPASS: [&str; 8] = ["n", "ne", "e", "se", "s", "sw", "w", "nw"];

/// A parsed and validated layout.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    /// Layout ID, e.g. `mr`.
    pub id: String,
    /// Native name.
    pub name: String,
    /// Names per UI locale.
    pub display_names: BTreeMap<String, String>,
    /// ISO 15924 script code.
    pub script: String,
    /// Text direction.
    pub direction: TextDirection,
    /// Whether the layout allows swipe mode.
    pub swipe_allowed: bool,
    /// Word lists, relative to the layout file; the shell reads the bytes.
    pub word_sources: Vec<WordSource>,
    /// Chakra templates by name.
    pub chakras: BTreeMap<String, ChakraTemplate>,
    /// Chakra-mode arrangement (`screen.*`) by screen name.
    pub screens: BTreeMap<String, Screen>,
    /// Swipe-mode arrangement (`swipe_screen.*`), if the layout defines one.
    pub swipe_screens: Option<BTreeMap<String, Screen>>,
    /// Physical keyboard section.
    pub physical: Option<Physical>,
    /// IPA realizations by output text. Empty when the layout has no `[ipa]`.
    pub ipa: BTreeMap<String, Vec<String>>,
}

/// Text direction of a layout.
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

/// A word list referenced by a layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordSource {
    /// Path relative to the layout file.
    pub file: String,
    /// Format name; readers arrive with the lexicon (milestone 7).
    pub format: String,
    /// What the list provides.
    pub role: WordRole,
}

/// Role of a word source.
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

/// A chakra template: the ring of outputs around a key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChakraTemplate {
    /// Number of directions: 4, 8 or 12.
    pub directions: u8,
    /// Ring contents, clockwise from north.
    pub ring: Vec<String>,
    /// Ring slot for each physical direction, indexed like [`COMPASS`].
    /// Unmapped directions use the nearest angle; ties go clockwise.
    pub physical: [u8; 8],
}

/// A screen: rows of keys.
#[derive(Debug, Clone, PartialEq)]
pub struct Screen {
    pub rows: Vec<Row>,
}

/// A row of keys.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub keys: Vec<Key>,
}

/// A key with all attributes resolved.
#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    /// What the row entry was.
    pub content: KeyContent,
    /// Label hint; `None` means the shell's default label.
    pub label: Option<String>,
    /// Chakra template name; `None` means no chakra.
    pub chakra: Option<String>,
    /// Shade hint.
    pub shade: Option<String>,
    /// Whether the key takes part in swipe paths.
    pub swipeable: bool,
    /// Width hint.
    pub width: f64,
    /// Screen opened by the key.
    pub opens: Option<Opens>,
    /// Action performed by the key.
    pub action: Option<KeyAction>,
}

/// A row entry: literal text or a reference to a `[key.id]` table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyContent {
    /// A key that types this text.
    Text(String),
    /// A key defined by `[key.<id>]`, referenced as `@<id>`.
    Defined(String),
}

/// A screen switch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opens {
    /// Target screen name.
    pub screen: String,
    /// When to return to the previous screen.
    pub return_mode: ScreenReturn,
}

/// When an opened screen returns to the previous one.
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

/// Key actions.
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
}

/// The `[physical]` section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Physical {
    /// Where characters come from.
    pub source: PhysicalSource,
    /// W3C UI Events `code` name → text.
    pub map: BTreeMap<String, String>,
}

/// Source of characters for the physical keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalSource {
    /// Characters from the OS keyboard layout.
    Os,
    /// Characters from `map`.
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
