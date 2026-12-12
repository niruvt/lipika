# core/tests/fixtures/invalid/invalid-enum.toml

## Whole file
A failing fixture: a minimal valid layout with one defect. `direction = "up"` is not one of `ltr` or `rtl`. The parser must reject it with `config-invalid-value`, which the matching test in `core/tests/layout_settings.rs` checks.
