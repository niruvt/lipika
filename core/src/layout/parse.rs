use std::collections::{BTreeMap, BTreeSet};

use toml::{Table, Value};

use super::*;

use crate::config::*;
use crate::limits::LAYOUT_FILE_MAX_BYTES;
use crate::settings::BackspaceMode;
use crate::text::{self, nfc, CaseTransform};

use crate::message::ids;

use icu_locale::exemplar_chars::ExemplarCharacters;
use icu_locale_core::{LanguageIdentifier, Locale};

use crate::message::{Message, Parsed};

const TOP_FIELDS: &[&str] = &[
    "format_version",
    "version",
    "layout",
    "defaults",
    "array",
    "key",
    "screen",
    "swipe_screen",
    "physical",
    "groups",
    "preview",
    "speech",
    "ipa",
    "inflection",
];
const INFLECTION_FIELDS: &[&str] = &["affixes", "class"];
const CLASS_FIELDS: &[&str] = &[
    "name",
    "strip",
    "add",
    "condition",
    "endings",
    "starts",
    "attached",
    "applies_to_all",
];
const CONVERSION_FIELDS: &[&str] = &["engine", "sources"];
const CONVERSION_SOURCE_FIELDS: &[&str] = &["file", "format"];
const SHORT_NAME_CLUSTERS: usize = 3;
const LAYOUT_FIELDS: &[&str] = &[
    "id",
    "name",
    "display_names",
    "short_name",
    "script",
    "direction",
    "swipe_allowed",
    "backspace",
    "word_sources",
    "conversion",
    "languages",
];
const WORD_SOURCE_FIELDS: &[&str] = &["file", "format", "role"];
const ATTR_FIELDS: &[&str] = &["array", "swipeable"];
const KEY_EXTRA: &[&str] = &["label", "opens", "action", "mode", "long_press"];
const LONG_PRESS_FIELDS: &[&str] = &["action", "lock", "keys"];
const GENERATE_FIELDS: &[&str] = &[
    "base",
    "keys",
    "prefix",
    "suffix",
    "transform",
    "map",
    "add",
    "others",
    "elements",
    "compose",
];
const PREVIEW_FIELDS: &[&str] = &["starts_after", "keys"];
const OPENS_FIELDS: &[&str] = &["screen", "return"];
const ARRAY_FIELDS: &[&str] = &["elements", "mode"];
const PHYSICAL_FIELDS: &[&str] = &["source", "map"];
const SCREEN_EXTRA: &[&str] = &["keys", "generate"];

pub fn parse_layout(bytes: &[u8]) -> Result<Parsed<Layout>, Vec<Message>> {
    let root = open(bytes, LAYOUT_FILE_MAX_BYTES, FORMAT_VERSION)?;
    let mut p = Parser::default();
    check_fields(&root, "", &[TOP_FIELDS], &mut p.d);
    let header = p.header(&root);
    p.groups(&root);
    let preview = p.preview(&root);
    let inflection = p.inflection(&root);
    let defaults = p.defaults(&root);
    p.arrays(&root);
    let keys = p.keys(&root);
    let main = p.screen_set(&root, "screen", &keys, &defaults);
    if !root.contains_key("screen") {
        p.d.error(with_path(ids::MISSING_FIELD, "screen"));
    }
    let swipe = p.screen_set(&root, "swipe_screen", &keys, &defaults);
    let physical = p.physical(&root);
    let ipa = p.ipa(&root);
    let speech = p.speech(&root);
    p.check_array_refs();
    let sets: Vec<&ScreenSet> = main.iter().chain(swipe.iter()).collect();
    p.check_opens(&keys, &sets);
    p.check_locks(&keys, &sets);
    p.check_ipa(&ipa, &sets, physical.as_ref());
    p.check_coverage(&header.languages, &sets, physical.as_ref());
    let texts = all_texts(&sets, physical.as_ref());
    let grapheme_ok = text::conjuncts_cluster(texts.iter().map(String::as_str));
    let backspace_modes = text::backspace_modes(grapheme_ok);
    if header.backspace == Some(BackspaceMode::Grapheme) && !grapheme_ok {
        let m = with_path(ids::LAYOUT_BACKSPACE_UNAVAILABLE, "layout.backspace");
        p.d.error(m.arg("mode", "grapheme"));
    }
    if !p.d.errors.is_empty() {
        return Err(p.d.errors);
    }
    let mut main = main;
    let mut swipe = swipe;
    for set in main.iter_mut().chain(swipe.iter_mut()) {
        for key in set.screens.values_mut().flat_map(|s| s.keys.iter_mut()) {
            let shown = key.label.as_deref().or_else(|| key.text()).unwrap_or("");
            key.combining = text::starts_with_mark(shown);
        }
    }
    let mut standard_conjuncts: Vec<String> = Vec::new();
    for set in main.iter().chain(swipe.iter()) {
        let written = set
            .screens
            .iter()
            .filter(|(name, _)| set.written.contains(*name));
        for key in written.flat_map(|(_, s)| s.keys.iter()) {
            if let Some(typed) = key.text().map(text::nfc) {
                if text::is_conjunct(&typed) && !standard_conjuncts.contains(&typed) {
                    standard_conjuncts.push(typed);
                }
            }
        }
    }
    let layout = Layout {
        id: header.id,
        name: header.name,
        display_names: header.display_names,
        short_name: header.short_name,
        script: header.script,
        direction: header.direction.unwrap_or(TextDirection::Ltr),
        swipe_allowed: header.swipe_allowed,
        backspace: header.backspace.unwrap_or(backspace_modes[0]),
        backspace_modes,
        word_sources: header.word_sources,
        conversion: header.conversion,
        languages: header.languages,
        speech,
        groups: std::mem::take(&mut p.groups),
        preview,
        arrays: std::mem::take(&mut p.templates),
        screens: main.map(|s| s.screens).unwrap_or_default(),
        swipe_screens: swipe.map(|s| s.screens),
        physical,
        ipa,
        standard_conjuncts,
        inflection,
    };
    Ok(Parsed {
        value: layout,
        warnings: p.d.warnings,
    })
}

#[derive(Debug, Clone)]
enum ArrayAttr {
    Off,
    Template(String),
    Inline(Array),
}

#[derive(Debug, Clone, Default)]
struct Attrs {
    array: Option<ArrayAttr>,
    swipeable: Option<bool>,
}

