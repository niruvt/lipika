use toml::Value;

use crate::config::*;
use crate::limits::MASTER_FILE_MAX_BYTES;

use crate::message::{Message, Parsed};

pub const FORMAT_VERSION: i64 = 1;

const TOP_FIELDS: &[&str] = &["format_version", "layouts", "emoji"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Master {
    pub layouts: Vec<String>,
    pub emoji: bool,
}

pub fn parse_master(bytes: &[u8]) -> Result<Parsed<Master>, Vec<Message>> {
    let root = open(bytes, MASTER_FILE_MAX_BYTES, FORMAT_VERSION)?;
    let mut d = Diag::default();
    check_fields(&root, "", &[TOP_FIELDS], &mut d);
    let mut layouts = Vec::new();
    if let Some(list) = require(&root, "layouts", "", &mut d, opt_array) {
        if list.is_empty() {
            d.error(invalid_value("layouts".to_string(), ""));
        }
        for (i, v) in list.iter().enumerate() {
            match v {
                Value::String(name) if !name.is_empty() => layouts.push(name.clone()),
                Value::String(_) => d.error(invalid_value(index("layouts", i), "")),
                _ => d.error(invalid_type(index("layouts", i), "string")),
            }
        }
    }
    let emoji = opt_bool(&root, "emoji", "", &mut d).unwrap_or(true);
    if !d.errors.is_empty() {
        return Err(d.errors);
    }
    Ok(Parsed {
        value: Master { layouts, emoji },
        warnings: d.warnings,
    })
}
