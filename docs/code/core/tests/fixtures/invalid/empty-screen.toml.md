# core/tests/fixtures/invalid/empty-screen.toml

## Whole file
A failing fixture: a minimal valid layout with one defect. `[screen.extra]` exists but has no rows. The parser must reject it with `layout-empty-screen`, which the matching test in `core/tests/layout_settings.rs` checks.