#[derive(Debug, Clone, Default)]
struct KeyDef {
    attrs: Attrs,
    label: Option<String>,
    opens: Option<Opens>,
    action: Option<KeyAction>,
    mode: Option<ArrayMode>,
    long_press: Option<LongPressDef>,
}

#[derive(Debug, Clone)]
enum LongPressDef {
    Action(KeyAction),
    Lock,
    Keys(Vec<String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Others {
    Keep,
    Drop,
}

impl Others {
    fn named(name: &str) -> Option<Self> {
        match name {
            "keep" => Some(Self::Keep),
            "drop" => Some(Self::Drop),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
struct Generate {
    path: String,
    base: String,
    group: Vec<String>,
    prefix: String,
    suffix: String,
    transform: Option<CaseTransform>,
    map: Vec<(String, MapTarget)>,
    add: Vec<Value>,
    others: Others,
    attrs: Attrs,
    elements: bool,
    compose: bool,
}

impl Generate {
    fn mapped_text(&self, text: &str) -> Option<&str> {
        self.map.iter().find_map(|(from, to)| match to {
            MapTarget::Text(to) if from == text => Some(to.as_str()),
            _ => None,
        })
    }

    fn affixes(&self) -> bool {
        !self.prefix.is_empty() || !self.suffix.is_empty() || self.transform.is_some()
    }

    fn composes(&self, text: &str) -> bool {
        !self.compose || text.chars().count() == 1
    }

    fn element(&self, element: &str) -> String {
        if element.is_empty() {
            return String::new();
        }
        let changed = match self.mapped_text(element) {
            Some(to) => to.to_string(),
            None if self.affixes() => self.change(element),
            None => element.to_string(),
        };
        if self.composes(&changed) {
            changed
        } else {
            String::new()
        }
    }

    fn change(&self, own: &str) -> String {
        let affixed = nfc(&format!("{}{own}{}", self.prefix, self.suffix));
        match self.transform {
            Some(transform) => text::case_transform(&affixed, transform),
            None => affixed,
        }
    }
}

#[derive(Debug, Clone)]
enum MapTarget {
    Text(String),
    Key(String),
}

#[derive(Debug, Default)]
struct Header {
    id: String,
    name: String,
    display_names: BTreeMap<String, String>,
    short_name: String,
    script: String,
    direction: Option<TextDirection>,
    swipe_allowed: bool,
    backspace: Option<BackspaceMode>,
    word_sources: Vec<WordSource>,
    conversion: Option<Conversion>,
    languages: Vec<String>,
}

#[derive(Debug, Default)]
struct ScreenSet {
    screens: BTreeMap<String, Screen>,
    used: BTreeSet<String>,
    written: BTreeSet<String>,
}

#[derive(Debug, Default)]
struct Parser {
    d: Diag,
    array_refs: Vec<(String, String)>,
    templates: BTreeMap<String, Array>,
    groups: BTreeMap<String, Vec<String>>,
}

impl Parser {
    fn header(&mut self, root: &Table) -> Header {
        let mut h = Header::default();
        let Some(t) = require(root, "layout", "", &mut self.d, opt_table) else {
            return h;
        };
        let b = "layout";
        check_fields(t, b, &[LAYOUT_FIELDS], &mut self.d);
        h.id = self.required_text(t, "id", b);
        h.name = self.required_text(t, "name", b);
        h.script = self.required_text(t, "script", b);
        if !h.script.is_empty() && !is_script_code(&h.script) {
            self.d.error(invalid_value(join(b, "script"), &h.script));
        }
        if let Some(names) = opt_table(t, "display_names", b, &mut self.d) {
            let nb = join(b, "display_names");
            h.display_names = self.string_map(names, &nb);
        }
        h.short_name = match opt_str(t, "short_name", b, &mut self.d) {
            Some(short)
                if short.is_empty() || text::cluster_count(&short) > SHORT_NAME_CLUSTERS =>
            {
                self.d.error(invalid_value(join(b, "short_name"), &short));
                String::new()
            }
            Some(short) => nfc(&short),
            None => text::first_cluster(&nfc(&h.name)).to_string(),
        };
        h.direction = opt_enum(t, "direction", b, &mut self.d, TextDirection::named);
        let swipe = opt_bool(t, "swipe_allowed", b, &mut self.d);
        h.swipe_allowed = swipe.unwrap_or(false);
        h.backspace = opt_enum(t, "backspace", b, &mut self.d, BackspaceMode::named);
        if let Some(list) = opt_array(t, "languages", b, &mut self.d) {
            let lb = join(b, "languages");
            for (i, tag) in self.strings(list, &lb).into_iter().enumerate() {
                if tag.parse::<LanguageIdentifier>().is_err() {
                    self.d.error(invalid_value(index(&lb, i), &tag));
                    continue;
                }
                h.languages.push(tag);
            }
        }
        if let Some(list) = opt_array(t, "word_sources", b, &mut self.d) {
            let lb = join(b, "word_sources");
            for (i, v) in list.iter().enumerate() {
                if let Some(ws) = self.word_source(v, &index(&lb, i)) {
                    h.word_sources.push(ws);
                }
            }
        }
        if let Some(c) = opt_table(t, "conversion", b, &mut self.d) {
            h.conversion = self.conversion(c, &join(b, "conversion"));
        }
        h
    }

    fn conversion(&mut self, t: &Table, base: &str) -> Option<Conversion> {
        check_fields(t, base, &[CONVERSION_FIELDS], &mut self.d);
        let name = require(t, "engine", base, &mut self.d, opt_str)?;
        let Some(engine) = ConversionEngine::named(&name) else {
            let m = Message::new(ids::LAYOUT_UNKNOWN_CONVERSION_ENGINE).arg("engine", name);
            self.d.error(m);
            return None;
        };
        let mut sources = Vec::new();
        if let Some(list) = opt_array(t, "sources", base, &mut self.d) {
            let lb = join(base, "sources");
            for (i, v) in list.iter().enumerate() {
                let sb = index(&lb, i);
                let Value::Table(st) = v else {
                    self.d.error(invalid_type(sb, "table"));
                    continue;
                };
                check_fields(st, &sb, &[CONVERSION_SOURCE_FIELDS], &mut self.d);
                let file = self.required_text(st, "file", &sb);
                let format = require_enum(st, "format", &sb, &mut self.d, ConversionFormat::named);
                if let Some(format) = format {
                    sources.push(ConversionSource { file, format });
                }
            }
        }
        Some(Conversion { engine, sources })
    }

    fn required_text(&mut self, t: &Table, key: &str, base: &str) -> String {
        let Some(s) = require(t, key, base, &mut self.d, opt_str) else {
            return String::new();
        };
        if s.is_empty() {
            self.d.error(invalid_value(join(base, key), ""));
        }
        nfc(&s)
    }

    fn string_map(&mut self, t: &Table, base: &str) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        for (k, v) in t {
            match v {
                Value::String(s) => {
                    out.insert(k.clone(), nfc(s));
                }
                _ => self.d.error(invalid_type(join(base, k), "string")),
            }
        }
        out
    }

    fn strings(&mut self, list: &[Value], base: &str) -> Vec<String> {
        let mut out = Vec::new();
        for (i, v) in list.iter().enumerate() {
            match v {
                Value::String(s) => out.push(s.clone()),
                _ => self.d.error(invalid_type(index(base, i), "string")),
            }
        }
        out
    }

    fn word_source(&mut self, v: &Value, base: &str) -> Option<WordSource> {
        let Value::Table(t) = v else {
            self.d.error(invalid_type(base.to_string(), "table"));
            return None;
        };
        check_fields(t, base, &[WORD_SOURCE_FIELDS], &mut self.d);
        let file = self.required_text(t, "file", base);
        let format = require_enum(t, "format", base, &mut self.d, WordFormat::named);
        let role = require_enum(t, "role", base, &mut self.d, WordRole::named);
        let ws = WordSource {
            file,
            format: format?,
            role: role?,
        };
        Some(ws)
    }

    fn defaults(&mut self, root: &Table) -> Attrs {
        let Some(t) = opt_table(root, "defaults", "", &mut self.d) else {
            return Attrs::default();
        };
        check_fields(t, "defaults", &[ATTR_FIELDS], &mut self.d);
        self.attrs(t, "defaults", false)
    }

    fn attrs(&mut self, t: &Table, base: &str, inline_allowed: bool) -> Attrs {
        let path = join(base, "array");
        let array = match t.get("array") {
            None => None,
            Some(Value::Boolean(false)) => Some(ArrayAttr::Off),
            Some(Value::String(name)) => {
                self.array_refs.push((path, name.clone()));
                Some(ArrayAttr::Template(name.clone()))
            }
            Some(Value::Table(at)) if inline_allowed => {
                self.array(at, &path).map(ArrayAttr::Inline)
            }
            Some(Value::Array(list)) if inline_allowed => {
                let elements = self.elements(list, &path);
                Some(ArrayAttr::Inline(Array {
                    mode: ArrayMode::Replace,
                    elements,
                }))
            }
            Some(Value::Boolean(true)) => {
                self.d.error(invalid_value(path, "true"));
                None
            }
            Some(_) => {
                let expected = if inline_allowed {
                    "string-table-array-or-false"
                } else {
                    "string-or-false"
                };
                self.d.error(invalid_type(path, expected));
                None
            }
        };
        Attrs {
            array,
            swipeable: opt_bool(t, "swipeable", base, &mut self.d),
        }
    }

    fn groups(&mut self, root: &Table) {
        let Some(t) = opt_table(root, "groups", "", &mut self.d) else {
            return;
        };
        for (name, v) in t {
            let path = join("groups", name);
            let Value::Array(list) = v else {
                self.d.error(invalid_type(path, "array"));
                continue;
            };
            let members = self.strings(list, &path);
            let members = members.iter().map(String::as_str).map(nfc).collect();
            self.groups.insert(name.clone(), members);
        }
    }

    fn group_expr(&mut self, expr: &str, path: &str) -> Option<Vec<String>> {
        let mut result: Vec<String> = Vec::new();
        let mut valid = true;
        let mut add = true;
        let mut rest = expr;
        loop {
            let end = rest.find(['+', '-']).unwrap_or(rest.len());
            let term = rest[..end].trim();
            let members = term.strip_prefix('$').and_then(|n| self.groups.get(n));
            match members.cloned() {
                Some(members) if add => {
                    for member in members {
                        if !result.contains(&member) {
                            result.push(member);
                        }
                    }
                }
                Some(members) => result.retain(|m| !members.contains(m)),
                None => {
                    let m = with_path(ids::LAYOUT_UNDEFINED_GROUP, path);
                    self.d.error(m.arg("group", term));
                    valid = false;
                }
            }
            if end == rest.len() {
                break;
            }
            add = rest[end..].starts_with('+');
            rest = &rest[end + 1..];
        }
        valid.then_some(result)
    }

    fn preview(&mut self, root: &Table) -> Option<Preview> {
        let t = opt_table(root, "preview", "", &mut self.d)?;
        let base = "preview";
        check_fields(t, base, &[PREVIEW_FIELDS], &mut self.d);
        let starts = require(t, "starts_after", base, &mut self.d, opt_array);
        let starts_path = join(base, "starts_after");
        let starts_after: Vec<String> = match starts {
            Some(list) => self.strings(list, &starts_path),
            None => Vec::new(),
        };
        let starts_after: Vec<String> = starts_after.iter().map(String::as_str).map(nfc).collect();
        let empty = starts_after.is_empty() || starts_after.iter().any(String::is_empty);
        if starts.is_some() && empty {
            self.d.error(invalid_value(starts_path.clone(), ""));
        }
        for (i, trigger) in starts_after.iter().enumerate() {
            let other = starts_after
                .iter()
                .enumerate()
                .find(|(j, o)| *j != i && !o.is_empty() && trigger.ends_with(o.as_str()));
            if let Some((_, other)) = other {
                let m = with_path(ids::LAYOUT_PREVIEW_REDUNDANT, &index(&starts_path, i));
                self.d.error(m.arg("trigger", trigger).arg("other", other));
            }
        }
        let expr = require(t, "keys", base, &mut self.d, opt_str)?;
        let keys = self.group_expr(&expr, &join(base, "keys"))?;
        Some(Preview { starts_after, keys })
    }

    fn inflection(&mut self, root: &Table) -> Inflection {
        let Some(t) = opt_table(root, "inflection", "", &mut self.d) else {
            return Inflection::default();
        };
        let base = "inflection";
        check_fields(t, base, &[INFLECTION_FIELDS], &mut self.d);
        let affixes = opt_str(t, "affixes", base, &mut self.d);
        let mut classes: Vec<InflectionClass> = Vec::new();
        let list_base = join(base, "class");
        for (i, v) in opt_array(t, "class", base, &mut self.d)
            .map(Vec::as_slice)
            .unwrap_or(&[])
            .iter()
            .enumerate()
        {
            let cb = index(&list_base, i);
            let Value::Table(ct) = v else {
                self.d.error(invalid_type(cb, "table"));
                continue;
            };
            if let Some(class) = self.inflection_class(ct, &cb) {
                if classes.iter().any(|c| c.name == class.name) {
                    let m =
                        with_path(ids::LAYOUT_INFLECTION_DUPLICATE, &cb).arg("name", &class.name);
                    self.d.error(m);
                } else {
                    classes.push(class);
                }
            }
        }
        Inflection { affixes, classes }
    }

    fn inflection_class(&mut self, t: &Table, base: &str) -> Option<InflectionClass> {
        check_fields(t, base, &[CLASS_FIELDS], &mut self.d);
        let name = require(t, "name", base, &mut self.d, opt_str)?;
        let text =
            |p: &mut Self, key: &str| nfc(&opt_str(t, key, base, &mut p.d).unwrap_or_default());
        let strip = text(self, "strip");
        let add = text(self, "add");
        let list = |p: &mut Self, key: &str| -> Option<Vec<String>> {
            let values = opt_array(t, key, base, &mut p.d)?;
            let path = join(base, key);
            let out: Vec<String> = p.strings(values, &path).iter().map(|s| nfc(s)).collect();
            if out.iter().any(String::is_empty) {
                p.d.error(invalid_value(path, ""));
            }
            Some(out)
        };
        let condition = list(self, "condition").unwrap_or_default();
        let endings = list(self, "endings");
        let starts = list(self, "starts");
        let (endings, starts) = match (endings, starts) {
            (Some(e), None) if !e.is_empty() => (e, Vec::new()),
            (None, Some(s)) if !s.is_empty() => (Vec::new(), s),
            _ => {
                self.d
                    .error(with_path(ids::LAYOUT_INFLECTION_ENDINGS, base));
                return None;
            }
        };
        Some(InflectionClass {
            name,
            strip,
            add,
            condition,
            endings,
            starts,
            attached: opt_bool(t, "attached", base, &mut self.d).unwrap_or(true),
            applies_to_all: opt_bool(t, "applies_to_all", base, &mut self.d).unwrap_or(false),
        })
    }

    fn arrays(&mut self, root: &Table) {
        let Some(t) = opt_table(root, "array", "", &mut self.d) else {
            return;
        };
        for (name, v) in t {
            let base = join("array", name);
            let Value::Table(at) = v else {
                self.d.error(invalid_type(base, "table"));
                continue;
            };
            if let Some(array) = self.array(at, &base) {
                self.templates.insert(name.clone(), array);
            }
        }
    }

    fn array(&mut self, t: &Table, base: &str) -> Option<Array> {
        check_fields(t, base, &[ARRAY_FIELDS], &mut self.d);
        let mode = opt_enum(t, "mode", base, &mut self.d, ArrayMode::named);
        let list = require(t, "elements", base, &mut self.d, opt_array)?;
        let elements = self.elements(list, &join(base, "elements"));
        Some(Array {
            mode: mode.unwrap_or(ArrayMode::Replace),
            elements,
        })
    }

    fn elements(&mut self, list: &[Value], path: &str) -> Vec<String> {
        let mut elements = Vec::new();
        for (i, v) in list.iter().enumerate() {
            match v {
                Value::String(s) => elements.push(nfc(s)),
                _ => {
                    self.d.error(invalid_type(index(path, i), "string"));
                    elements.push(String::new());
                }
            }
        }
        let n = elements.len();
        if !(MIN_ELEMENTS..=MAX_ELEMENTS).contains(&n) {
            let m = with_path(ids::LAYOUT_ARRAY_LENGTH, path)
                .arg("actual", n)
                .arg("min", MIN_ELEMENTS)
                .arg("max", MAX_ELEMENTS);
            self.d.error(m);
        } else if elements.iter().all(String::is_empty) {
            self.d.error(with_path(ids::LAYOUT_ARRAY_ALL_EMPTY, path));
        }
        elements
    }

    fn keys(&mut self, root: &Table) -> BTreeMap<String, KeyDef> {
        let mut out = BTreeMap::new();
        let Some(t) = opt_table(root, "key", "", &mut self.d) else {
            return out;
        };
        for (id, v) in t {
            let base = join("key", id);
            let Value::Table(kt) = v else {
                self.d.error(invalid_type(base, "table"));
                continue;
            };
            let def = self.key_def(kt, &base);
            out.insert(id.clone(), def);
        }
        out
    }

    fn key_def(&mut self, t: &Table, base: &str) -> KeyDef {
        check_fields(t, base, &[ATTR_FIELDS, KEY_EXTRA], &mut self.d);
        let label = opt_str(t, "label", base, &mut self.d);
        let def = KeyDef {
            attrs: self.attrs(t, base, true),
            label: label.map(|s| nfc(&s)),
            opens: self.opens(t, base),
            action: opt_enum(t, "action", base, &mut self.d, KeyAction::named),
            mode: opt_enum(t, "mode", base, &mut self.d, ArrayMode::named),
            long_press: self.long_press(t, base),
        };
        if matches!(def.long_press, Some(LongPressDef::Lock)) && def.opens.is_none() {
            let path = join(base, "long_press");
            self.d
                .error(with_path(ids::LAYOUT_LOCK_WITHOUT_OPENS, &path));
        }
        def
    }

    fn long_press(&mut self, t: &Table, base: &str) -> Option<LongPressDef> {
        let lt = opt_table(t, "long_press", base, &mut self.d)?;
        let lb = join(base, "long_press");
        check_fields(lt, &lb, &[LONG_PRESS_FIELDS], &mut self.d);
        if lt.len() != 1 {
            self.d.error(invalid_value(lb, ""));
            return None;
        }
        if let Some(action) = opt_enum(lt, "action", &lb, &mut self.d, KeyAction::named) {
            return Some(LongPressDef::Action(action));
        }
        if let Some(lock) = opt_bool(lt, "lock", &lb, &mut self.d) {
            if !lock {
                self.d.error(invalid_value(join(&lb, "lock"), "false"));
                return None;
            }
            return Some(LongPressDef::Lock);
        }
        let list = opt_array(lt, "keys", &lb, &mut self.d)?;
        let keys = self.strings(list, &join(&lb, "keys"));
        if keys.is_empty() || keys.iter().any(String::is_empty) {
            self.d.error(invalid_value(join(&lb, "keys"), ""));
            return None;
        }
        Some(LongPressDef::Keys(keys))
    }

    fn opens(&mut self, t: &Table, base: &str) -> Option<Opens> {
        let ot = opt_table(t, "opens", base, &mut self.d)?;
        let ob = join(base, "opens");
        check_fields(ot, &ob, &[OPENS_FIELDS], &mut self.d);
        let screen = require(ot, "screen", &ob, &mut self.d, opt_str);
        let ret = opt_enum(ot, "return", &ob, &mut self.d, ScreenReturn::named);
        if ot.contains_key("return") && ret.is_none() {
            return None;
        }
        let o = Opens {
            screen: screen?,
            return_mode: ret.unwrap_or(ScreenReturn::AfterOne),
        };
        Some(o)
    }

    fn screen_set(
        &mut self,
        root: &Table,
        field: &str,
        keys: &BTreeMap<String, KeyDef>,
        defaults: &Attrs,
    ) -> Option<ScreenSet> {
        let t = opt_table(root, field, "", &mut self.d)?;
        let mut set = ScreenSet::default();
        let mut pending = Vec::new();
        for (name, v) in t {
            let base = join(field, name);
            let Value::Table(st) = v else {
                self.d.error(invalid_type(base, "table"));
                continue;
            };
            check_fields(st, &base, &[ATTR_FIELDS, SCREEN_EXTRA], &mut self.d);
            let attrs = self.attrs(st, &base, false);
            if let Some(gt) = opt_table(st, "generate", &base, &mut self.d) {
                if st.contains_key("keys") {
                    self.d.error(with_path(ids::LAYOUT_SCREEN_BOTH, &base));
                } else if let Some(generate) = self.generate(gt, &join(&base, "generate"), attrs) {
                    pending.push((name.clone(), generate));
                }
                continue;
            }
            let entries = match st.get("keys") {
                Some(Value::Array(list)) if !list.is_empty() => list,
                Some(Value::Array(_)) | None => {
                    self.d.error(with_path(ids::LAYOUT_EMPTY_SCREEN, &base));
                    continue;
                }
                Some(_) => {
                    self.d.error(invalid_type(join(&base, "keys"), "array"));
                    continue;
                }
            };
            let path = join(&base, "keys");
            let screen = self.screen(entries, &path, &attrs, defaults, keys, &mut set.used);
            set.screens.insert(name.clone(), screen);
            set.written.insert(name.clone());
        }
        while !pending.is_empty() {
            let before = pending.len();
            let mut still = Vec::new();
            for (name, generate) in pending {
                match set.screens.get(&generate.base).cloned() {
                    Some(base) => {
                        let screen =
                            self.generated(&base, &generate, defaults, keys, &mut set.used);
                        set.screens.insert(name, screen);
                    }
                    None => still.push((name, generate)),
                }
            }
            pending = still;
            if pending.len() == before {
                break;
            }
        }
        for (_, generate) in pending {
            let path = join(&generate.path, "base");
            self.d.error(undefined_screen(path, &generate.base));
        }
        let pages: Vec<(String, Vec<String>)> = set
            .used
            .iter()
            .filter_map(|id| match keys.get(id)?.long_press.as_ref()? {
                LongPressDef::Keys(list) => Some((id.clone(), list.clone())),
                _ => None,
            })
            .collect();
        for (id, list) in pages {
            let entries: Vec<Value> = list.into_iter().map(Value::String).collect();
            let path = format!("key.{id}.long_press.keys");
            let none = Attrs::default();
            let screen = self.screen(&entries, &path, &none, defaults, keys, &mut set.used);
            let name = format!("{LONG_PRESS_SCREEN_PREFIX}{id}");
            set.screens.insert(name, screen);
        }
        if !t.contains_key("main") {
            self.d.error(undefined_screen(field.to_string(), "main"));
        }
        Some(set)
    }

    fn generate(&mut self, t: &Table, path: &str, attrs: Attrs) -> Option<Generate> {
        check_fields(t, path, &[GENERATE_FIELDS], &mut self.d);
        let base = require(t, "base", path, &mut self.d, opt_str);
        let expr = opt_str(t, "keys", path, &mut self.d);
        let prefix = opt_str(t, "prefix", path, &mut self.d).unwrap_or_default();
        let suffix = opt_str(t, "suffix", path, &mut self.d).unwrap_or_default();
        let others = opt_enum(t, "others", path, &mut self.d, Others::named);
        let elements = opt_bool(t, "elements", path, &mut self.d).unwrap_or(false);
        let compose = opt_bool(t, "compose", path, &mut self.d).unwrap_or(false);
        let transform = opt_enum(t, "transform", path, &mut self.d, CaseTransform::named);
        let map = match opt_table(t, "map", path, &mut self.d) {
            Some(mt) => self.map(mt, &join(path, "map")),
            None => Vec::new(),
        };
        let add = match opt_array(t, "add", path, &mut self.d) {
            Some(list) => list.clone(),
            None => Vec::new(),
        };
        let unchanged = prefix.is_empty() && suffix.is_empty() && transform.is_none();
        if unchanged && map.is_empty() && add.is_empty() {
            self.d
                .error(with_path(ids::LAYOUT_GENERATE_NEEDS_CHANGE, path));
        }
        let group = match expr {
            Some(expr) => self.group_expr(&expr, &join(path, "keys"))?,
            None => Vec::new(),
        };
        let generate = Generate {
            path: path.to_string(),
            base: base?,
            group,
            prefix: nfc(&prefix),
            suffix: nfc(&suffix),
            transform,
            map,
            add,
            others: others.unwrap_or(Others::Keep),
            attrs,
            elements,
            compose,
        };
        Some(generate)
    }

    fn map(&mut self, t: &Table, path: &str) -> Vec<(String, MapTarget)> {
        let mut out = Vec::new();
        for (from, v) in t {
            let Value::String(to) = v else {
                self.d.error(invalid_type(join(path, from), "string"));
                continue;
            };
            if to.is_empty() {
                self.d.error(invalid_value(join(path, from), ""));
                continue;
            }
            let target = match reference(to) {
                Some(id) => MapTarget::Key(id.to_string()),
                None => MapTarget::Text(nfc(to)),
            };
            out.push((nfc(from), target));
        }
        out
    }

    fn screen(
        &mut self,
        entries: &[Value],
        path: &str,
        attrs: &Attrs,
        defaults: &Attrs,
        keys: &BTreeMap<String, KeyDef>,
        used: &mut BTreeSet<String>,
    ) -> Screen {
        let mut screen = Screen { keys: Vec::new() };
        for (ki, v) in entries.iter().enumerate() {
            let kb = index(path, ki);
            let Value::String(entry) = v else {
                self.d.error(invalid_type(kb, "string"));
                continue;
            };
            let key = if let Some(id) = reference(entry) {
                let Some(def) = keys.get(id) else {
                    self.d.error(undefined_key(kb, id));
                    continue;
                };
                used.insert(id.to_string());
                let content = KeyContent::Defined(id.to_string());
                self.resolve(id.to_string(), content, Some(def), attrs, defaults)
            } else if entry.is_empty() {
                self.d.error(invalid_value(kb, ""));
                continue;
            } else {
                let text = nfc(entry);
                self.resolve(text.clone(), KeyContent::Text(text), None, attrs, defaults)
            };
            if screen.key(&key.id).is_some() {
                let m = with_path(ids::LAYOUT_DUPLICATE_KEY, &kb);
                self.d.error(m.arg("key", &key.id));
                continue;
            }
            screen.keys.push(key);
        }
        screen
    }

    fn generated(
        &mut self,
        base: &Screen,
        generate: &Generate,
        defaults: &Attrs,
        keys: &BTreeMap<String, KeyDef>,
        used: &mut BTreeSet<String>,
    ) -> Screen {
        for (from, _) in &generate.map {
            let named = base.keys.iter().any(|k| {
                k.id == *from
                    || k.text() == Some(from.as_str())
                    || (generate.elements && has_element(k, from))
            });
            if !named {
                let path = join(&join(&generate.path, "map"), from);
                let m = with_path(ids::LAYOUT_MAP_UNKNOWN_KEY, &path);
                self.d.error(m.arg("key", from));
            }
        }
        let mut screen = Screen { keys: Vec::new() };
        for key in &base.keys {
            if generate.elements || generate.compose {
                if let Some(key) = self.generated_key(key, generate, defaults, keys, used) {
                    self.push_unique(&mut screen, key, &generate.path);
                }
                continue;
            }
            let own = key.text().map(str::to_string);
            let mapped = generate
                .map
                .iter()
                .find(|(from, _)| *from == key.id || Some(from) == own.as_ref());
            let changed = match (mapped, own) {
                (Some((_, MapTarget::Key(id))), _) => {
                    let Some(def) = keys.get(id) else {
                        let path = join(&join(&generate.path, "map"), &key.id);
                        self.d.error(undefined_key(path, id));
                        continue;
                    };
                    used.insert(id.clone());
                    let content = KeyContent::Defined(id.clone());
                    let none = Attrs::default();
                    let mut placed = self.resolve(id.clone(), content, Some(def), &none, defaults);
                    placed.source = key.source.clone().or_else(|| Some(key.id.clone()));
                    self.apply(&mut placed, &generate.attrs);
                    self.push_unique(&mut screen, placed, &generate.path);
                    continue;
                }
                (Some((_, MapTarget::Text(text))), _) => Some(text.clone()),
                (None, Some(own)) if generate.group.contains(&own) => Some(generate.change(&own)),
                (None, Some(own)) if generate.transform.is_some() && generate.group.is_empty() => {
                    Some(generate.change(&own)).filter(|new| *new != own)
                }
                _ => None,
            };
            let mut key = key.clone();
            key.source = key.source.clone().or_else(|| Some(key.id.clone()));
            match changed {
                Some(text) => {
                    key.id = text.clone();
                    match &mut key.content {
                        KeyContent::Text(content) => *content = text,
                        KeyContent::Defined(_) => key.label = Some(text),
                    }
                    self.apply(&mut key, &generate.attrs);
                }
                None if generate.others == Others::Drop && is_plain(&key) => continue,
                None => {}
            }
            self.push_unique(&mut screen, key, &generate.path);
        }
        let none = Attrs::default();
        let path = join(&generate.path, "add");
        let added = self.screen(&generate.add, &path, &none, defaults, keys, used);
        for key in added.keys {
            self.push_unique(&mut screen, key, &path);
        }
        screen
    }

    fn generated_key(
        &mut self,
        base: &Key,
        generate: &Generate,
        defaults: &Attrs,
        keys: &BTreeMap<String, KeyDef>,
        used: &mut BTreeSet<String>,
    ) -> Option<Key> {
        let own = base.text().map(str::to_string);
        let target = generate
            .map
            .iter()
            .find(|(from, _)| *from == base.id || Some(from) == own.as_ref());
        if let Some((_, MapTarget::Key(id))) = target {
            let Some(def) = keys.get(id) else {
                let path = join(&join(&generate.path, "map"), &base.id);
                self.d.error(undefined_key(path, id));
                return None;
            };
            used.insert(id.clone());
            let content = KeyContent::Defined(id.clone());
            let none = Attrs::default();
            let mut placed = self.resolve(id.clone(), content, Some(def), &none, defaults);
            placed.source = base.source.clone().or_else(|| Some(base.id.clone()));
            self.apply(&mut placed, &generate.attrs);
            return Some(placed);
        }
        let mut key = base.clone();
        key.source = base.source.clone().or_else(|| Some(base.id.clone()));
        let Some(own) = own.filter(|_| is_plain(base)) else {
            return Some(key);
        };
        let drop = generate.others == Others::Drop;
        let by_group =
            generate.affixes() && (generate.group.contains(&own) || generate.group.is_empty());
        let own_changed = generate.mapped_text(&own).is_some() || by_group;
        let mut text = match generate.mapped_text(&own) {
            Some(to) => to.to_string(),
            None if by_group => generate.change(&own),
            None => own.clone(),
        };
        if (own_changed && !generate.composes(&text)) || (!own_changed && drop) {
            text = String::new();
        }
        let mut changed = own_changed;
        let mut any_element = false;
        if generate.elements {
            if let Some(array) = key.array.as_mut().filter(|a| a.mode == ArrayMode::Replace) {
                for element in &mut array.elements {
                    let mapped = generate.mapped_text(element).is_some();
                    let element_changed = mapped || (by_group && !element.is_empty());
                    changed |= element_changed;
                    *element = if element_changed {
                        generate.element(element)
                    } else if drop {
                        String::new()
                    } else {
                        element.clone()
                    };
                    any_element |= !element.is_empty();
                }
                if !any_element {
                    key.array = None;
                }
            }
        }
        if !changed {
            return (!drop).then_some(key);
        }
        if text.is_empty() && !any_element {
            return None;
        }
        if !text.is_empty() {
            key.id = text.clone();
        }
        match &mut key.content {
            KeyContent::Text(content) => *content = text,
            KeyContent::Defined(_) => key.label = Some(text),
        }
        self.apply(&mut key, &generate.attrs);
        Some(key)
    }

    fn push_unique(&mut self, screen: &mut Screen, key: Key, path: &str) {
        if screen.key(&key.id).is_some() {
            let m = with_path(ids::LAYOUT_DUPLICATE_KEY, path);
            self.d.error(m.arg("key", &key.id));
            return;
        }
        screen.keys.push(key);
    }

    fn apply(&self, key: &mut Key, attrs: &Attrs) {
        match &attrs.array {
            Some(ArrayAttr::Off) => key.array = None,
            Some(ArrayAttr::Template(name)) => key.array = self.templates.get(name).cloned(),
            Some(ArrayAttr::Inline(array)) => key.array = Some(array.clone()),
            None => {}
        }
        if let Some(swipeable) = attrs.swipeable {
            key.swipeable = swipeable;
        }
    }

    fn resolve(
        &self,
        id: String,
        content: KeyContent,
        def: Option<&KeyDef>,
        screen: &Attrs,
        defaults: &Attrs,
    ) -> Key {
        let none = Attrs::default();
        let key = def.map_or(&none, |d| &d.attrs);
        let array = key.array.as_ref().or(screen.array.as_ref());
        let array = array.or(defaults.array.as_ref());
        let swipeable = key.swipeable.or(screen.swipeable).or(defaults.swipeable);
        let mut array = match array {
            Some(ArrayAttr::Template(name)) => self.templates.get(name).cloned(),
            Some(ArrayAttr::Inline(array)) => Some(array.clone()),
            Some(ArrayAttr::Off) | None => None,
        };
        if let (Some(array), Some(mode)) = (array.as_mut(), def.and_then(|d| d.mode)) {
            array.mode = mode;
        }
        let long_press = match (def.and_then(|d| d.long_press.as_ref()), &content) {
            (Some(LongPressDef::Action(action)), _) => Some(LongPress::Action(*action)),
            (Some(LongPressDef::Lock), _) => Some(LongPress::Lock),
            (Some(LongPressDef::Keys(_)), KeyContent::Defined(table)) => Some(LongPress::Keys(
                format!("{LONG_PRESS_SCREEN_PREFIX}{table}"),
            )),
            _ => None,
        };
        Key {
            id,
            source: None,
            content,
            label: def.and_then(|d| d.label.clone()),
            combining: false,
            array,
            swipeable: swipeable.unwrap_or(DEFAULT_SWIPEABLE),
            opens: def.and_then(|d| d.opens.clone()),
            action: def.and_then(|d| d.action),
            long_press,
        }
    }

    fn physical(&mut self, root: &Table) -> Option<Physical> {
        let t = opt_table(root, "physical", "", &mut self.d)?;
        let b = "physical";
        check_fields(t, b, &[PHYSICAL_FIELDS], &mut self.d);
        let source = require_enum(t, "source", b, &mut self.d, PhysicalSource::named);
        let map = match opt_table(t, "map", b, &mut self.d) {
            Some(m) => self.string_map(m, "physical.map"),
            None => BTreeMap::new(),
        };
        let p = Physical {
            source: source?,
            map,
        };
        Some(p)
    }

    fn ipa(&mut self, root: &Table) -> BTreeMap<String, Vec<String>> {
        let mut out = BTreeMap::new();
        let Some(t) = opt_table(root, "ipa", "", &mut self.d) else {
            return out;
        };
        for (text, v) in t {
            let path = join("ipa", text);
            let values = match v {
                Value::String(s) => vec![s.clone()],
                Value::Array(list) => self.strings(list, &path),
                _ => {
                    self.d.error(invalid_type(path, "string-or-array"));
                    continue;
                }
            };
            if values.is_empty() || values.iter().any(String::is_empty) {
                self.d.error(invalid_value(path, ""));
                continue;
            }
            let values: Vec<String> = values.iter().map(String::as_str).map(nfc).collect();
            out.insert(nfc(text), values);
        }
        out
    }

    fn check_array_refs(&mut self) {
        for (path, name) in std::mem::take(&mut self.array_refs) {
            if !self.templates.contains_key(&name) {
                let m = Message::new(ids::LAYOUT_UNDEFINED_ARRAY)
                    .arg("path", path)
                    .arg("array", name);
                self.d.error(m);
            }
        }
    }

    fn check_opens(&mut self, keys: &BTreeMap<String, KeyDef>, sets: &[&ScreenSet]) {
        for (id, def) in keys {
            let Some(opens) = &def.opens else {
                continue;
            };
            let mut used = false;
            let mut found = false;
            let mut missing = false;
            for set in sets {
                let here = set.screens.contains_key(&opens.screen);
                found |= here;
                if set.used.contains(id) {
                    used = true;
                    missing |= !here;
                }
            }
            if missing || (!used && !found) {
                let path = format!("key.{id}.opens.screen");
                self.d.error(undefined_screen(path, &opens.screen));
            }
        }
    }

    fn check_locks(&mut self, keys: &BTreeMap<String, KeyDef>, sets: &[&ScreenSet]) {
        for (id, def) in keys {
            if !matches!(def.long_press, Some(LongPressDef::Lock)) {
                continue;
            }
            let Some(opens) = &def.opens else {
                continue;
            };
            for set in sets.iter().filter(|s| s.used.contains(id)) {
                let Some(screen) = set.screens.get(&opens.screen) else {
                    continue;
                };
                if screen.key(id).is_none() {
                    let path = format!("key.{id}.long_press");
                    let m = with_path(ids::LAYOUT_LOCK_NOT_ON_SCREEN, &path);
                    self.d.error(m.arg("screen", &opens.screen));
                }
            }
        }
    }

    fn speech(&mut self, root: &Table) -> BTreeMap<String, BTreeMap<String, String>> {
        let mut out = BTreeMap::new();
        let Some(t) = opt_table(root, "speech", "", &mut self.d) else {
            return out;
        };
        for (locale, v) in t {
            let base = join("speech", locale);
            if locale.parse::<LanguageIdentifier>().is_err() {
                self.d.error(invalid_value(base, locale));
                continue;
            }
            let Value::Table(names) = v else {
                self.d.error(invalid_type(base, "table"));
                continue;
            };
            let names = self.string_map(names, &base);
            let names = names.iter().map(|(k, v)| (nfc(k), nfc(v))).collect();
            out.insert(locale.clone(), names);
        }
        out
    }

    fn check_coverage(
        &mut self,
        languages: &[String],
        sets: &[&ScreenSet],
        physical: Option<&Physical>,
    ) {
        if languages.is_empty() {
            return;
        }
        let outputs: Vec<String> = outputs(sets, physical)
            .iter()
            .map(|o| text::nfd(o))
            .filter(|o| !o.is_empty())
            .collect();
        for tag in languages {
            let Ok(locale) = tag.parse::<Locale>() else {
                continue;
            };
            let Ok(exemplars) = ExemplarCharacters::try_new_main(&locale.into()) else {
                continue;
            };
            let chars = exemplars.code_points().iter_chars().map(String::from);
            let strings = exemplars.strings().iter().map(str::to_string);
            for exemplar in chars.chain(strings) {
                if typable(&text::nfd(&exemplar), &outputs) {
                    continue;
                }
                let exemplar = nfc(&exemplar);
                let m = Message::new(ids::LAYOUT_COVERAGE_MISSING)
                    .arg("language", tag)
                    .arg("text", exemplar);
                self.d.warn(m);
            }
        }
    }

    fn check_ipa(
        &mut self,
        ipa: &BTreeMap<String, Vec<String>>,
        sets: &[&ScreenSet],
        physical: Option<&Physical>,
    ) {
        let mut bases: BTreeSet<&str> = BTreeSet::new();
        let mut ring: BTreeSet<&str> = BTreeSet::new();
        for set in sets {
            for screen in set.screens.values() {
                for key in &screen.keys {
                    if let Some(own) = key.text() {
                        bases.insert(own);
                    }
                    if let Some(a) = &key.array {
                        ring.extend(a.elements.iter().map(String::as_str));
                    }
                }
            }
        }
        if let Some(p) = physical {
            bases.extend(p.map.values().map(String::as_str));
        }
        for text in ipa.keys() {
            if !is_present(text, &bases, &ring) {
                let m = Message::new(ids::LAYOUT_IPA_ABSENT_TEXT);
                self.d.warn(m.arg("text", text));
            }
        }
    }
}

fn has_element(key: &Key, text: &str) -> bool {
    key.array
        .as_ref()
        .is_some_and(|a| a.mode == ArrayMode::Replace && a.elements.iter().any(|e| e == text))
}

fn is_plain(key: &Key) -> bool {
    key.action.is_none() && key.opens.is_none()
}

fn all_texts(sets: &[&ScreenSet], physical: Option<&Physical>) -> Vec<String> {
    let mut texts = Vec::new();
    for set in sets {
        for screen in set.screens.values() {
            for key in &screen.keys {
                texts.extend(key.text().map(str::to_string));
                if let Some(array) = &key.array {
                    texts.extend(array.elements.iter().cloned());
                }
            }
        }
    }
    if let Some(p) = physical {
        texts.extend(p.map.values().cloned());
    }
    texts
}

fn typable(target: &str, outputs: &[String]) -> bool {
    if outputs.iter().any(|o| o.contains(target)) {
        return true;
    }
    let mut reachable = vec![false; target.len() + 1];
    reachable[0] = true;
    for start in 0..target.len() {
        if !reachable[start] || !target.is_char_boundary(start) {
            continue;
        }
        for o in outputs {
            if target[start..].starts_with(o.as_str()) {
                reachable[start + o.len()] = true;
            }
        }
    }
    reachable[target.len()]
}

fn outputs(sets: &[&ScreenSet], physical: Option<&Physical>) -> Vec<String> {
    let mut out = Vec::new();
    for set in sets {
        for key in set.screens.values().flat_map(|s| &s.keys) {
            let own = key.text().unwrap_or("");
            out.push(own.to_string());
            if let Some(array) = &key.array {
                for element in &array.elements {
                    out.push(element.clone());
                    if array.mode == ArrayMode::Append {
                        out.push(nfc(&format!("{own}{element}")));
                    }
                }
            }
        }
    }
    if let Some(p) = physical {
        out.extend(p.map.values().cloned());
    }
    out
}

fn reference(entry: &str) -> Option<&str> {
    entry.strip_prefix('@').filter(|id| !id.is_empty())
}

fn is_present(text: &str, bases: &BTreeSet<&str>, ring: &BTreeSet<&str>) -> bool {
    if bases.contains(text) || ring.contains(text) {
        return true;
    }
    ring.iter().any(|r| {
        let prefix = text.strip_suffix(*r).unwrap_or("");
        !r.is_empty() && !prefix.is_empty() && bases.contains(prefix)
    })
}

fn is_script_code(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 4 && b[0].is_ascii_uppercase() && b[1..].iter().all(|c| c.is_ascii_lowercase())
}

fn undefined_key(path: String, key: &str) -> Message {
    Message::new(ids::LAYOUT_UNDEFINED_KEY)
        .arg("path", path)
        .arg("key", key)
}

fn undefined_screen(path: String, screen: &str) -> Message {
    Message::new(ids::LAYOUT_UNDEFINED_SCREEN)
        .arg("path", path)
        .arg("screen", screen)
}
