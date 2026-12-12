# ffi/tests/abi.rs

Acceptance test 33 (spec §11–§13) and a walk through the whole ABI, calling the `sc_` functions from Rust exactly as C would.

## Imports, constants and helpers (L1–L108)
A small layout with `a`, `b` and backspace. `s` wraps bytes as an `ScStr`; `read` copies a returned `ScStr` into a Rust string; `new_engine` and `good` create engines; `error_ids` reads the last error as JSON, checks that every message has a rendered text, and lists the IDs; `blank_event` fills every field of an event; `send` passes an event and collects the returned actions.

## inputs_over_every_limit_are_errors (L110–L169)
Test 33. A master file, layout and settings file one byte over their limits each give an engine handle without an engine, with `config-file-too-large`, and other calls on it answer "no engine". On a working engine, an oversized word source, translation catalog and speech source are refused the same way, a 64 MiB lump of junk as a compiled lexicon is refused as damaged, and text before the cursor far over 256 characters is accepted without trouble. Nothing panics.

## bad_arguments_are_errors_not_crashes (L171–L231)
Null engine and output pointers, a non-empty string with a null pointer, invalid UTF-8, an unknown format name, an unknown event kind, numpad digit 0, a null user-data key and message arguments that are not a JSON object each give their status code and message. An unknown layout gives the core's own error. The Unicode version is readable, and freeing a null engine is harmless.

## the_api_works_through_the_abi (L233–L354)
Geometry and a tap on `b` commit `b`. State, layout, backspace modes and warnings come back as JSON with the expected content. A word source gives completions; its compiled cache loads into a second engine with the same result. Backspace's spoken name, a rendered message with an argument, and the user-data stubs work as documented.
