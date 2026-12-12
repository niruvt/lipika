use std::collections::{BTreeMap, BTreeSet};

use toml::{Table, Value};

use super::*;

use crate::config::*;
use crate::limits::LAYOUT_FILE_MAX_BYTES;
use crate::settings::BackspaceMode;
use crate::text::{self, nfc};

use crate::message::ids;

use crate::message::{Message, Parsed};

const TOP_FIELDS: &[&str] = &[
    "format_version",
    "layout",
    "defaults",
    "chakra",
    "key",
    "screen",
    "swipe_screen",
    "physical",
    "groups",
    "preview",
    "ipa",
];
const LAYOUT_FIELDS: &[&str] = &[
    "id",
    "name",
    "display_names",
    "script",
    "direction",
    "swipe_allowed",
    "directions",
    "start_angle",
    "backspace",
    "word_sources",
];
const WORD_SOURCE_FIELDS: &[&str] = &["file", "format", "role"];
const ATTR_FIELDS: &[&str] = &["chakra", "swipeable"];
const ROW_EXTRA: &[&str] = &["keys"];
const KEY_EXTRA: &[&str] = &["label", "opens", "action", "mode", "long_press"];
const LONG_PRESS_FIELDS: &[&str] = &["action", "lock", "keys"];
const GENERATE_FIELDS: &[&str] = &["base", "keys", "prefix", "suffix", "others"];
const PREVIEW_FIELDS: &[&str] = &["starts_after", "keys"];
const OPENS_FIELDS: &[&str] = &["screen", "return"];
const RING_FIELDS: &[&str] = &["directions", "start_angle", "mode", "ring", "physical"];
const PHYSICAL_FIELDS: &[&str] = &["source", "map"];
const SCREEN_FIELDS: &[&str] = &["row", "generate"];

pub fn parse_layout(bytes: &[u8]) -> Result<Parsed<Layout>, Vec<Message>> {
    let root = open(bytes, LAYOUT_FILE_MAX_BYTES, FORMAT_VERSION)?;
    let mut p = Parser::default();
    check_fields(&root, "", &[TOP_FIELDS], &mut p.d);
    let header = p.header(&root);
    p.directions = header.directions;
    p.start_angle = header.start_angle;
    p.groups(&root);
    let preview = p.preview(&root);
    let defaults = p.defaults(&root);
    p.chakras(&root);
    let keys = p.keys(&root);
    let main = p.screen_set(&root, "screen", &keys, &defaults);
    if !root.contains_key("screen") {
        p.d.error(with_path(ids::MISSING_FIELD, "screen"));
    }
    let swipe = p.screen_set(&root, "swipe_screen", &keys, &defaults);
    let physical = p.physical(&root);
    let ipa = p.ipa(&root);
    p.check_chakra_refs();
    let sets: Vec<&ScreenSet> = main.iter().chain(swipe.iter()).collect();
    p.check_opens(&keys, &sets);
    p.check_locks(&keys, &sets);
    p.check_ipa(&ipa, &sets, physical.as_ref());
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
    let layout = Layout {
        id: header.id,
        name: header.name,
        display_names: header.display_names,
        script: header.script,
        direction: header.direction.unwrap_or(TextDirection::Ltr),
        swipe_allowed: header.swipe_allowed,
        directions: header.directions,
        start_angle: header.start_angle,
        backspace: header.backspace.unwrap_or(backspace_modes[0]),
        backspace_modes,
        word_sources: header.word_sources,
        groups: std::mem::take(&mut p.groups),
        preview,
        chakras: std::mem::take(&mut p.templates),
        screens: main.map(|s| s.screens).unwrap_or_default(),
        swipe_screens: swipe.map(|s| s.screens),
        physical,
        ipa,
    };
    Ok(Parsed {
        value: layout,
        warnings: p.d.warnings,
    })
}

#[derive(Debug, Clone)]
enum ChakraAttr {
    Off,
    Template(String),
    Inline(Ring),
}

#[derive(Debug, Clone, Default)]
struct Attrs {
    chakra: Option<ChakraAttr>,
    swipeable: Option<bool>,
}

#[derive(Debug, Clone, Default)]
struct KeyDef {
    attrs: Attrs,
    label: Option<String>,
    opens: Option<Opens>,
    action: Option<KeyAction>,
    mode: Option<RingMode>,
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
    Blank,
}

