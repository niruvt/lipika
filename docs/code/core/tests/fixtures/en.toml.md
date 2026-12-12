# core/tests/fixtures/en.toml

The Latin (English) fixture.

## [layout] (L3–L9)
Latin script, left to right, swipe allowed, one word source.

## [defaults] and [array.latin_marks] (L11–L15)
Every key gets a 4-element array with accented letters as placeholders.

## Key tables (L17–L35)
Shift opens the `shifted` screen for one key (`after_one`, the default); the rest are action keys (backspace, next layout, space, enter), all without an array.

## Screens (L37–L41)
A QWERTY `main` screen and its upper-case `shifted` twin, each a set of keys.

## [physical] (L43–L44)
Characters come from the operating system's keyboard layout.
