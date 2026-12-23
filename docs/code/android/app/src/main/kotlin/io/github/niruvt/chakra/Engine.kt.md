# android/app/src/main/kotlin/io/github/niruvt/chakra/Engine.kt

The Kotlin face of the core: one `Engine` object per core engine.

## Codes (L1–L63)
The numbers of the C header that Kotlin needs: success, event kinds (including the emoji events and physical key events, used for the emoji panel's backspace), action kinds and field purposes. They must match `ffi/include/swarachakra.h`. `DELETE_SELECTION` (12) asks the shell to delete the selected text. `DISMISS` (17) closes a choice list. `SELECT_LAYOUT` (18) switches straight to a layout. `SHOW_LAYOUTS` (13) asks the shell to show its list of layouts.

## CoreException, Action, KeyPlace (L64–L70)
A failed call carries its status and the error list (JSON with message IDs and rendered texts). An action keeps its bytes and reads them as text when asked. A key place is a key ID with its rectangle in pixels.

## Read and load calls (L72–L141)
`conversionFocus` and `conversionResize` (J1) send the candidate bar's segment arrows. `layoutInfo` returns the headers of the loaded layouts (`sc_layout_info`), so the keyboard needs no second parse to find their data files. The learning calls load the encrypted store with its key, wipe it and send the day (`SetDay`). The emoji calls load the emoji list and names, choose a category, pick an emoji, start or end a search, close the screen, and send backspace as a physical key press for the panel's own ⌫. State, layout and warnings come back as JSON objects; the last error and spoken names as text; translations, speech sources, conversion tables, word sources and a compiled lexicon go in as bytes, and the compiled lexicon comes out as bytes.

## Events (L143–L199)
One method per event the shell sends: touches, cancel, timers, picking an element or a suggestion, the field context (text before the cursor, purpose, no-learning flag, and whether text is selected, as a tenth integer), the geometry of a screen (the area a chakra may use, the keyboard's centre as the optical centre, the chakra radius, every key's rectangle) and the wheel (start angle, per-key overrides, and the keys with shared empty slots, sent in the key-name list that `SetGeometry` uses). They fill the nine (for the context ten) integers and ten floats `bridge.c` expects. `dismiss` sends `Dismiss` with its time. `selectLayout` sends the layout ID as the event text.

## close, send, checked (L201–L243)
`close` frees the engine once. `send` calls the bridge and reads the byte block back with a `ByteBuffer` in the device's byte order; a failed status throws `CoreException` with the engine's last error. `checked` does the same for JSON answers.

## companion (L245–L285)
`create` builds an engine; if creation failed it reads the errors, frees the error handle and throws. `tomlToJson` reads a shell configuration file through the core. `utf8` and `body` convert between strings and bytes. `checkPack` (P3) hands a pack's parts to the core's pack check, with the files in a fixed order, and returns the status code with the JSON answer (the accepted pack, or the errors with their English texts).
