#![forbid(unsafe_code)]

mod config;

pub mod layout;
pub mod limits;
pub mod message;
pub mod settings;

pub use layout::parse_layout;
pub use message::{Message, Parsed};
pub use settings::parse_settings;
