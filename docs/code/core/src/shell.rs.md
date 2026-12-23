# core/src/shell.rs

## read_shell_config (L1–L11)
Reads a shell's own configuration file (geometry, colours, sizes) with the same checks as every other file the core reads: at most 1 MiB, UTF-8, valid TOML and `format_version = 1`. The core does not interpret it; shells such as Android, which have no TOML reader, get it back as JSON through `lp_toml_to_json` (user decision, A1).
