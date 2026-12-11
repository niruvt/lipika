# layouts/en.toml

The Latin (English) fixture.

## [layout] (L3–L9)
Latin script, left to right, swipe allowed, one word source.

## [defaults] and [chakra.latin_marks] (L11–L17)
A 4-direction chakra with accented letters as placeholders. With only 4 directions the diagonals would tie between two slots, so an explicit physical map assigns every direction a slot, and the file loads without warnings.

## Key tables (L19–L40)
Shift opens the `shifted` screen for one key, and the rest are action keys (backspace, next layout, space, enter), all without a chakra.

## Screens (L42–L64)
A QWERTY `main` screen and its upper-case `shifted` twin. Every row stays under the width warning.

## [physical] (L66–L67)
Characters come from the operating system's keyboard layout.
