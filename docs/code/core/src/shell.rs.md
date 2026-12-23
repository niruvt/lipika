# core/src/shell.rs

## read_shell_config (L9–L18)
Reads a shell's own TOML file (geometry, sizes, a pack's `android.toml`, a pack manifest) with the same size, UTF-8 and syntax checks as every other file the core reads: at most 1 MiB. `format_version` is optional here (R1): if present it must be 1, if absent the file is read as it is, since placement files and pack manifests carry a `version` instead. The core does not interpret the file; shells such as Android, which have no TOML reader, get it back as JSON through `lp_toml_to_json` (user decision, A1).
