# core/tests/fixtures/invalid/undefined-chakra.toml

## Whole file
A failing fixture: a minimal valid layout with one defect. `[defaults]` names the chakra template `nope`, which is not defined. The parser must reject it with `layout-undefined-chakra`, which the matching test in `core/tests/layout_settings.rs` checks.
