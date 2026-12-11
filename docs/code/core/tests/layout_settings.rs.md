# core/tests/layout_settings.rs

Acceptance tests 1–3 of spec §13. Files in `tests/` are integration tests: Cargo compiles each one as a separate program that uses the core crate exactly the way an outside user would. Every function marked `#[test]` is run by `cargo test`. A test fails when an `assert!` or `assert_eq!` (check that two values are equal) does not hold, or when it calls `panic!` (stop with an error).

## Imports, types and fixtures (L1–L11)
The tests reach the core through its public modules. Two short type names keep signatures readable. The three real fixtures are built into the test program with `include_bytes!`, which embeds a file's bytes at compile time, so the tests read no files at run time.

## Inline documents (L13–L108)
Small TOML documents written directly in the test file as raw strings (`r#"..."#`, where backslashes and quotes need no escaping). `MINIMAL` is the smallest valid layout, with `KEY` as a placeholder that tests replace. `PRECEDENCE` sets width, shade, chakra and swipeable at different levels. `TIES` has a 12-direction chakra with no physical map. `SETTINGS` is the spec §4 example. `INSIDE_RANGE` and `OUTSIDE_RANGE` list settings values on both sides of every range boundary.

## Helpers (L110–L141)
`accept` and `accept_settings` parse and stop the test with the full error list if the file is rejected. `first_error` expects a rejection and returns the first message ID. `warning_ids` lists warning IDs. `assert_rejects` expects a layout to be rejected with a specific ID among its errors.

## Test 1: fixtures and model (L143–L195)
All three fixtures parse with no warnings at all. The Marathi test checks the model in detail: header values, three word sources, the default 8-direction physical slots (direction *i* → slot *i*), a consonant inheriting the chakra from `[defaults]`, the vowel row's `chakra = false`, `@nukta` resolving to a key that opens the `nukta` screen with `after_one`, and the backspace action. The Latin test checks an explicit 4-direction physical map and the `os` source. The Urdu test checks right-to-left text and that both arrangements exist.

## Test 1: precedence, NFC, ties, wide rows (L197–L236)
`attribute_precedence_key_row_defaults` checks each level: the key's width beats the row's, which beats the defaults'. The row's shade beats the defaults'. The key's `chakra = false` beats the default chakra. Swipeable comes from the defaults. `text_is_nfc_normalized` writes "e" + combining acute and expects the single character "é". `direction_ties_warn_and_go_clockwise` expects four tie warnings and the clockwise slots for the 12-direction ring. `very_wide_row_warns` builds a row of 13 keys and expects exactly the row-width warning.

## Test 1: one rejection per rule (L238–L293)
One test per rejection rule of spec §3.5, each loading its own fixture from `layouts/invalid/` and expecting its message ID: unknown field, undefined key, undefined screen, undefined chakra, ring length, empty row, empty screen and invalid enum value. The size rule uses a generated file instead of a committed 1 MiB one: the Marathi fixture padded with spaces to exactly the limit still parses, and one more byte is rejected.

## Settings (L295–L342)
The spec example parses into the expected values. An otherwise empty settings file equals the defaults, with privacy switches off and grapheme backspace. Every boundary value in `INSIDE_RANGE` is accepted, and every value in `OUTSIDE_RANGE` is rejected as out of range. Unknown fields, an unknown backspace mode and an oversized file are rejected.

## Test 2: format_version (L344–L358)
For both layouts and settings, a missing `format_version` and an unsupported one are rejected, each with its own message.

## Test 3: IPA (L360–L382)
`ipa_is_optional_and_changes_nothing` cuts the Marathi fixture just before `[ipa]` (which must stay its last table), parses both versions, and compares them: once the IPA map is cleared from the full version, the two layouts and their warnings are identical. `ipa_for_absent_text_warns` appends an entry for text the layout cannot produce. The file still loads, with exactly one warning naming that text.
