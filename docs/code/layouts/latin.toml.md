# layouts/latin.toml

The Latin layout (milestones 5d and its follow-up): the old Swarachakra's QWERTY screens in our model. It lists which keys each screen has and what they type; placement is the shell's.

## [layout] (L3–L10)
ID `latin`, script `Latn`, left to right, swipe allowed. Its one word source, `en-words.txt` in `plain` format (one word per line), is the swipe-typing dictionary the user adds next to this file (`docs/gaps.md`, "Data the user adds"). `languages = ["en"]` names the languages whose CLDR exemplar characters the coverage check looks for (spec §3.1d).

## [defaults] and key tables (L12–L45)
Letters have no arrays. `shift` opens the shifted screen for one letter (`after_one`, the default), and a long-press locks it until shift is pressed again; it has no label, so the shell shows its own shift symbol. `symbols` (`123`) toggles the symbols screen. Backspace, space (long-press: next input method), enter and the globe (next layout) are action keys, none of them part of swipe paths.

## Screens (L47–L56)
`main` holds the QWERTY letters, shift, backspace, symbols, globe, space, full stop and enter. `shifted` is generated from `main` with `transform = "uppercase"`: every letter becomes its capital and records its lower-case key as its source, while keys without case stay as they are. `symbols` has the digits and the old symbols; its keys are not swipeable.
