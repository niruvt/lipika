#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub id: &'static str,
    pub args: Vec<(&'static str, String)>,
}

impl Message {
    pub fn new(id: &'static str) -> Self {
        Self {
            id,
            args: Vec::new(),
        }
    }

    pub fn arg(mut self, name: &'static str, value: impl ToString) -> Self {
        self.args.push((name, value.to_string()));
        self
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.args
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Parsed<T> {
    pub value: T,
    pub warnings: Vec<Message>,
}

pub mod ids {
    pub const FILE_TOO_LARGE: &str = "config-file-too-large";
    pub const NOT_UTF8: &str = "config-not-utf8";
    pub const TOML_SYNTAX: &str = "config-toml-syntax";
    pub const FORMAT_VERSION_MISSING: &str = "config-format-version-missing";
    pub const FORMAT_VERSION_UNSUPPORTED: &str = "config-format-version-unsupported";
    pub const UNKNOWN_FIELD: &str = "config-unknown-field";
    pub const MISSING_FIELD: &str = "config-missing-field";
    pub const INVALID_TYPE: &str = "config-invalid-type";
    pub const INVALID_VALUE: &str = "config-invalid-value";
    pub const OUT_OF_RANGE: &str = "config-out-of-range";

    pub const LAYOUT_UNDEFINED_KEY: &str = "layout-undefined-key";
    pub const LAYOUT_UNDEFINED_SCREEN: &str = "layout-undefined-screen";
    pub const LAYOUT_UNDEFINED_CHAKRA: &str = "layout-undefined-chakra";
    pub const LAYOUT_RING_LENGTH: &str = "layout-ring-length";
    pub const LAYOUT_EMPTY_ROW: &str = "layout-empty-row";
    pub const LAYOUT_EMPTY_SCREEN: &str = "layout-empty-screen";
    pub const LAYOUT_RING_ALL_EMPTY: &str = "layout-ring-all-empty";

    pub const LAYOUT_DIRECTION_TIE: &str = "layout-direction-tie";
    pub const LAYOUT_IPA_ABSENT_TEXT: &str = "layout-ipa-absent-text";

    pub const I18N_INVALID_LOCALE: &str = "i18n-invalid-locale";
    pub const I18N_CATALOG_SYNTAX: &str = "i18n-catalog-syntax";

    pub const LABEL_BACKSPACE: &str = "label-backspace";
    pub const LABEL_ENTER: &str = "label-enter";
    pub const LABEL_SPACE: &str = "label-space";
    pub const LABEL_NEXT_LAYOUT: &str = "label-next-layout";
    pub const LABEL_NEXT_INPUT_METHOD: &str = "label-next-input-method";
    pub const LABEL_HIDE: &str = "label-hide";

    pub const ALL: &[&str] = &[
        FILE_TOO_LARGE,
        NOT_UTF8,
        TOML_SYNTAX,
        FORMAT_VERSION_MISSING,
        FORMAT_VERSION_UNSUPPORTED,
        UNKNOWN_FIELD,
        MISSING_FIELD,
        INVALID_TYPE,
        INVALID_VALUE,
        OUT_OF_RANGE,
        LAYOUT_UNDEFINED_KEY,
        LAYOUT_UNDEFINED_SCREEN,
        LAYOUT_UNDEFINED_CHAKRA,
        LAYOUT_RING_LENGTH,
        LAYOUT_EMPTY_ROW,
        LAYOUT_EMPTY_SCREEN,
        LAYOUT_RING_ALL_EMPTY,
        LAYOUT_DIRECTION_TIE,
        LAYOUT_IPA_ABSENT_TEXT,
        I18N_INVALID_LOCALE,
        I18N_CATALOG_SYNTAX,
        LABEL_BACKSPACE,
        LABEL_ENTER,
        LABEL_SPACE,
        LABEL_NEXT_LAYOUT,
        LABEL_NEXT_INPUT_METHOD,
        LABEL_HIDE,
    ];
}
