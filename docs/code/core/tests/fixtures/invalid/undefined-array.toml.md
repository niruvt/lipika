# core/tests/fixtures/invalid/undefined-array.toml

## Whole file
A failing fixture: a minimal valid layout with one defect. `[defaults]` names the array template `nope`, which does not exist. The parser must reject it with `layout-undefined-array`, which the matching test in `core/tests/layout_settings.rs` checks.
