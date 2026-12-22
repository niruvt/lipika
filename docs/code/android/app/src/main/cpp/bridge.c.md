# android/app/src/main/cpp/bridge.c

The JNI glue (user decision, A1): Java and Kotlin can only call C through JNI, Android's foreign-function interface, so this file turns JNI calls into calls of the C ABI in `ffi/include/swarachakra.h`. It keeps no state; every text crosses as UTF-8 bytes, never as Java strings, so characters outside the Basic Multilingual Plane arrive unchanged.

## Helpers (L1–L76)
`NATIVE` spells the JNI name of each function (`Java_<package>_Native_<name>`). `take` copies a Java byte array into C memory, `view` wraps it as an `ScStr`. `Out` is a growing byte buffer: `put` appends, `finish` turns it into a Java byte array and frees it, and `with_status` makes the common answer "status, then bytes". `engine_of` turns the Java `long` back into the engine pointer.

## newEngine and free (L78–L113)
Copies the master file, every layout file and the settings, creates the engine, frees the copies, and returns the engine pointer and the status as two numbers. A failed engine still comes back as a handle holding its errors (spec §12), so the Kotlin side can read them before freeing it.

## names and release (L115–L133)
Copy an array of key IDs (each a byte array) into `ScStr`s and free them again.

## event (L135–L230)
Builds one `ScEvent` from two number arrays (nine integers: kind, pointer, index, physical key, value, modifiers, purpose, repeat, no-learning; ten floats: position, keyboard rectangle, optical centre, chakra radius, start angle), the time, an optional text and the optional key lists of `SetGeometry` and `SetWheel`. It passes the event to the engine and writes the actions as one byte block: status, count, then for each action its kind, feedback, timer time and text. For `SetWheel` the key-name list (without rectangles) becomes `share_empty`, the keys whose empty wheel slots are shared; rectangles are read only when the shell sends them. Everything copied is freed before returning. The tenth integer, when the shell sends one, says whether text is selected (`has_selection`); shorter arrays leave it 0.

## query and load (L232–L317)
`query` answers the read calls, chosen by number: state, layout, warnings, last error, backspace modes, spoken name, spoken key name, layout headers; the answer is the status followed by the JSON or text. `load` passes data in: a translation catalog, a speech source, a compiled lexicon, a layout's conversion table, the emoji list, a locale's emoji names, or the learning data with its 32-byte key (which is overwritten in C memory right after use); it also wipes the learning store, and returns the status.

## addWordSource, compileLexicon, tomlToJson, checkPack, unicodeVersion (L319–L394)
One call each: a word source for a layout; the lexicon cache as bytes; a shell configuration file converted to JSON by the core (user decision, A1), with the status in front; and the Unicode version as three numbers. `checkPack` (P3) copies the pack's file names and contents with `names`, passes them, the manifest, the signature and the trusted keys (32 bytes each) to `sc_check_pack`, and returns the status with the JSON answer; every copy is freed.
