# core/tests/fixtures/invalid/duplicate-key.toml

## Whole file
A failing fixture: a minimal valid layout with one defect. The main screen lists `a` twice, so two keys would have the same ID on one screen. The parser must reject it with `layout-duplicate-key`, which the matching test in `core/tests/layout_settings.rs` checks.
