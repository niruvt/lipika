use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use toml::{Table, Value};

use crate::config::*;
use crate::limits::SETTINGS_FILE_MAX_BYTES;
use crate::message::{Message, Parsed};

pub const FORMAT_VERSION: i64 = 1;

pub const CHORD_WINDOW_MS: RangeInclusive<u32> = 20..=150;

pub const DEAD_ZONE: RangeInclusive<f64> = 0.0..=0.9;

pub const HYSTERESIS: RangeInclusive<f64> = 0.0..=0.5;

pub const LONG_PRESS_MS: RangeInclusive<u32> = 200..=1500;

pub const BACKSPACE_QUICK_MS: RangeInclusive<u32> = 100..=1000;

const TOP_FIELDS: &[&str] = &["format_version", "global", "layout"];
const GLOBAL_FIELDS: &[&str] = &[
    "ui_locales",
    "layout_order",
    "enabled",
    "long_press_ms",
    "backspace_quick_ms",
    "incognito",
    "chord_window_ms",
    "dead_zone",
    "hysteresis",
    "backspace_repeat_escalation",
    "emoji",
];
const LAYOUT_FIELDS: &[&str] = &["learning", "suggestions", "swipe", "backspace"];

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    pub global: GlobalSettings,
    pub layouts: BTreeMap<String, LayoutSettings>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GlobalSettings {
    pub ui_locales: Vec<String>,
    pub layout_order: Vec<String>,
    pub enabled: Option<Vec<String>>,
    pub long_press_ms: u32,
    pub backspace_quick_ms: u32,
    pub incognito: bool,
    pub chord_window_ms: u32,
    pub dead_zone: f64,
    pub hysteresis: f64,
    pub backspace_repeat_escalation: bool,
    pub emoji: Option<bool>,
}

impl Default for GlobalSettings {
    fn default() -> Self {
        Self {
            ui_locales: Vec::new(),
            layout_order: Vec::new(),
            enabled: None,
            long_press_ms: 400,
            backspace_quick_ms: 300,
            incognito: false,
            chord_window_ms: 50,
            dead_zone: 0.25,
            hysteresis: 0.10,
            backspace_repeat_escalation: false,
            emoji: None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayoutSettings {
    pub learning: bool,
    pub suggestions: bool,
    pub swipe: bool,
    pub backspace: Option<BackspaceMode>,
}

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
    pub fn name(self) -> &'static str {
        match self {
            Self::Grapheme => "grapheme",
            Self::CodePoint => "code_point",
            Self::Word => "word",
            Self::Akshara => "akshara",
            Self::Peel => "peel",
            Self::LastInput => "last_input",
        }
    }

    pub(crate) fn named(name: &str) -> Option<Self> {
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
        g.ui_locales = strings(list, "global.ui_locales", d);
    }
    if let Some(list) = opt_array(t, "layout_order", b, d) {
        g.layout_order = strings(list, "global.layout_order", d);
    }
    if let Some(list) = opt_array(t, "enabled", b, d) {
        g.enabled = Some(strings(list, "global.enabled", d));
    }
    if let Some(v) = millis_in(t, "long_press_ms", d, LONG_PRESS_MS) {
        g.long_press_ms = v;
    }
    if let Some(v) = millis_in(t, "backspace_quick_ms", d, BACKSPACE_QUICK_MS) {
        g.backspace_quick_ms = v;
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
    g.backspace_repeat_escalation = flag(t, "backspace_repeat_escalation", b, d);
    g.emoji = opt_bool(t, "emoji", b, d);
    g
}

fn layout_settings(t: &Table, b: &str, d: &mut Diag) -> LayoutSettings {
    check_fields(t, b, &[LAYOUT_FIELDS], d);
    LayoutSettings {
        learning: flag(t, "learning", b, d),
        suggestions: flag(t, "suggestions", b, d),
        swipe: flag(t, "swipe", b, d),
        backspace: opt_enum(t, "backspace", b, d, BackspaceMode::named),
    }
}

fn flag(t: &Table, key: &str, b: &str, d: &mut Diag) -> bool {
    opt_bool(t, key, b, d).unwrap_or(false)
}

fn strings(list: &[Value], base: &str, d: &mut Diag) -> Vec<String> {
    let mut out = Vec::new();
    for (i, v) in list.iter().enumerate() {
        let path = index(base, i);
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
