# layouts/latin.toml

The Latin layout (milestone 5d): the old Swarachakra's QWERTY screens in our model.

## [layout] (L3–L9)
ID `latin`, script `Latn`, left to right, swipe allowed. Its one word source, `en-words.txt` in `plain` format (one word per line), is the swipe-typing dictionary the user adds next to this file (`docs/gaps.md`, "Data the user adds"). There are no rings, so no slot count is needed.

## [defaults] and key tables (L11–L44)
Letters have no rings. `shift` opens the shifted screen for one letter, and a long-press locks it until shift is pressed again; it has no label, so the shell shows its own shift symbol. `symbols` (`123`) toggles the symbols screen. Backspace, space (long-press: next input method), enter and the globe (next layout) are action keys, none of them part of swipe paths.

## Screens (L46–L84)
`main` is QWERTY in the old rows: ten letters, nine, then shift, seven letters and backspace, and the bottom row of symbols, globe, space, full stop and enter. `shifted` is the same with capitals; it is written by hand until the case transform of milestone 5e can generate it. `symbols` has the digits, the old symbol rows, and a gap where the old page had a shift key for a "more symbols" mode that never existed (`docs/gaps.md`, item 11). The symbol rows are not swipeable.
