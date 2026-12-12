# core/tests/fixtures/ur.toml

The Urdu fixture, for a layout with both modes (spec §3.3). Ring contents and arrangements are placeholders.

## [layout] (L3–L10)
Arabic script, right to left, swipe allowed, rings of 8 slots.

## [defaults] and [chakra.arab_harakat] (L12–L16)
An 8-slot ring of Arabic vowel marks as the default for every key.

## Key tables (L18–L28)
Space, backspace and enter.

## screen.main (L30–L37)
The chakra-mode arrangement.

## swipe_screen.main (L39–L46)
The swipe-mode arrangement, used instead of `screen.*` when the user turns swipe on. In swipe mode, rings are ignored.
