#![forbid(unsafe_code)]

mod config;
pub mod conversion;

pub mod emoji;
pub mod engine;
pub mod i18n;
pub mod lattice;
pub mod layout;
pub mod learn;
pub mod lexicon;
pub mod limits;
pub mod master;
pub mod message;
pub mod pack;
pub mod settings;
pub mod shell;
pub mod speech;
pub mod state;
pub mod text;

pub use engine::{Action, Engine, Event};
pub use i18n::Translations;
pub use layout::parse_layout;
pub use message::{Message, Parsed};
pub use settings::parse_settings;
pub use text::unicode_version;
