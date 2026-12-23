# ffi/src/types.rs

The C structs of the ABI and their conversion to and from the core's types. `#[repr(C)]` tells Rust to lay a struct out exactly as a C compiler would, so the header in `ffi/include/swarachakra.h` can describe the same memory.

## Codes (L1–L57)
Numbers for event kinds (including the four emoji-screen events, `ConversionFocus` and `ConversionResize` (J1; `index` 1 means forward or grow), and `SetDay`, whose day is the `value` field), physical keys, modifier bits, action kinds, and "no element" in a compass entry. C has no Rust enums with data, so each kind is a number and the struct carries the fields any kind may need. `SC_ACTION_DELETE_SELECTION` is 12. `SC_EVENT_DISMISS` is 17. `SC_EVENT_SELECT_LAYOUT` is 18. `SC_ACTION_SHOW_LAYOUTS` is 13.

## ScStr and ScBuffer (L59–L88)
`ScStr` is a borrowed piece of UTF-8 or bytes: a pointer and a length, owned by whoever made it. `ScBuffer` is memory this library hands over; its capacity is kept so it can be freed correctly.

## Geometry and wheel entries (L90–L128)
A point, a rectangle, and the per-key lists of `SetGeometry` and `SetWheel`: a key's rectangle, a key's start-angle override, and a key's compass (element per direction, −1 for none).

## ScEvent and ScAction (L130–L168)
One flat struct for every event, read according to `kind`: touches use `id`, `x`, `y` and `t`; `text` is the screen, key, physical key code or text before the cursor; `index` the element or suggestion; `phys`, `value` and `mods` describe a physical key; `purpose` and `no_learning` a text field. Booleans are bytes, since any non-zero byte is safe to read as "true" while a Rust `bool` must be exactly 0 or 1. An action has a kind, a feedback code, a timer time and a text (also used for the bytes of `SaveUserData`). `has_selection` (one byte, after `no_learning`, filling what was padding, so the struct keeps its size) says whether the app has text selected. For `SetWheel`, `share_empty` and `share_empty_len` (the last fields) list the key IDs whose empty elements give their angle to their neighbours.

## Bad, arg_bytes, arg_text, list (L170–L204)
`list` is shared with `sc_check_pack`, which reads its file and key lists with it.
Reading caller memory safely. An empty `ScStr` is fine even with a null pointer; a non-empty one with a null pointer is `Null`, text that is not UTF-8 is `Utf8`, and an impossible value is `Value`, each with the argument's name for the error message.

## rect, slot, small (L206–L224)
Small conversions: a rectangle, a compass entry (−1 is none, other values must fit a byte), and a number that must fit a byte.

## event and phys (L226–L369)
Builds the core's `Event` from the C struct. Lists are copied into owned Rust values, so nothing points into caller memory after the call. An unknown kind, physical key, arrow direction, numpad digit (only 1–9), code point or field purpose is an invalid argument rather than a guess. A context event carries `has_selection` through. `SC_EVENT_DISMISS` becomes `Dismiss` with the event time. `SC_EVENT_SELECT_LAYOUT` becomes `SelectLayout`, with the layout ID as the event text. `SetWheel` also copies the `share_empty` key IDs.

## mods and purpose (L371–L391)
Modifier bits to the four flags, and the field purpose number to its kind.

## action (L393–L429)
The C form of one action. Its text points into the action kept in the engine handle, so it stays valid until the next call. `DeleteSelection` becomes `SC_ACTION_DELETE_SELECTION`. `ShowLayouts` becomes `SC_ACTION_SHOW_LAYOUTS`.
