# core/tests/fixtures/invalid/format-version-missing.toml

## Whole file
A failing fixture: a minimal valid layout with one defect. The file has no `format_version`. The parser must reject it with `config-format-version-missing`, which the matching test in `core/tests/layout_settings.rs` checks.