impl Others {
    fn named(name: &str) -> Option<Self> {
        match name {
            "keep" => Some(Self::Keep),
            "blank" => Some(Self::Blank),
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
    others: Others,
}

#[derive(Debug, Default)]
struct Header {
    id: String,
    name: String,
    display_names: BTreeMap<String, String>,
    script: String,
    direction: Option<TextDirection>,
    swipe_allowed: bool,
    directions: Option<u8>,
    start_angle: f64,
    backspace: Option<BackspaceMode>,
    word_sources: Vec<WordSource>,
}

#[derive(Debug, Default)]
struct ScreenSet {
    screens: BTreeMap<String, Screen>,
    used: BTreeSet<String>,
}

#[derive(Debug, Default)]
struct Parser {
    d: Diag,
    chakra_refs: Vec<(String, String)>,
    directions: Option<u8>,
    start_angle: f64,
    templates: BTreeMap<String, Ring>,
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
        h.direction = opt_enum(t, "direction", b, &mut self.d, TextDirection::named);
        let swipe = opt_bool(t, "swipe_allowed", b, &mut self.d);
        h.swipe_allowed = swipe.unwrap_or(false);
        h.directions = self.directions(t, b);
        h.start_angle = self.start_angle(t, b).unwrap_or(0.0);
        h.backspace = opt_enum(t, "backspace", b, &mut self.d, BackspaceMode::named);
        if let Some(list) = opt_array(t, "word_sources", b, &mut self.d) {
            let lb = join(b, "word_sources");
            for (i, v) in list.iter().enumerate() {
                if let Some(ws) = self.word_source(v, &index(&lb, i)) {
                    h.word_sources.push(ws);
                }
            }
        }
        h
    }

    fn directions(&mut self, t: &Table, base: &str) -> Option<u8> {
        let n = opt_int(t, "directions", base, &mut self.d)?;
        let allowed = i64::from(MIN_DIRECTIONS)..=i64::from(MAX_DIRECTIONS);
        if !allowed.contains(&n) {
            let path = join(base, "directions");
            let m = out_of_range(path, n, MIN_DIRECTIONS, MAX_DIRECTIONS);
            self.d.error(m);
            return None;
        }
        u8::try_from(n).ok()
    }

    fn start_angle(&mut self, t: &Table, base: &str) -> Option<f64> {
        let angle = opt_num(t, "start_angle", base, &mut self.d)?;
        if !angle.is_finite() {
            let m = invalid_value(join(base, "start_angle"), &angle.to_string());
            self.d.error(m);
            return None;
        }
        Some(angle)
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
        let format = self.required_text(t, "format", base);
        let role = require_enum(t, "role", base, &mut self.d, WordRole::named);
        let ws = WordSource {
            file,
            format,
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
        let path = join(base, "chakra");
        let chakra = match t.get("chakra") {
            None => None,
            Some(Value::Boolean(false)) => Some(ChakraAttr::Off),
            Some(Value::String(name)) => {
                self.chakra_refs.push((path, name.clone()));
                Some(ChakraAttr::Template(name.clone()))
            }
            Some(Value::Table(ring)) if inline_allowed => {
                let inline = self.ring(base, ring, &path);
                inline.map(ChakraAttr::Inline)
            }
            Some(Value::Boolean(true)) => {
                self.d.error(invalid_value(path, "true"));
                None
            }
            Some(_) => {
                let expected = if inline_allowed {
                    "string-table-or-false"
                } else {
                    "string-or-false"
                };
                self.d.error(invalid_type(path, expected));
                None
            }
        };
        Attrs {
            chakra,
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

    fn chakras(&mut self, root: &Table) {
        let Some(t) = opt_table(root, "chakra", "", &mut self.d) else {
            return;
        };
        for (name, v) in t {
            let base = join("chakra", name);
            let Value::Table(ct) = v else {
                self.d.error(invalid_type(base, "table"));
                continue;
            };
            if let Some(ring) = self.ring(name, ct, &base) {
                self.templates.insert(name.clone(), ring);
            }
        }
    }

    fn ring(&mut self, name: &str, t: &Table, base: &str) -> Option<Ring> {
        check_fields(t, base, &[RING_FIELDS], &mut self.d);
        let entries = self.ring_entries(t, base);
        let own = self.directions(t, base);
        let start_angle = self.start_angle(t, base).unwrap_or(self.start_angle);
        let mode = opt_enum(t, "mode", base, &mut self.d, RingMode::named);
        let directions = match (own, t.contains_key("directions")) {
            (Some(n), _) => n,
            (None, true) => return None,
            (None, false) => {
                let Some(n) = self.directions else {
                    let m = with_path(ids::MISSING_FIELD, "layout.directions");
                    self.d.error(m.arg("ring", base));
                    return None;
                };
                n
            }
        };
        let entries = entries?;
        let n = usize::from(directions);
        if entries.len() != n {
            let m = Message::new(ids::LAYOUT_RING_LENGTH)
                .arg("path", join(base, "ring"))
                .arg("expected", n)
                .arg("actual", entries.len());
            self.d.error(m);
        } else if entries.iter().all(String::is_empty) {
            let path = join(base, "ring");
            self.d.error(with_path(ids::LAYOUT_RING_ALL_EMPTY, &path));
        }
        let physical = self.physical_slots(name, t, base, directions, start_angle);
        let ring = Ring {
            directions,
            start_angle,
            mode: mode.unwrap_or(RingMode::Replace),
            ring: entries,
            physical,
        };
        Some(ring)
    }

    fn ring_entries(&mut self, t: &Table, base: &str) -> Option<Vec<String>> {
        let list = require(t, "ring", base, &mut self.d, opt_array)?;
        let rb = join(base, "ring");
        let mut ring = Vec::new();
        for (i, v) in list.iter().enumerate() {
            match v {
                Value::String(s) => ring.push(nfc(s)),
                _ => {
                    self.d.error(invalid_type(index(&rb, i), "string"));
                    ring.push(String::new());
                }
            }
        }
        Some(ring)
    }

    fn physical_slots(
        &mut self,
        name: &str,
        t: &Table,
        base: &str,
        directions: u8,
        start_angle: f64,
    ) -> [u8; 8] {
        let n = usize::from(directions);
        let mut slots = [0u8; 8];
        let mut mapped = [false; 8];
        if let Some(pt) = opt_table(t, "physical", base, &mut self.d) {
            let pb = join(base, "physical");
            check_fields(pt, &pb, &[COMPASS.as_slice()], &mut self.d);
            for (ci, dir) in COMPASS.iter().enumerate() {
                let Some(slot) = opt_int(pt, dir, &pb, &mut self.d) else {
                    continue;
                };
                let in_range = usize::try_from(slot).is_ok_and(|s| s < n);
                if !in_range {
                    self.d.error(out_of_range(join(&pb, dir), slot, 0, n - 1));
                    continue;
                }
                slots[ci] = slot as u8;
                mapped[ci] = true;
            }
        }
        for (ci, slot) in slots.iter_mut().enumerate() {
            if mapped[ci] {
                continue;
            }
            let position = (45.0 * ci as f64 - start_angle) * f64::from(directions) / 360.0;
            let nearest = (position + 0.5).floor();
            *slot = (nearest.rem_euclid(f64::from(directions))) as u8;
            if (position - position.floor() - 0.5).abs() < 1e-9 {
                let m = Message::new(ids::LAYOUT_DIRECTION_TIE)
                    .arg("chakra", name)
                    .arg("direction", COMPASS[ci])
                    .arg("slot", *slot);
                self.d.warn(m);
            }
        }
        slots
    }

    fn keys(&mut self, root: &Table) -> BTreeMap<String, KeyDef> {
        let mut out = BTreeMap::new();
        let Some(t) = opt_table(root, "key", "", &mut self.d) else {
            return out;
        };
        for (id, v) in t {
            let base = join("key", id);
            if id == GAP {
                self.d.error(with_path(ids::LAYOUT_RESERVED_KEY, &base));
                continue;
            }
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
            mode: opt_enum(t, "mode", base, &mut self.d, RingMode::named),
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
        let ret = require_enum(ot, "return", &ob, &mut self.d, ScreenReturn::named);
        let o = Opens {
            screen: screen?,
            return_mode: ret?,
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
            check_fields(st, &base, &[SCREEN_FIELDS], &mut self.d);
            if let Some(gt) = opt_table(st, "generate", &base, &mut self.d) {
                if st.contains_key("row") {
                    self.d.error(with_path(ids::LAYOUT_SCREEN_BOTH, &base));
                } else if let Some(generate) = self.generate(gt, &join(&base, "generate")) {
                    pending.push((name.clone(), generate));
                }
                continue;
            }
            let rows = self.rows(st, &base, keys, defaults, &mut set.used);
            if !rows.is_empty() {
                set.screens.insert(name.clone(), Screen { rows });
            }
        }
        while !pending.is_empty() {
            let before = pending.len();
            pending.retain(|(name, generate)| match set.screens.get(&generate.base) {
                Some(base) => {
                    let screen = generated(base, generate);
                    set.screens.insert(name.clone(), screen);
                    false
                }
                None => true,
            });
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
            let row = self.row(&entries, &path, &none, defaults, keys, &mut set.used);
            let name = format!("{LONG_PRESS_SCREEN_PREFIX}{id}");
            let screen = Screen { rows: vec![row] };
            set.screens.insert(name, screen);
        }
        if !t.contains_key("main") {
            self.d.error(undefined_screen(field.to_string(), "main"));
        }
        Some(set)
    }

    fn generate(&mut self, t: &Table, path: &str) -> Option<Generate> {
        check_fields(t, path, &[GENERATE_FIELDS], &mut self.d);
        let base = require(t, "base", path, &mut self.d, opt_str);
        let expr = require(t, "keys", path, &mut self.d, opt_str);
        let prefix = opt_str(t, "prefix", path, &mut self.d).unwrap_or_default();
        let suffix = opt_str(t, "suffix", path, &mut self.d).unwrap_or_default();
        let others = opt_enum(t, "others", path, &mut self.d, Others::named);
        if prefix.is_empty() && suffix.is_empty() {
            self.d
                .error(with_path(ids::LAYOUT_GENERATE_NEEDS_AFFIX, path));
        }
        let keys_path = join(path, "keys");
        let group = self.group_expr(&expr?, &keys_path)?;
        let generate = Generate {
            path: path.to_string(),
            base: base?,
            group,
            prefix: nfc(&prefix),
            suffix: nfc(&suffix),
            others: others.unwrap_or(Others::Keep),
        };
        Some(generate)
    }

    fn rows(
        &mut self,
        t: &Table,
        base: &str,
        keys: &BTreeMap<String, KeyDef>,
        defaults: &Attrs,
        used: &mut BTreeSet<String>,
    ) -> Vec<Row> {
        let list = match t.get("row") {
            Some(Value::Array(list)) if !list.is_empty() => list,
            Some(Value::Array(_)) | None => {
                self.d.error(with_path(ids::LAYOUT_EMPTY_SCREEN, base));
                return Vec::new();
            }
            Some(_) => {
                self.d.error(invalid_type(join(base, "row"), "array"));
                return Vec::new();
            }
        };
        let rows_base = join(base, "row");
        let mut rows = Vec::new();
        for (ri, rv) in list.iter().enumerate() {
            let rb = index(&rows_base, ri);
            let Value::Table(rt) = rv else {
                self.d.error(invalid_type(rb, "table"));
                continue;
            };
            check_fields(rt, &rb, &[ATTR_FIELDS, ROW_EXTRA], &mut self.d);
            let attrs = self.attrs(rt, &rb, false);
            let Some(entries) = require(rt, "keys", &rb, &mut self.d, opt_array) else {
                continue;
            };
            if entries.is_empty() {
                self.d.error(with_path(ids::LAYOUT_EMPTY_ROW, &rb));
                continue;
            }
            let row = self.row(entries, &rb, &attrs, defaults, keys, used);
            rows.push(row);
        }
        rows
    }

    fn row(
        &mut self,
        entries: &[Value],
        base: &str,
        attrs: &Attrs,
        defaults: &Attrs,
        keys: &BTreeMap<String, KeyDef>,
        used: &mut BTreeSet<String>,
    ) -> Row {
        let keys_base = join(base, "keys");
        let mut row = Row { keys: Vec::new() };
        for (ki, v) in entries.iter().enumerate() {
            let kb = index(&keys_base, ki);
            let Value::String(entry) = v else {
                self.d.error(invalid_type(kb, "string"));
                continue;
            };
            let key = if entry == GAP_ENTRY {
                gap_key()
            } else if let Some(id) = reference(entry) {
                let Some(def) = keys.get(id) else {
                    self.d.error(undefined_key(kb, id));
                    continue;
                };
                used.insert(id.to_string());
                let content = KeyContent::Defined(id.to_string());
                self.resolve(content, Some(def), attrs, defaults)
            } else if entry.is_empty() {
                self.d.error(invalid_value(kb, ""));
                continue;
            } else {
                self.resolve(KeyContent::Text(nfc(entry)), None, attrs, defaults)
            };
            row.keys.push(key);
        }
        row
    }

    fn resolve(
        &self,
        content: KeyContent,
        def: Option<&KeyDef>,
        row: &Attrs,
        defaults: &Attrs,
    ) -> Key {
        let none = Attrs::default();
        let key = def.map_or(&none, |d| &d.attrs);
        let chakra = key.chakra.as_ref().or(row.chakra.as_ref());
        let chakra = chakra.or(defaults.chakra.as_ref());
        let swipeable = key.swipeable.or(row.swipeable).or(defaults.swipeable);
        let mut ring = match chakra {
            Some(ChakraAttr::Template(name)) => self.templates.get(name).cloned(),
            Some(ChakraAttr::Inline(ring)) => Some(ring.clone()),
            Some(ChakraAttr::Off) | None => None,
        };
        if let (Some(ring), Some(mode)) = (ring.as_mut(), def.and_then(|d| d.mode)) {
            ring.mode = mode;
        }
        let long_press = match (def.and_then(|d| d.long_press.as_ref()), &content) {
            (Some(LongPressDef::Action(action)), _) => Some(LongPress::Action(*action)),
            (Some(LongPressDef::Lock), _) => Some(LongPress::Lock),
            (Some(LongPressDef::Keys(_)), KeyContent::Defined(id)) => {
                Some(LongPress::Keys(format!("{LONG_PRESS_SCREEN_PREFIX}{id}")))
            }
            _ => None,
        };
        Key {
            content,
            label: def.and_then(|d| d.label.clone()),
            chakra: ring,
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

    fn check_chakra_refs(&mut self) {
        for (path, name) in std::mem::take(&mut self.chakra_refs) {
            if !self.templates.contains_key(&name) {
                let m = Message::new(ids::LAYOUT_UNDEFINED_CHAKRA)
                    .arg("path", path)
                    .arg("chakra", name);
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
                let own = KeyContent::Defined(id.clone());
                let mut keys_on_screen = screen.rows.iter().flat_map(|r| &r.keys);
                if !keys_on_screen.any(|k| k.content == own) {
                    let path = format!("key.{id}.long_press");
                    let m = with_path(ids::LAYOUT_LOCK_NOT_ON_SCREEN, &path);
                    self.d.error(m.arg("screen", &opens.screen));
                }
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
                for key in screen.rows.iter().flat_map(|r| &r.keys) {
                    if let Some(own) = key.text() {
                        bases.insert(own);
                    }
                    if let Some(r) = &key.chakra {
                        ring.extend(r.ring.iter().map(String::as_str));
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

const GAP_ENTRY: &str = "@gap";

fn gap_key() -> Key {
    Key {
        content: KeyContent::Gap,
        label: None,
        chakra: None,
        swipeable: false,
        opens: None,
        action: None,
        long_press: None,
    }
}

fn generated(base: &Screen, generate: &Generate) -> Screen {
    let mut screen = base.clone();
    for key in screen.rows.iter_mut().flat_map(|r| r.keys.iter_mut()) {
        let own = key.text().map(str::to_string);
        match own {
            Some(own) if generate.group.contains(&own) => {
                let text = nfc(&format!("{}{own}{}", generate.prefix, generate.suffix));
                match &mut key.content {
                    KeyContent::Text(content) => *content = text,
                    _ => key.label = Some(text),
                }
            }
            _ if generate.others == Others::Blank && is_plain(key) => *key = gap_key(),
            _ => {}
        }
    }
    screen
}

fn is_plain(key: &Key) -> bool {
    key.action.is_none() && key.opens.is_none()
}

fn all_texts(sets: &[&ScreenSet], physical: Option<&Physical>) -> Vec<String> {
    let mut texts = Vec::new();
    for set in sets {
        for screen in set.screens.values() {
            for key in screen.rows.iter().flat_map(|r| &r.keys) {
                texts.extend(key.text().map(str::to_string));
                if let Some(ring) = &key.chakra {
                    texts.extend(ring.ring.iter().cloned());
                }
            }
        }
    }
    if let Some(p) = physical {
        texts.extend(p.map.values().cloned());
    }
    texts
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
