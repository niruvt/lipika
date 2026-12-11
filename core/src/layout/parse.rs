//! Parsing and validation of layout files (spec §3.1, §3.4, §3.5).

use std::collections::{BTreeMap, BTreeSet};

use toml::{Table, Value};

use super::*;

use crate::config::*;
use crate::limits::LAYOUT_FILE_MAX_BYTES;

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
    "ipa",
];
const LAYOUT_FIELDS: &[&str] = &[
    "id",
    "name",
    "display_names",
    "script",
    "direction",
    "swipe_allowed",
    "word_sources",
];
const WORD_SOURCE_FIELDS: &[&str] = &["file", "format", "role"];
const ATTR_FIELDS: &[&str] = &["chakra", "shade", "swipeable", "width"];
const ROW_EXTRA: &[&str] = &["keys"];
const KEY_EXTRA: &[&str] = &["label", "opens", "action"];
const OPENS_FIELDS: &[&str] = &["screen", "return"];
const CHAKRA_FIELDS: &[&str] = &["directions", "ring", "physical"];
const PHYSICAL_FIELDS: &[&str] = &["source", "map"];
const SCREEN_FIELDS: &[&str] = &["row"];

/// Parses and validates a layout file.
///
/// Returns the layout and its warnings, or every error found.
pub fn parse_layout(bytes: &[u8]) -> Result<Parsed<Layout>, Vec<Message>> {
    let root = open(bytes, LAYOUT_FILE_MAX_BYTES, FORMAT_VERSION)?;
    let mut p = Parser::default();
    check_fields(&root, "", &[TOP_FIELDS], &mut p.d);
    let header = p.header(&root);
    let defaults = p.defaults(&root);
    let chakras = p.chakras(&root);
    let keys = p.keys(&root);
    let main = p.screen_set(&root, "screen", &keys, &defaults);
    if !root.contains_key("screen") {
        p.d.error(with_path(ids::MISSING_FIELD, "screen"));
    }
    let swipe = p.screen_set(&root, "swipe_screen", &keys, &defaults);
    let physical = p.physical(&root);
    let ipa = p.ipa(&root);
    p.check_chakra_refs(&chakras);
    let sets: Vec<&ScreenSet> = main.iter().chain(swipe.iter()).collect();
    p.check_opens(&keys, &sets);
    p.check_ipa(&ipa, &sets, &chakras, physical.as_ref());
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
        word_sources: header.word_sources,
        chakras,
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

/// Partially set attributes of one level (defaults, row or key).
#[derive(Debug, Clone, Default)]
struct Attrs {
    /// `Some(None)` is `chakra = false`.
    chakra: Option<Option<String>>,
    shade: Option<String>,
    swipeable: Option<bool>,
    width: Option<f64>,
}

/// A `[key.id]` table.
#[derive(Debug, Clone, Default)]
struct KeyDef {
    attrs: Attrs,
    label: Option<String>,
    opens: Option<Opens>,
    action: Option<KeyAction>,
}

/// The `[layout]` table.
#[derive(Debug, Default)]
struct Header {
    id: String,
    name: String,
    display_names: BTreeMap<String, String>,
    script: String,
    direction: Option<TextDirection>,
    swipe_allowed: bool,
    word_sources: Vec<WordSource>,
}

/// One arrangement (`screen` or `swipe_screen`) and the key IDs it uses.
#[derive(Debug, Default)]
struct ScreenSet {
    screens: BTreeMap<String, Screen>,
    used: BTreeSet<String>,
}

#[derive(Debug, Default)]
struct Parser {
    d: Diag,
    /// Chakra template references: (path, name).
    chakra_refs: Vec<(String, String)>,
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

    /// A required, non-empty string, NFC-normalized.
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
        self.attrs(t, "defaults")
    }

    fn attrs(&mut self, t: &Table, base: &str) -> Attrs {
        let chakra = match t.get("chakra") {
            None => None,
            Some(Value::Boolean(false)) => Some(None),
            Some(Value::String(name)) => {
                self.chakra_refs.push((join(base, "chakra"), name.clone()));
                Some(Some(name.clone()))
            }
            Some(Value::Boolean(true)) => {
                self.d.error(invalid_value(join(base, "chakra"), "true"));
                None
            }
            Some(_) => {
                self.d.error(invalid_type(join(base, "chakra"), "string-or-false"));
                None
            }
        };
        Attrs {
            chakra,
            shade: opt_str(t, "shade", base, &mut self.d),
            swipeable: opt_bool(t, "swipeable", base, &mut self.d),
            width: self.width(t, base),
        }
    }

    fn width(&mut self, t: &Table, base: &str) -> Option<f64> {
        let w = opt_num(t, "width", base, &mut self.d)?;
        if !w.is_finite() || w <= 0.0 {
            self.d.error(invalid_value(join(base, "width"), &w.to_string()));
            return None;
        }
        Some(w)
    }

    fn chakras(&mut self, root: &Table) -> BTreeMap<String, ChakraTemplate> {
        let mut out = BTreeMap::new();
        let Some(t) = opt_table(root, "chakra", "", &mut self.d) else {
            return out;
        };
        for (name, v) in t {
            let base = join("chakra", name);
            let Value::Table(ct) = v else {
                self.d.error(invalid_type(base, "table"));
                continue;
            };
            if let Some(c) = self.chakra(name, ct, &base) {
                out.insert(name.clone(), c);
            }
        }
        out
    }

    fn chakra(&mut self, name: &str, t: &Table, base: &str) -> Option<ChakraTemplate> {
        check_fields(t, base, &[CHAKRA_FIELDS], &mut self.d);
        let ring = self.ring(t, base);
        let directions = require(t, "directions", base, &mut self.d, opt_int)?;
        if !matches!(directions, 4 | 8 | 12) {
            let p = join(base, "directions");
            self.d.error(invalid_value(p, &directions.to_string()));
            return None;
        }
        let n = directions as usize;
        let actual = ring.as_ref().map_or(n, Vec::len);
        if actual != n {
            let m = Message::new(ids::LAYOUT_RING_LENGTH)
                .arg("path", join(base, "ring"))
                .arg("expected", n)
                .arg("actual", actual);
            self.d.error(m);
        }
        let physical = self.physical_slots(name, t, base, n);
        let c = ChakraTemplate {
            directions: n as u8,
            ring: ring.unwrap_or_default(),
            physical,
        };
        Some(c)
    }

    /// Ring entries; an entry of the wrong type is reported and kept as an
    /// empty placeholder so that the length check stays meaningful.
    fn ring(&mut self, t: &Table, base: &str) -> Option<Vec<String>> {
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

    /// Physical direction → ring slot. Unmapped directions take the nearest
    /// slot by angle; a tie goes to the clockwise slot and is warned about.
    fn physical_slots(&mut self, name: &str, t: &Table, base: &str, n: usize) -> [u8; 8] {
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
            // Direction ci sits at ci * 45°, slot s at s * 360° / n,
            // so the exact slot position is ci * n / 8.
            let x = ci * n;
            *slot = (((x + 4) / 8) % n) as u8;
            if x % 8 == 4 {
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
        KeyDef {
            attrs: self.attrs(t, base),
            label: label.map(|s| nfc(&s)),
            opens: self.opens(t, base),
            action: opt_enum(t, "action", base, &mut self.d, KeyAction::named),
        }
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
        for (name, v) in t {
            let base = join(field, name);
            let Value::Table(st) = v else {
                self.d.error(invalid_type(base, "table"));
                continue;
            };
            check_fields(st, &base, &[SCREEN_FIELDS], &mut self.d);
            let rows = self.rows(st, &base, keys, defaults, &mut set.used);
            if !rows.is_empty() {
                set.screens.insert(name.clone(), Screen { rows });
            }
        }
        if !t.contains_key("main") {
            self.d.error(undefined_screen(field.to_string(), "main"));
        }
        Some(set)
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
            let attrs = self.attrs(rt, &rb);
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
        let mut width = 0.0;
        for (ki, v) in entries.iter().enumerate() {
            let kb = index(&keys_base, ki);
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
                resolve(content, Some(def), attrs, defaults)
            } else if entry.is_empty() {
                self.d.error(invalid_value(kb, ""));
                continue;
            } else {
                resolve(KeyContent::Text(nfc(entry)), None, attrs, defaults)
            };
            width += key.width;
            row.keys.push(key);
        }
        if width > MAX_ROW_WIDTH {
            let m = Message::new(ids::LAYOUT_ROW_TOO_WIDE)
                .arg("path", base)
                .arg("width", width)
                .arg("max", MAX_ROW_WIDTH);
            self.d.warn(m);
        }
        row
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

    fn check_chakra_refs(&mut self, chakras: &BTreeMap<String, ChakraTemplate>) {
        for (path, name) in std::mem::take(&mut self.chakra_refs) {
            if !chakras.contains_key(&name) {
                let m = Message::new(ids::LAYOUT_UNDEFINED_CHAKRA)
                    .arg("path", path)
                    .arg("chakra", name);
                self.d.error(m);
            }
        }
    }

    /// A key's target screen must exist in every arrangement that uses the
    /// key; a key used nowhere must target a screen of some arrangement.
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

    /// Warns about IPA entries for text the layout cannot produce: text that
    /// is neither a literal key, a ring entry, a physical map value, nor a
    /// literal key or physical value followed by a ring entry.
    fn check_ipa(
        &mut self,
        ipa: &BTreeMap<String, Vec<String>>,
        sets: &[&ScreenSet],
        chakras: &BTreeMap<String, ChakraTemplate>,
        physical: Option<&Physical>,
    ) {
        let mut bases: BTreeSet<&str> = BTreeSet::new();
        for set in sets {
            for screen in set.screens.values() {
                for key in screen.rows.iter().flat_map(|r| &r.keys) {
                    if let KeyContent::Text(t) = &key.content {
                        bases.insert(t);
                    }
                }
            }
        }
        if let Some(p) = physical {
            bases.extend(p.map.values().map(String::as_str));
        }
        let ring: BTreeSet<&str> = chakras
            .values()
            .flat_map(|c| c.ring.iter().map(String::as_str))
            .collect();
        for text in ipa.keys() {
            if !is_present(text, &bases, &ring) {
                let m = Message::new(ids::LAYOUT_IPA_ABSENT_TEXT);
                self.d.warn(m.arg("text", text));
            }
        }
    }
}

/// `@id` → `id`. A lone `@` is literal text.
fn reference(entry: &str) -> Option<&str> {
    entry.strip_prefix('@').filter(|id| !id.is_empty())
}

/// Resolves attributes with the precedence key > row > defaults.
fn resolve(content: KeyContent, def: Option<&KeyDef>, row: &Attrs, defaults: &Attrs) -> Key {
    let none = Attrs::default();
    let key = def.map_or(&none, |d| &d.attrs);
    let chakra = key.chakra.clone().or_else(|| row.chakra.clone());
    let chakra = chakra.or_else(|| defaults.chakra.clone());
    let shade = key.shade.clone().or_else(|| row.shade.clone());
    let shade = shade.or_else(|| defaults.shade.clone());
    let swipeable = key.swipeable.or(row.swipeable).or(defaults.swipeable);
    let width = key.width.or(row.width).or(defaults.width);
    Key {
        content,
        label: def.and_then(|d| d.label.clone()),
        chakra: chakra.flatten(),
        shade,
        swipeable: swipeable.unwrap_or(DEFAULT_SWIPEABLE),
        width: width.unwrap_or(DEFAULT_WIDTH),
        opens: def.and_then(|d| d.opens.clone()),
        action: def.and_then(|d| d.action),
    }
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

/// ISO 15924 form: one uppercase letter, then three lowercase letters.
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
