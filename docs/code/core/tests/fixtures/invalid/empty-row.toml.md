# core/tests/fixtures/invalid/empty-row.toml

## Whole file
A failing fixture: a minimal valid layout with one defect. The second row of `main` has an empty `keys` list. The parser must reject it with `layout-empty-row`, which the matching test in `core/tests/layout_settings.rs` checks.
