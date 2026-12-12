# core/tests/fixtures/invalid/unknown-field.toml

## Whole file
A failing fixture: a minimal valid layout with one defect. `[layout]` contains `colour`, which is not a layout field. The parser must reject it with `config-unknown-field`, which the matching test in `core/tests/layout_settings.rs` checks.
