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
    pub const LAYOUT_UNDEFINED_ARRAY: &str = "layout-undefined-array";
    pub const LAYOUT_ARRAY_LENGTH: &str = "layout-array-length";
    pub const LAYOUT_DUPLICATE_KEY: &str = "layout-duplicate-key";
    pub const LAYOUT_EMPTY_SCREEN: &str = "layout-empty-screen";
    pub const LAYOUT_ARRAY_ALL_EMPTY: &str = "layout-array-all-empty";
    pub const LAYOUT_MAP_UNKNOWN_KEY: &str = "layout-map-unknown-key";
    pub const LAYOUT_UNDEFINED_GROUP: &str = "layout-undefined-group";
    pub const LAYOUT_SCREEN_BOTH: &str = "layout-screen-both";
    pub const LAYOUT_GENERATE_NEEDS_CHANGE: &str = "layout-generate-needs-change";
    pub const LAYOUT_LOCK_WITHOUT_OPENS: &str = "layout-lock-without-opens";
    pub const LAYOUT_PREVIEW_REDUNDANT: &str = "layout-preview-redundant";
    pub const LAYOUT_LOCK_NOT_ON_SCREEN: &str = "layout-lock-not-on-screen";
    pub const LAYOUT_BACKSPACE_UNAVAILABLE: &str = "layout-backspace-unavailable";
    pub const LAYOUT_IPA_ABSENT_TEXT: &str = "layout-ipa-absent-text";
    pub const LAYOUT_COVERAGE_MISSING: &str = "layout-coverage-missing";
    pub const LAYOUT_INFLECTION_DUPLICATE: &str = "layout-inflection-duplicate";
    pub const LAYOUT_INFLECTION_ENDINGS: &str = "layout-inflection-endings";

    pub const I18N_INVALID_LOCALE: &str = "i18n-invalid-locale";
    pub const I18N_CATALOG_SYNTAX: &str = "i18n-catalog-syntax";
    pub const SPEECH_SOURCE_SYNTAX: &str = "speech-source-syntax";
    pub const WORD_SOURCE_SYNTAX: &str = "word-source-syntax";
    pub const WORD_SOURCE_GZIP: &str = "word-source-gzip";
    pub const AFFIX_SYNTAX: &str = "affix-syntax";
    pub const WORD_SOURCE_UNKNOWN_LAYOUT: &str = "word-source-unknown-layout";
    pub const LEXICON_CACHE_INVALID: &str = "lexicon-cache-invalid";
    pub const LEXICON_CACHE_VERSION: &str = "lexicon-cache-version";
    pub const LAYOUT_UNKNOWN_CONVERSION_ENGINE: &str = "layout-unknown-conversion-engine";
    pub const CONVERSION_SOURCE_SYNTAX: &str = "conversion-source-syntax";
    pub const CONVERSION_NOT_DECLARED: &str = "conversion-not-declared";
    pub const EMOJI_DATA_SYNTAX: &str = "emoji-data-syntax";
    pub const USER_DATA_INVALID: &str = "user-data-invalid";
    pub const USER_DATA_DECRYPT: &str = "user-data-decrypt";
    pub const EMOJI_NAMES_SYNTAX: &str = "emoji-names-syntax";
    pub const FFI_NULL_ARGUMENT: &str = "ffi-null-argument";
    pub const FFI_INVALID_ARGUMENT: &str = "ffi-invalid-argument";
    pub const FFI_NO_ENGINE: &str = "ffi-no-engine";
    pub const FFI_PANIC: &str = "ffi-panic";

    pub const MASTER_DUPLICATE_LAYOUT: &str = "master-duplicate-layout";
    pub const PACK_UNTRUSTED_KEY: &str = "pack-untrusted-key";
    pub const PACK_BAD_SIGNATURE: &str = "pack-bad-signature";
    pub const PACK_FILE_MISSING: &str = "pack-file-missing";
    pub const PACK_FILE_EXTRA: &str = "pack-file-extra";
    pub const PACK_HASH_MISMATCH: &str = "pack-hash-mismatch";
    pub const PACK_FORMAT_NEWER: &str = "pack-format-newer";
    pub const PACK_PLACEMENT_INVALID: &str = "pack-placement-invalid";
    pub const SETTINGS_UNKNOWN_LAYOUT: &str = "settings-unknown-layout";
    pub const SETTINGS_NO_LAYOUT_ENABLED: &str = "settings-no-layout-enabled";
    pub const SETTINGS_BACKSPACE_UNAVAILABLE: &str = "settings-backspace-unavailable";

    pub const LABEL_BACKSPACE: &str = "label-backspace";
    pub const LABEL_ENTER: &str = "label-enter";
    pub const LABEL_SPACE: &str = "label-space";
    pub const LABEL_NEXT_LAYOUT: &str = "label-next-layout";
    pub const LABEL_PREVIOUS_LAYOUT: &str = "label-previous-layout";
    pub const LABEL_NEXT_INPUT_METHOD: &str = "label-next-input-method";
    pub const LABEL_LAYOUTS: &str = "label-layouts";
    pub const LABEL_HIDE: &str = "label-hide";
    pub const LABEL_EMOJI: &str = "label-emoji";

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
        LAYOUT_UNDEFINED_ARRAY,
        LAYOUT_ARRAY_LENGTH,
        LAYOUT_DUPLICATE_KEY,
        LAYOUT_EMPTY_SCREEN,
        LAYOUT_ARRAY_ALL_EMPTY,
        LAYOUT_MAP_UNKNOWN_KEY,
        LAYOUT_UNDEFINED_GROUP,
        LAYOUT_SCREEN_BOTH,
        LAYOUT_GENERATE_NEEDS_CHANGE,
        LAYOUT_LOCK_WITHOUT_OPENS,
        LAYOUT_PREVIEW_REDUNDANT,
        LAYOUT_LOCK_NOT_ON_SCREEN,
        LAYOUT_BACKSPACE_UNAVAILABLE,
        LAYOUT_IPA_ABSENT_TEXT,
        LAYOUT_COVERAGE_MISSING,
        LAYOUT_INFLECTION_DUPLICATE,
        LAYOUT_INFLECTION_ENDINGS,
        I18N_INVALID_LOCALE,
        I18N_CATALOG_SYNTAX,
        SPEECH_SOURCE_SYNTAX,
        WORD_SOURCE_SYNTAX,
        WORD_SOURCE_GZIP,
        AFFIX_SYNTAX,
        WORD_SOURCE_UNKNOWN_LAYOUT,
        LEXICON_CACHE_INVALID,
        LEXICON_CACHE_VERSION,
        LAYOUT_UNKNOWN_CONVERSION_ENGINE,
        CONVERSION_SOURCE_SYNTAX,
        CONVERSION_NOT_DECLARED,
        EMOJI_DATA_SYNTAX,
        USER_DATA_INVALID,
        USER_DATA_DECRYPT,
        EMOJI_NAMES_SYNTAX,
        FFI_NULL_ARGUMENT,
        FFI_INVALID_ARGUMENT,
        FFI_NO_ENGINE,
        FFI_PANIC,
        MASTER_DUPLICATE_LAYOUT,
        PACK_UNTRUSTED_KEY,
        PACK_BAD_SIGNATURE,
        PACK_FILE_MISSING,
        PACK_FILE_EXTRA,
        PACK_HASH_MISMATCH,
        PACK_FORMAT_NEWER,
        PACK_PLACEMENT_INVALID,
        SETTINGS_UNKNOWN_LAYOUT,
        SETTINGS_NO_LAYOUT_ENABLED,
        SETTINGS_BACKSPACE_UNAVAILABLE,
        LABEL_BACKSPACE,
        LABEL_ENTER,
        LABEL_SPACE,
        LABEL_NEXT_LAYOUT,
        LABEL_PREVIOUS_LAYOUT,
        LABEL_NEXT_INPUT_METHOD,
        LABEL_LAYOUTS,
        LABEL_HIDE,
        LABEL_EMOJI,
    ];
}
