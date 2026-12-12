# core/tests/fixtures/invalid/ring-length.toml

## Whole file
A failing fixture: a minimal valid layout with one defect. The chakra `short` declares 8 directions but its ring has 3 entries. The parser must reject it with `layout-ring-length`, which the matching test in `core/tests/layout_settings.rs` checks.
