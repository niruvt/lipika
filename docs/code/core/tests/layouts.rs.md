# core/tests/layouts.rs

Tests for the real layouts of milestone 5d: every layout and the master file validate, and every script types its letters.

## Files and constants (L1–L30)
The master file and the ten layout files are built into the test program with `include_bytes!`, each with its id. A one-layout master file, empty settings, and a 100-pixel key grid inside a keyboard area large enough for nine rows complete the setup.

## Script and SCRIPTS (L32–L114)
For each Indic layout, the texts a smoke test expects: the first consonant, the i vowel sign (slot 2 of its ring), the aa vowel (slot 1 of the vowel key's ring), the trakar form of the first consonant for the scripts that have a trakar screen, and the script's digit one.

## Helpers (L116–L182)
`file` finds a layout's bytes by id. `engine` creates an engine or fails the test. `add_geometry` reports a screen as a grid of squares. `swipe` presses a key, optionally slides 50 pixels at an angle (clockwise from up), releases, and returns what was committed.

## every_layout_and_the_master_file_validate (L184–L198)
All ten layouts load together through the master file, the first being Asomiya, the master file's first. The only warnings allowed are direction ties (`docs/gaps.md`, item 5). Each file also parses on its own with its expected id.

## every_indic_script_types_its_letters (L200–L222)
For each Indic script on its own: a tap on the first consonant types it; a swipe at 72° (slot 2) types consonant + i sign; a swipe on the vowel key at 36° (slot 1) types aa. Where a trakar screen exists, its second key on the first row is the trakar form of the first consonant, in place. The symbols screen holds the script's own digit one beside the ASCII digits.

## latin_types_and_shifts (L224–L234)
A tap on q types q; shift opens the shifted screen, where the same position types Q, and the keyboard returns to `main`.
