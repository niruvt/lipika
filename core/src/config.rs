//! Shared helpers for reading layout and settings TOML.
//!
//! Every problem becomes a [`Message`]: an ID plus arguments (spec §10).
//! Paths in arguments use dotted TOML notation, e.g. `screen.main.row[2].keys[0]`.

use toml::{Table, Value};
use unicode_normalization::UnicodeNormalization;

use crate::message::ids;

use crate::message::Message;

/// Errors and warnings collected while reading one file.
#[derive(Debug, Default)]
pub(crate) struct Diag {
    pub errors: Vec<Message>,
    pub warnings: Vec<Message>,
}

impl Diag {
    pub fn error(&mut self, m: Message) {
        self.errors.push(m);
    }

    pub fn warn(&mut self, m: Message) {
        self.warnings.push(m);
    }
}

/// Checks the size limit, decodes UTF-8, parses TOML and checks `format_version`.
pub(crate) fn open(bytes: &[u8], limit: usize, version: i64) -> Result<Table, Vec<Message>> {
    let root = match load(bytes, limit) {
        Ok(root) => root,
        Err(m) => return Err(vec![m]),
    };
    match check_format_version(&root, version) {
        Ok(()) => Ok(root),
        Err(m) => Err(vec![m]),
    }
}

fn load(bytes: &[u8], limit: usize) -> Result<Table, Message> {
    if bytes.len() > limit {
        let m = Message::new(ids::FILE_TOO_LARGE)
            .arg("limit", limit)
            .arg("size", bytes.len());
        return Err(m);
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Err(Message::new(ids::NOT_UTF8));
    };
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    match toml::from_str::<Table>(text) {
        Ok(table) => Ok(table),
        Err(e) => Err(syntax_error(text, &e)),
    }
}

fn syntax_error(text: &str, e: &toml::de::Error) -> Message {
    let offset = e.span().map_or(0, |s| s.start).min(text.len());
    let before = &text.as_bytes()[..offset];
    let line = before.iter().filter(|b| **b == b'\n').count() + 1;
    let newline = before.iter().rposition(|b| *b == b'\n');
    let line_start = newline.map_or(0, |p| p + 1);
    let current = text.get(line_start..offset).unwrap_or("");
    let column = current.chars().count() + 1;
    Message::new(ids::TOML_SYNTAX)
        .arg("line", line)
        .arg("column", column)
}

fn check_format_version(root: &Table, version: i64) -> Result<(), Message> {
    match root.get("format_version") {
        None => Err(Message::new(ids::FORMAT_VERSION_MISSING)),
        Some(Value::Integer(v)) if *v == version => Ok(()),
        Some(v) => {
            let m = Message::new(ids::FORMAT_VERSION_UNSUPPORTED);
            Err(m.arg("version", v))
        }
    }
}

/// Reports every key of `t` that is in none of the `allowed` lists.
pub(crate) fn check_fields(t: &Table, base: &str, allowed: &[&[&str]], d: &mut Diag) {
    for key in t.keys() {
        if !allowed.iter().any(|list| list.contains(&key.as_str())) {
            d.error(with_path(ids::UNKNOWN_FIELD, &join(base, key)));
        }
    }
}

/// Joins a dotted path.
pub(crate) fn join(base: &str, key: &str) -> String {
    if base.is_empty() {
        key.to_string()
    } else {
        format!("{base}.{key}")
    }
}

/// Appends an array index to a path.
pub(crate) fn index(base: &str, i: usize) -> String {
    format!("{base}[{i}]")
}

/// Unicode Normalization Form C.
pub(crate) fn nfc(s: &str) -> String {
    s.nfc().collect()
}

/// A message whose only argument is `path`.
pub(crate) fn with_path(id: &'static str, path: &str) -> Message {
    Message::new(id).arg("path", path)
}

pub(crate) fn invalid_type(path: String, expected: &str) -> Message {
    Message::new(ids::INVALID_TYPE)
        .arg("path", path)
        .arg("expected", expected)
}

pub(crate) fn invalid_value(path: String, value: &str) -> Message {
    Message::new(ids::INVALID_VALUE)
        .arg("path", path)
        .arg("value", value)
}

pub(crate) fn out_of_range(
    path: String,
    value: impl ToString,
    min: impl ToString,
    max: impl ToString,
) -> Message {
    Message::new(ids::OUT_OF_RANGE)
        .arg("path", path)
        .arg("value", value)
        .arg("min", min)
        .arg("max", max)
}

pub(crate) fn opt_str(t: &Table, key: &str, base: &str, d: &mut Diag) -> Option<String> {
    match t.get(key)? {
        Value::String(s) => Some(s.clone()),
        _ => {
            d.error(invalid_type(join(base, key), "string"));
            None
        }
    }
}

pub(crate) fn opt_bool(t: &Table, key: &str, base: &str, d: &mut Diag) -> Option<bool> {
    match t.get(key)? {
        Value::Boolean(b) => Some(*b),
        _ => {
            d.error(invalid_type(join(base, key), "boolean"));
            None
        }
    }
}

pub(crate) fn opt_int(t: &Table, key: &str, base: &str, d: &mut Diag) -> Option<i64> {
    match t.get(key)? {
        Value::Integer(i) => Some(*i),
        _ => {
            d.error(invalid_type(join(base, key), "integer"));
            None
        }
    }
}

pub(crate) fn opt_num(t: &Table, key: &str, base: &str, d: &mut Diag) -> Option<f64> {
    match t.get(key)? {
        Value::Integer(i) => Some(*i as f64),
        Value::Float(f) => Some(*f),
        _ => {
            d.error(invalid_type(join(base, key), "number"));
            None
        }
    }
}

pub(crate) fn opt_table<'a>(
    t: &'a Table,
    key: &str,
    base: &str,
    d: &mut Diag,
) -> Option<&'a Table> {
    match t.get(key)? {
        Value::Table(table) => Some(table),
        _ => {
            d.error(invalid_type(join(base, key), "table"));
            None
        }
    }
}

pub(crate) fn opt_array<'a>(
    t: &'a Table,
    key: &str,
    base: &str,
    d: &mut Diag,
) -> Option<&'a Vec<Value>> {
    match t.get(key)? {
        Value::Array(list) => Some(list),
        _ => {
            d.error(invalid_type(join(base, key), "array"));
            None
        }
    }
}

/// Reads a string and maps it to an enum value with `parse`.
pub(crate) fn opt_enum<T>(
    t: &Table,
    key: &str,
    base: &str,
    d: &mut Diag,
    parse: fn(&str) -> Option<T>,
) -> Option<T> {
    let name = opt_str(t, key, base, d)?;
    let value = parse(&name);
    if value.is_none() {
        d.error(invalid_value(join(base, key), &name));
    }
    value
}

/// Like `get`, but reports a missing field.
pub(crate) fn require<'a, T>(
    t: &'a Table,
    key: &str,
    base: &str,
    d: &mut Diag,
    get: impl FnOnce(&'a Table, &str, &str, &mut Diag) -> Option<T>,
) -> Option<T> {
    if !t.contains_key(key) {
        d.error(with_path(ids::MISSING_FIELD, &join(base, key)));
        return None;
    }
    get(t, key, base, d)
}

/// Like [`opt_enum`], but reports a missing field.
pub(crate) fn require_enum<T>(
    t: &Table,
    key: &str,
    base: &str,
    d: &mut Diag,
    parse: fn(&str) -> Option<T>,
) -> Option<T> {
    if !t.contains_key(key) {
        d.error(with_path(ids::MISSING_FIELD, &join(base, key)));
        return None;
    }
    opt_enum(t, key, base, d, parse)
}
