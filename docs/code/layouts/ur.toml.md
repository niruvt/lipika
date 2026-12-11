# layouts/ur.toml

The Urdu fixture, for a layout with both modes (spec §3.3). Ring contents and arrangements are placeholders.

## [layout] (L3–L9)
Arabic script, right to left, swipe allowed.

## [defaults] and [chakra.arab_harakat] (L11–L16)
An 8-direction chakra of Arabic vowel marks as the default for every key.

## Key tables (L18–L31)
Space, backspace and enter.

## screen.main (L33–L40)
The chakra-mode arrangement.

## swipe_screen.main (L42–L49)
The swipe-mode arrangement, used instead of `screen.*` when the user turns swipe on. In swipe mode, chakra attributes are ignored.
