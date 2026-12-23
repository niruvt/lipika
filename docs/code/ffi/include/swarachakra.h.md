# ffi/include/swarachakra.h

The C header for the ABI, written by hand (user decision, M11) and checked by CI with `ffi/tests/c/smoke.c`. Its contents mirror `ffi/src/lib.rs` and `ffi/src/types.rs` exactly; change both together.

## Guards and codes (L1–L72)
The usual include guard and `extern "C"` for C++ callers. The status codes, the user-data key size, and the numbers for event kinds, physical keys, modifier bits, action kinds and "no compass element". `SC_ACTION_DELETE_SELECTION` is 12. `SC_EVENT_DISMISS` is 17. `SC_EVENT_SELECT_LAYOUT` is 18. `SC_ACTION_SHOW_LAYOUTS` is 13.

## Types (L74–L151)
`ScEngine` is opaque: C only ever holds a pointer to it. The structs (`ScStr`, `ScBuffer`, `ScPoint`, `ScRect`, the key entries, `ScEvent`, `ScAction`) have the same fields in the same order and with the same sizes as their Rust twins; booleans are `uint8_t`. `ScEvent.has_selection` follows `no_learning`; `share_empty` and its length end `ScEvent`.

## Functions (L153–L191)
Every `sc_` function with its parameters. Strings and bytes go in as `ScStr`; strings come out as `ScStr` valid until the next call on the engine; buffers come out as `ScBuffer` and are freed with `sc_free_buffer`. Every function except the two freeing ones returns a status code. `sc_toml_to_json` and `sc_check_pack` need no engine; `sc_check_pack` takes the pack's files as parallel path and content lists and the trusted keys as 32-byte public keys in a row. `sc_layout_info` gives the headers of all loaded layouts as JSON. J1 adds the event kinds `SC_EVENT_CONVERSION_FOCUS` (19) and `SC_EVENT_CONVERSION_RESIZE` (20), which take their direction in `index`.
