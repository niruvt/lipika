# core/tests/fixtures/invalid/array-length.toml

## Whole file
A failing fixture: a minimal valid layout with one defect. The default array template `short` has a single element, fewer than the two an array needs. The parser must reject it with `layout-array-length`, which the matching test in `core/tests/layout_settings.rs` checks.
