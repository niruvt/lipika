# core/tests/layouts.rs

Tests for the real layouts of milestone 5d: every layout and the master file validate, and every script types its letters.

## Files and constants (L1–L32)
The master file and the ten layout files are built into the test program with `include_bytes!`, each with its id. A one-layout master file, empty settings, and a 100-pixel key grid inside a keyboard area large enough for nine rows complete the setup.

## Script and SCRIPTS (L34–L136)
For each Indic layout, what a smoke test needs: the first consonant, the i vowel sign (element 2 of its array), the vowel key's ID and its aa vowel (element 1), the trakar screen's name with the trakar form of the first consonant for the scripts that have one, the symbols screen's name, and the script's digit one. Screen names are in each layout's own language where a native speaker confirmed them, and English otherwise.

## Helpers (L138–L205)
`file` finds a layout's bytes by id. `engine` creates an engine or fails the test. `add_geometry` reports a screen as a grid of squares, eleven per row in listed order. `swipe` finds a key by its ID on the active screen, presses it, optionally slides 50 pixels at an angle (clockwise from up), releases, and returns what was committed. No `SetWheel` is sent, so wheels start at 0°, the original orientation.

## every_layout_and_the_master_file_validate (L207–L233)
All ten layouts load together through the master file without any warning, the first being Asomiya, the master file's first. Each file also parses on its own with its expected id. The layouts must also load without warnings: any warning is grouped by file and message ID and listed compactly (key, character, language or text), so a failing run shows at once which characters to look at.

## every_indic_script_types_its_letters (L235–L255)
For each Indic script on its own: a tap on the first consonant types it; a swipe at 72° (element 2) types consonant + i sign; a swipe on the vowel key at 36° (element 1) types aa. Where a trakar screen exists, it has the trakar form of the first consonant, recording that consonant as its source. The symbols screen has a key for the script's own digit one.

## latin_types_and_shifts (L257–L267)
A tap on q types q; shift opens the shifted screen, where Q types Q, and the keyboard returns to `main`.
