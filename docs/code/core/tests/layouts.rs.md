# core/tests/layouts.rs

Tests for the real layouts of milestone 5d: every layout and the master file validate, and every script types its letters.

## Files and constants (L1–L34)
The master file and every layout file are built into the test program with `include_bytes!`, each with its id. A one-layout master file, empty settings, and a 100-pixel key grid inside a keyboard area large enough for nine rows complete the setup. Marathi and Hindi are separate files, and Japanese and Korean are included (thirteen layouts); the bundled-dictionary test loads word sources only, so the Japanese conversion dictionary is checked in `l1.rs`.

## Script and SCRIPTS (L36–L148)
For each Indic layout, what a smoke test needs: the first consonant, the i vowel sign (element 2 of its array), the vowel key's ID and its aa vowel (element 1), the trakar screen's name with the trakar form of the first consonant for the scripts that have one, the symbols screen's name, and the script's digit one. Screen names are in each layout's own language where a native speaker confirmed them, and English otherwise. Marathi and Hindi share the same per-script facts.

## Helpers (L150–L217)
`file` finds a layout's bytes by id. `engine` creates an engine or fails the test. `add_geometry` reports a screen as a grid of squares, eleven per row in listed order. `swipe` finds a key by its ID on the active screen, presses it, optionally slides 50 pixels at an angle (clockwise from up), releases, and returns what was committed. No `SetWheel` is sent, so wheels start at 0°, the original orientation.

## every_layout_and_the_master_file_validate (L219–L248)
All ten layouts load together through the master file without any warning, the first being Asomiya, the master file's first. Each file also parses on its own with its expected id. The layouts must also load without warnings, except coverage warnings, which are accepted (a layout may leave out rare exemplar characters on purpose): any other warning is grouped by file and message ID and listed compactly, so a failing run shows at once what to look at.

## every_indic_script_types_its_letters (L250–L270)
For each Indic script on its own: a tap on the first consonant types it; a swipe at 72° (element 2) types consonant + i sign; a swipe on the vowel key at 36° (element 1) types aa. Where a trakar screen exists, it has the trakar form of the first consonant, recording that consonant as its source. The symbols screen has a key for the script's own digit one.

## latin_types_and_shifts (L272–L282)
A tap on q types q; shift opens the shifted screen, where Q types Q, and the keyboard returns to `main`.

## the_unicode_names_load_and_name_marks (L284–L292)
The generated `speech/und.tsv` (included as `UNICODE_NAMES` among the constants) loads into an engine with all layouts without errors and within the size limit; a lone virama and ZWNJ are then spoken by their Unicode names, while a letter is still spoken as itself.

## the_bundled_dictionaries_load_into_their_layouts (L291–L322)
Every dictionary a layout names in `word_sources` is read from its pack folder `packs/<id>/` (Latin's from `words/`, by `data_path`) and loaded into that layout's lexicon without error, and each leaves more than a thousand words the layout can type, so a dictionary for the wrong script or a broken file fails here. Each layout's `[inflection]` affix file is loaded too and must parse; with Marathi's dictionary and rules, घराला is a known word.

