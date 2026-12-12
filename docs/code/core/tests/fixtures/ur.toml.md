# core/tests/fixtures/ur.toml

The Urdu fixture, with both arrangements.

## [layout] (L3–L9)
Arabic script, right to left, swipe allowed.

## [defaults] and [array.arab_harakat] (L11–L15)
Every key gets an 8-element array of Arabic vowel marks (harakat).

## Key tables (L17–L27)
Space, backspace and enter, as action keys without an array.

## Screens (L29–L34)
The chakra arrangement `screen.main` and the swipe arrangement `swipe_screen.main` hold different letters, so a test can tell which one is in use.
