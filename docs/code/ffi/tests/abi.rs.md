# ffi/tests/abi.rs

Acceptance test 33 (spec §11–§13) and a walk through the whole ABI, calling the `lp_` functions from Rust exactly as C would.

## Imports, constants and helpers (L1–L127)
A small layout with `a`, `b` and backspace, the Android hive configuration and every layout file. `s` wraps bytes as an `ScStr`; `read` copies a returned `ScStr` into a Rust string; `new_engine` and `good` create engines; `error_ids` reads the last error as JSON, checks that every message has a rendered text, and lists the IDs; `blank_event` fills every field of an event (no shared wheel keys); `send` passes an event and collects the returned actions. The layout files include Marathi and Hindi separately, and Japanese and Korean (thirteen layouts), so the hive test checks their placements too.

## inputs_over_every_limit_are_errors (L129–L188)
Test 33. A master file, layout and settings file one byte over their limits each give an engine handle without an engine, with `config-file-too-large`, and other calls on it answer "no engine". On a working engine, an oversized word source, translation catalog and speech source are refused the same way, a 64 MiB lump of junk as a compiled lexicon is refused as damaged, and text before the cursor far over 256 characters is accepted without trouble. Nothing panics.

## bad_arguments_are_errors_not_crashes (L190–L250)
Null engine and output pointers, a non-empty string with a null pointer, invalid UTF-8, an unknown format name, an unknown event kind, numpad digit 0, a null user-data key and message arguments that are not a JSON object each give their status code and message. An unknown layout gives the core's own error. The Unicode version is readable, and freeing a null engine is harmless.

## the_api_works_through_the_abi (L252–L378)
Geometry and a tap on `b` commit `b`. State, layout, layout headers (`lp_layout_info`, with the layout's ID, short name and word sources), backspace modes and warnings come back as JSON with the expected content. A word source gives completions; its compiled cache loads into a second engine with the same result. Backspace's spoken name, a rendered message with an argument, and the user-data stubs work as documented.

## toml_converts_to_json (L380–L408)
`lp_toml_to_json` turns a small shell file into JSON and a broken one into an error list naming `config-toml-syntax`.

## the_android_hive_places_existing_keys (L410–L429)
Checks the generated `hive.toml` against the layouts: it has a placement for every layout, and every key on each layout's main and symbols screen, the layout arrows included, has exactly one slot, all naming keys that exist. A layout change that the hive file does not follow fails here, before it reaches a phone. The globe key (`next_layout`) is not counted: the Android shell has no globe key since A4.
