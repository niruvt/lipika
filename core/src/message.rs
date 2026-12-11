//! Translatable messages: an ID plus named arguments (spec §10).
//!
//! The catalog that renders these IDs arrives in milestone 2; until then the
//! IDs are defined as constants in [`ids`].

/// A translatable message: an ID and its named arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// Message ID in the translation catalog.
    pub id: &'static str,
    /// Named arguments, in the order they were added.
    pub args: Vec<(&'static str, String)>,
}

impl Message {
    /// Creates a message without arguments.
    pub fn new(id: &'static str) -> Self {
        Self {
            id,
            args: Vec::new(),
        }
    }

    /// Adds a named argument.
    pub fn arg(mut self, name: &'static str, value: impl ToString) -> Self {
        self.args.push((name, value.to_string()));
        self
    }

    /// Returns the value of a named argument.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.args
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
    }
}

/// A successfully parsed file and the warnings found while parsing it.
#[derive(Debug, Clone, PartialEq)]
pub struct Parsed<T> {
    /// The parsed model.
    pub value: T,
    /// Warnings; they never prevent loading.
    pub warnings: Vec<Message>,
}

/// Message IDs. Argument names are listed with each ID.
pub mod ids {
    /// File exceeds its size limit. Args: `limit`, `size` (bytes).
    pub const FILE_TOO_LARGE: &str = "config-file-too-large";
    /// File is not valid UTF-8.
    pub const NOT_UTF8: &str = "config-not-utf8";
    /// TOML syntax error. Args: `line`, `column`.
    pub const TOML_SYNTAX: &str = "config-toml-syntax";
    /// `format_version` is missing.
    pub const FORMAT_VERSION_MISSING: &str = "config-format-version-missing";
    /// `format_version` is not supported. Args: `version`.
    pub const FORMAT_VERSION_UNSUPPORTED: &str = "config-format-version-unsupported";
    /// Unknown field. Args: `path`.
    pub const UNKNOWN_FIELD: &str = "config-unknown-field";
    /// Required field is missing. Args: `path`.
    pub const MISSING_FIELD: &str = "config-missing-field";
    /// Value has the wrong type. Args: `path`, `expected`.
    pub const INVALID_TYPE: &str = "config-invalid-type";
    /// Value is not allowed (invalid enum value, empty text, …). Args: `path`, `value`.
    pub const INVALID_VALUE: &str = "config-invalid-value";
    /// Number outside its range. Args: `path`, `value`, `min`, `max`.
    pub const OUT_OF_RANGE: &str = "config-out-of-range";

    /// `@id` without a `[key.id]` table. Args: `path`, `key`.
    pub const LAYOUT_UNDEFINED_KEY: &str = "layout-undefined-key";
    /// Reference to a screen that does not exist. Args: `path`, `screen`.
    pub const LAYOUT_UNDEFINED_SCREEN: &str = "layout-undefined-screen";
    /// Reference to a chakra template that does not exist. Args: `path`, `chakra`.
    pub const LAYOUT_UNDEFINED_CHAKRA: &str = "layout-undefined-chakra";
    /// Ring length differs from `directions`. Args: `path`, `expected`, `actual`.
    pub const LAYOUT_RING_LENGTH: &str = "layout-ring-length";
    /// Row without keys. Args: `path`.
    pub const LAYOUT_EMPTY_ROW: &str = "layout-empty-row";
    /// Screen without rows. Args: `path`.
    pub const LAYOUT_EMPTY_SCREEN: &str = "layout-empty-screen";

    /// Warning: physical direction halfway between two slots; the clockwise
    /// slot is used. Args: `chakra`, `direction`, `slot`.
    pub const LAYOUT_DIRECTION_TIE: &str = "layout-direction-tie";
    /// Warning: IPA entry for text the layout cannot produce. Args: `text`.
    pub const LAYOUT_IPA_ABSENT_TEXT: &str = "layout-ipa-absent-text";
    /// Warning: total key width of a row is very large. Args: `path`, `width`, `max`.
    pub const LAYOUT_ROW_TOO_WIDE: &str = "layout-row-too-wide";
}
