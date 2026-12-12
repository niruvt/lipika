# core/tests/fixtures/en.toml

The Latin (English) fixture.

## [layout] (L3–L10)
Latin script, left to right, swipe allowed, rings of 4 slots, one word source.

## [defaults] and [chakra.latin_marks] (L12–L17)
A 4-slot ring with accented letters as placeholders. With only 4 slots the diagonals would tie between two slots, so an explicit physical table assigns every direction a slot, and the file loads without warnings.

## Key tables (L19–L37)
Shift opens the `shifted` screen for one key; the rest are action keys (backspace, next layout, space, enter), all without a ring.

## Screens (L39–L61)
A QWERTY `main` screen and its upper-case `shifted` twin.

## [physical] (L63–L64)
Characters come from the operating system's keyboard layout.
