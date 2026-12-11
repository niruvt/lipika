//! Size limits for inputs (spec §11).

/// Maximum size of a layout file in bytes (1 MiB).
pub const LAYOUT_FILE_MAX_BYTES: usize = 1024 * 1024;

/// Maximum size of a settings file in bytes (64 KiB).
pub const SETTINGS_FILE_MAX_BYTES: usize = 64 * 1024;
