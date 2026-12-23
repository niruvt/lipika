use toml::{Table, Value};

use crate::config;
use crate::limits::SHELL_CONFIG_MAX_BYTES;
use crate::message::{ids, Message};

pub const SHELL_FORMAT_VERSION: i64 = 1;

pub fn read_shell_config(bytes: &[u8]) -> Result<Table, Vec<Message>> {
    let root = config::load(bytes, SHELL_CONFIG_MAX_BYTES).map_err(|m| vec![m])?;
    match root.get("format_version") {
        None => Ok(root),
        Some(Value::Integer(v)) if *v == SHELL_FORMAT_VERSION => Ok(root),
        Some(v) => Err(vec![
            Message::new(ids::FORMAT_VERSION_UNSUPPORTED).arg("version", v)
        ]),
    }
}
