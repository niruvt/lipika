# packs/english/layout.toml

The English layout (Latin script; milestones 5d and its follow-up): the old Swarachakra's QWERTY screens in our model. It lists which keys each screen has and what they type; placement is the shell's. Line 1, `version = N`, is the pack's version, shared by every hand-written file of the pack (spec §3.1g); the core ignores it.

## [layout] (L4–L12)
ID `english`, name English, short name `En` (shown where the shell needs a small sign for the layout; Latin-script layouts name their language this way), script `Latn`, left to right, swipe allowed. Its one word source is `en-freq.txt.gz` under `imported/`, an English frequency list (its source is listed in `pack.toml`). `languages = ["en"]` names the languages whose CLDR exemplar characters the coverage check looks for (spec §3.1d).

## [defaults] and key tables (L14–L57)
Letters have no arrays. `shift` opens the shifted screen for one letter (`after_one`, the default), and a long-press locks it until shift is pressed again; it has no label, so the shell shows its own shift symbol. `symbols` (`123`) toggles the symbols screen. Backspace, space (long-press: the list of layouts, `ShowLayouts`), enter, the globe (next layout) and the emoji key are action keys, none of them part of swipe paths. The shell places the emoji key at the left end of the space bar, as wide as the globe key (user decision, M8c).

## Screens (L59–L68)
`main` holds the QWERTY letters, shift, backspace, symbols, emoji, the previous-layout arrow, space, the next-layout arrow (`globe`), full stop and enter, in the order the shell's QWERTY grid places them. `shifted` is generated from `main` with `transform = "uppercase"`: every letter becomes its capital and records its lower-case key as its source, while keys without case stay as they are. `symbols` has the digits and the old symbols; its keys are not swipeable.
