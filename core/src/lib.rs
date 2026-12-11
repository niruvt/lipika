//! Swarachakra core: keyboard logic with no knowledge of any operating system.
//!
//! The core does no I/O, uses no threads, clock or global state, and contains
//! no `unsafe` code. Shells pass in bytes and events; the core returns models,
//! actions and message IDs.

#![forbid(unsafe_code)]

mod config;

pub mod layout;
pub mod limits;
pub mod message;
pub mod settings;

pub use layout::parse_layout;
pub use message::{Message, Parsed};
pub use settings::parse_settings;
