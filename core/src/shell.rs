use toml::Table;

use crate::config;
use crate::limits::SHELL_CONFIG_MAX_BYTES;
use crate::message::Message;

pub const SHELL_FORMAT_VERSION: i64 = 1;

pub fn read_shell_config(bytes: &[u8]) -> Result<Table, Vec<Message>> {
    config::open(bytes, SHELL_CONFIG_MAX_BYTES, SHELL_FORMAT_VERSION)
}
