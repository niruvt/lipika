# core/tests/fixtures/invalid/undefined-screen.toml

## Whole file
A failing fixture: a minimal valid layout with one defect. `[key.go]` opens the screen `nowhere`, which does not exist. The parser must reject it with `layout-undefined-screen`, which the matching test in `core/tests/layout_settings.rs` checks.
