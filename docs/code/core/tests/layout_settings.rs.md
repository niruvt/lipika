# core/tests/layout_settings.rs

Acceptance tests 1–3 and 42 of spec §13. Files in `tests/` are integration tests: Cargo compiles each one as a separate program that uses the core crate exactly the way an outside user would. Every function marked `#[test]` is run by `cargo test`. A test fails when an `assert!` or `assert_eq!` (check that two values are equal) does not hold, or when it calls `panic!` (stop with an error).

## Imports, types and fixtures (L1–L12)
The tests reach the core through its public modules. Two short type names keep signatures readable. The four real fixtures are built into the test program with `include_bytes!`, which embeds a file's bytes at compile time, so the tests read no files at run time.

## Inline documents (L14–L118)
Small TOML documents written directly in the test file as raw strings (`r#"..."#`, where backslashes and quotes need no escaping). `MINIMAL` is the smallest valid layout, with `KEY` as a placeholder that tests replace. `PRECEDENCE` sets the ring and `swipeable` at the defaults, row and key levels, with two 4-slot templates. `TIES` has a 12-slot ring with no physical table. `SETTINGS` is the spec §4 example. `INSIDE_RANGE` and `OUTSIDE_RANGE` list settings values on both sides of every range boundary.

## Helpers (L120–L151)
`accept` and `accept_settings` parse and stop the test with the full error list if the file is rejected. `first_error` expects a rejection and returns the first message ID. `warning_ids` lists warning IDs. `assert_rejects` expects a layout to be rejected with a specific ID among its errors.

## Test 1: fixtures and models (L153–L215)
The English, Urdu and Kannada fixtures parse without warnings. The Marathi fixture warns only about its six direction ties: north and south for each of its three computed rings (the matra template, अ's ring and the quote ring). The Marathi model is checked in detail: the layout's 10 slots at −18°, the `append` matra template and its physical slots, अ typing its label with an inline `replace` ring whose slot 0 is empty, a consonant carrying a copy of the template, the quote key's own 2 slots at 90°, nukta opening its screen with `after_one`, and the backspace action. The Latin test checks an explicit 4-slot physical table and the `os` source. The Urdu test checks right-to-left text and that both arrangements exist.

## Test 1: precedence, NFC, ties; test 42 (L217–L263)
`attribute_precedence_key_row_defaults` checks each level: the row's ring beats the defaults', the key's `chakra = false` beats the row's, and `swipeable` comes from the row, the key or the defaults. `text_is_nfc_normalized` writes "e" + combining acute and expects the single character "é". `direction_ties_warn_and_go_clockwise` expects four tie warnings and the clockwise slots for a 12-slot ring. `visual_fields_are_rejected_and_rows_have_any_length` (test 42) shows `width` and `shade` are now unknown fields and a row of 30 keys loads without warnings.

## Test 1: one rejection per rule (L265–L321)
One test per rejection rule of spec §3.5, each loading its own fixture from `core/tests/fixtures/invalid/` and expecting its message ID: unknown field, undefined key, undefined screen, undefined ring template, ring length, empty row, empty screen and invalid enum value. The size rule uses a generated file instead of a committed 1 MiB one: the Marathi fixture padded with spaces to exactly the limit still parses, and one more byte is rejected.

## Settings (L323–L373)
The spec example parses into the expected values. An otherwise empty settings file equals the defaults, with privacy switches off, a 400 ms long-press, no layout order and every layout enabled. The example also sets the long-press delay, the layout order and the enabled layouts. Every boundary value in `INSIDE_RANGE` is accepted, and every value in `OUTSIDE_RANGE` is rejected as out of range. The ranges include the long-press delay (200–1500 ms). Unknown fields, an unknown backspace mode in a layout's settings and an oversized file are rejected.

## Test 2: format_version (L375–L389)
For both layouts and settings, a missing `format_version` and an unsupported one are rejected, each with its own message.

## Test 3: IPA (L391–L416)
`ipa_is_optional_and_changes_nothing` cuts the Marathi fixture just before `[ipa]` (which must stay its last table), parses both versions, and compares them: once the IPA map is cleared from the full version, the two layouts and their warnings are identical. `ipa_for_absent_text_warns` appends an entry for text the layout cannot produce. The file still loads, with exactly one IPA warning, naming that text.
