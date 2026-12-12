# core/tests/fixtures/invalid/undefined-key.toml

## Whole file
A failing fixture: a minimal valid layout with one defect. The main screen refers to `@missing`, but there is no `[key.missing]` table. The parser must reject it with `layout-undefined-key`, which the matching test in `core/tests/layout_settings.rs` checks.
