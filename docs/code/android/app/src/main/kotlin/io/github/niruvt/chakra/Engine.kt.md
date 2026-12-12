# android/app/src/main/kotlin/io/github/niruvt/chakra/Engine.kt

The Kotlin face of the core: one `Engine` object per core engine.

## Codes (L1–L47)
The numbers of the C header that Kotlin needs: success, event kinds, action kinds and field purposes. They must match `ffi/include/swarachakra.h`.

## CoreException, Action, KeyPlace (L49–L55)
A failed call carries its status and the error list (JSON with message IDs and rendered texts). An action keeps its bytes and reads them as text when asked. A key place is a key ID with its rectangle in pixels.

## Read and load calls (L57–L88)
State, layout and warnings come back as JSON objects; the last error and spoken names as text; translations, speech sources, conversion tables, word sources and a compiled lexicon go in as bytes, and the compiled lexicon comes out as bytes.

## Events (L90–L137)
One method per event the shell sends: touches, cancel, timers, picking an element or a suggestion, the field context (text before the cursor, purpose, no-learning flag), the geometry of a screen (keyboard rectangle with its centre as the optical centre, the chakra radius, every key's rectangle) and the wheel (start angle and per-key overrides). All of them fill the same nine integers and ten floats `bridge.c` expects.

## close, send, checked (L139–L181)
`close` frees the engine once. `send` calls the bridge and reads the byte block back with a `ByteBuffer` in the device's byte order; a failed status throws `CoreException` with the engine's last error. `checked` does the same for JSON answers.

## companion (L183–L210)
`create` builds an engine; if creation failed it reads the errors, frees the error handle and throws. `tomlToJson` reads a shell configuration file through the core. `utf8` and `body` convert between strings and bytes.
