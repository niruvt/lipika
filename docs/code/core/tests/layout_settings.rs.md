# core/tests/layout_settings.rs

Acceptance tests 1–3 and 42 of spec §13. Files in `tests/` are integration tests: Cargo compiles each one as a separate program that uses the core crate exactly the way an outside user would. Every function marked `#[test]` is run by `cargo test`. A test fails when an `assert!` or `assert_eq!` (check that two values are equal) does not hold, or when it calls `panic!` (stop with an error).

## Imports, types and fixtures (L1–L12)
The tests reach the core through its public modules. Two short type names keep signatures readable. The four real fixtures are built into the test program with `include_bytes!`, which embeds a file's bytes at compile time, so the tests read no files at run time.

## Inline documents (L14–L95)
Small TOML documents written directly in the test file as raw strings (`r#"..."#`, where backslashes and quotes need no escaping). `MINIMAL` is the smallest valid layout, with `KEY` as a placeholder that tests replace. `PRECEDENCE` sets the ring and `swipeable` at the defaults, row and key levels, with two 4-slot templates. `TIES` has a 12-slot ring with no physical table. `SETTINGS` is the spec §4 example. `INSIDE_RANGE` and `OUTSIDE_RANGE` list settings values on both sides of every range boundary.

## Helpers (L97–L128)
`accept` and `accept_settings` parse and stop the test with the full error list if the file is rejected. `first_error` expects a rejection and returns the first message ID. `warning_ids` lists warning IDs. `assert_rejects` expects a layout to be rejected with a specific ID among its errors.

## Test 1: fixtures and models (L130–L187)
All four fixtures parse without warnings. The Marathi model is checked in detail, with keys found by ID: the `append` matra template with ten elements, अ typing its label with an inline `replace` array whose element 0 is empty, a consonant carrying a copy of the template, the quote key's own 2 elements, nukta opening its screen with the default `after_one`, and the backspace action. The Latin test checks the array template and the `os` source. The Urdu test checks right-to-left text and that both arrangements exist.

## Test 1: precedence and NFC; test 42 (L189–L238)
Attribute precedence holds as key > screen > defaults: on a screen that sets array `d`, key `a` gets `d`, the key table `k` turns its array off, and a key on another screen falls back to the default `c`; `swipeable` follows the same order. Text is normalized: e + combining acute becomes é, both as the key's text and as its ID. Test 42: `width`, `shade` and old-style rows are rejected as unknown fields, `@gap` is an undefined key, and listing the same keys in another order gives the same set of key IDs.

## Test 1: one rejection per rule (L240–L295)
One test per rejection rule of spec §3.5, each loading its own fixture from `core/tests/fixtures/invalid/` and expecting its message ID: unknown field, undefined key, undefined screen, undefined array template, array length, duplicate key ID, empty screen and invalid enum value. The size rule uses a generated file instead of a committed 1 MiB one: the Marathi fixture padded with spaces to exactly the limit still parses, and one more byte is rejected.

## Settings (L297–L347)
The spec example parses into the expected values. An otherwise empty settings file equals the defaults, with privacy switches off, a 400 ms long-press, no layout order and every layout enabled. The example also sets the long-press delay, the layout order and the enabled layouts. Every boundary value in `INSIDE_RANGE` is accepted, and every value in `OUTSIDE_RANGE` is rejected as out of range. The ranges include the long-press delay (200–1500 ms). Unknown fields, an unknown backspace mode in a layout's settings and an oversized file are rejected.

## Test 2: format_version (L349–L364)
For both layouts and settings, a missing `format_version` and an unsupported one are rejected, each with its own message.

## Test 3: IPA (L365–L391)
`ipa_is_optional_and_changes_nothing` cuts the Marathi fixture just before `[ipa]` (which must stay its last table), parses both versions, and compares them: once the IPA map is cleared from the full version, the two layouts and their warnings are identical. `ipa_for_absent_text_warns` appends an entry for text the layout cannot produce. The file still loads, with exactly one IPA warning, naming that text.
