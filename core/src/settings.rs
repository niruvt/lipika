//! User settings file (spec §4): TOML → typed [`Settings`] model.
//!
//! Layouts are shared; settings belong to the user. Every privacy feature is
//! opt-in and off by default.

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use toml::{Table, Value};

use crate::config::*;
use crate::limits::SETTINGS_FILE_MAX_BYTES;
use crate::message::{Message, Parsed};

/// Supported `format_version` of settings files.
pub const FORMAT_VERSION: i64 = 1;

/// Allowed `chord_window_ms`.
pub const CHORD_WINDOW_MS: RangeInclusive<u32> = 20..=150;

/// Allowed `dead_zone`, as a fraction of the chakra radius.
pub const DEAD_ZONE: RangeInclusive<f64> = 0.0..=0.9;

/// Allowed `hysteresis`, as a fraction of the chakra radius.
pub const HYSTERESIS: RangeInclusive<f64> = 0.0..=0.5;

const TOP_FIELDS: &[&str] = &["format_version", "global", "layout"];
const GLOBAL_FIELDS: &[&str] = &[
    "ui_locales",
    "incognito",
    "chord_window_ms",
    "dead_zone",
    "hysteresis",
    "backspace",
    "backspace_repeat_escalation",
];
const LAYOUT_FIELDS: &[&str] = &[
    "learning",
    "suggestions",
    "auto_space",
    "swipe",
    "backspace",
];

/// Parsed user settings.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    /// The `[global]` table.
    pub global: GlobalSettings,
    /// `[layout.<id>]` tables by layout ID.
    pub layouts: BTreeMap<String, LayoutSettings>,
}

/// The `[global]` table.
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalSettings {
    /// Fallback chain for translated messages.
    pub ui_locales: Vec<String>,
    pub incognito: bool,
    pub chord_window_ms: u32,
    /// Fraction of the chakra radius.
    pub dead_zone: f64,
    /// Fraction of the chakra radius (moved chakras).
    pub hysteresis: f64,
    pub backspace: BackspaceMode,
    pub backspace_repeat_escalation: bool,
}

impl Default for GlobalSettings {
    fn default() -> Self {
        Self {
            ui_locales: Vec::new(),
            incognito: false,
            chord_window_ms: 50,
            dead_zone: 0.25,
            hysteresis: 0.10,
            backspace: BackspaceMode::Grapheme,
            backspace_repeat_escalation: false,
        }
    }
}

/// A `[layout.<id>]` table. Everything is opt-in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayoutSettings {
    pub learning: bool,
    pub suggestions: bool,
    pub auto_space: bool,
    /// Ignored when the layout has `swipe_allowed = false`.
    pub swipe: bool,
    /// Per-layout override of the global backspace mode.
    pub backspace: Option<BackspaceMode>,
}

/// Backspace modes (spec §6). `Grapheme` is the Unicode default; the others
/// are user overrides.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BackspaceMode {
    #[default]
    Grapheme,
    CodePoint,
    Word,
    Akshara,
    Peel,
    LastInput,
}

impl BackspaceMode {
    fn named(name: &str) -> Option<Self> {
        match name {
            "grapheme" => Some(Self::Grapheme),
            "code_point" => Some(Self::CodePoint),
            "word" => Some(Self::Word),
            "akshara" => Some(Self::Akshara),
            "peel" => Some(Self::Peel),
            "last_input" => Some(Self::LastInput),
            _ => None,
        }
    }
}

/// Parses and validates a settings file. Absent values take their defaults.
///
/// Returns the settings and their warnings, or every error found.
pub fn parse_settings(bytes: &[u8]) -> Result<Parsed<Settings>, Vec<Message>> {
    let root = open(bytes, SETTINGS_FILE_MAX_BYTES, FORMAT_VERSION)?;
    let mut d = Diag::default();
    check_fields(&root, "", &[TOP_FIELDS], &mut d);
    let mut settings = Settings::default();
    if let Some(t) = opt_table(&root, "global", "", &mut d) {
        settings.global = global(t, &mut d);
    }
    if let Some(t) = opt_table(&root, "layout", "", &mut d) {
        for (id, v) in t {
            let base = join("layout", id);
            match v {
                Value::Table(lt) => {
                    let ls = layout_settings(lt, &base, &mut d);
                    settings.layouts.insert(id.clone(), ls);
                }
                _ => d.error(invalid_type(base, "table")),
            }
        }
    }
    if d.errors.is_empty() {
        Ok(Parsed {
            value: settings,
            warnings: d.warnings,
        })
    } else {
        Err(d.errors)
    }
}

fn global(t: &Table, d: &mut Diag) -> GlobalSettings {
    let b = "global";
    check_fields(t, b, &[GLOBAL_FIELDS], d);
    let mut g = GlobalSettings::default();
    if let Some(list) = opt_array(t, "ui_locales", b, d) {
        g.ui_locales = locales(list, d);
    }
    g.incognito = flag(t, "incognito", b, d);
    if let Some(v) = millis_in(t, "chord_window_ms", d, CHORD_WINDOW_MS) {
        g.chord_window_ms = v;
    }
    if let Some(v) = fraction_in(t, "dead_zone", d, DEAD_ZONE) {
        g.dead_zone = v;
    }
    if let Some(v) = fraction_in(t, "hysteresis", d, HYSTERESIS) {
        g.hysteresis = v;
    }
    if let Some(v) = opt_enum(t, "backspace", b, d, BackspaceMode::named) {
        g.backspace = v;
    }
    g.backspace_repeat_escalation = flag(t, "backspace_repeat_escalation", b, d);
    g
}

fn layout_settings(t: &Table, b: &str, d: &mut Diag) -> LayoutSettings {
    check_fields(t, b, &[LAYOUT_FIELDS], d);
    LayoutSettings {
        learning: flag(t, "learning", b, d),
        suggestions: flag(t, "suggestions", b, d),
        auto_space: flag(t, "auto_space", b, d),
        swipe: flag(t, "swipe", b, d),
        backspace: opt_enum(t, "backspace", b, d, BackspaceMode::named),
    }
}

/// An opt-in switch: absent means off.
fn flag(t: &Table, key: &str, b: &str, d: &mut Diag) -> bool {
    opt_bool(t, key, b, d).unwrap_or(false)
}

fn locales(list: &[Value], d: &mut Diag) -> Vec<String> {
    let mut out = Vec::new();
    for (i, v) in list.iter().enumerate() {
        let path = index("global.ui_locales", i);
        match v {
            Value::String(s) if !s.is_empty() => out.push(s.clone()),
            Value::String(_) => d.error(invalid_value(path, "")),
            _ => d.error(invalid_type(path, "string")),
        }
    }
    out
}

fn millis_in(t: &Table, key: &str, d: &mut Diag, range: RangeInclusive<u32>) -> Option<u32> {
    let v = opt_int(t, key, "global", d)?;
    let ok = u32::try_from(v).ok().filter(|x| range.contains(x));
    if ok.is_none() {
        let path = join("global", key);
        d.error(out_of_range(path, v, range.start(), range.end()));
    }
    ok
}

fn fraction_in(t: &Table, key: &str, d: &mut Diag, range: RangeInclusive<f64>) -> Option<f64> {
    let v = opt_num(t, key, "global", d)?;
    if !range.contains(&v) {
        let path = join("global", key);
        d.error(out_of_range(path, v, range.start(), range.end()));
        return None;
    }
    Some(v)
}
