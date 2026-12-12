# core/tests/fixtures/invalid/format-version-unknown.toml

## Whole file
A failing fixture: a minimal valid layout with one defect. `format_version = 2` is not a supported version. The parser must reject it with `config-format-version-unsupported`, which the matching test in `core/tests/layout_settings.rs` checks.
