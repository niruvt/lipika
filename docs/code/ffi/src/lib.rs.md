# ffi/src/lib.rs

The C interface of the core (spec §12): every `lp_` function a shell such as the Android keyboard calls. Events come in and actions go out as plain C structs (`types.rs`); state, the layout, warnings and errors go out as JSON text (`json.rs`). This crate may use `unsafe`, Rust's marker for code that works with raw pointers the compiler cannot check; the core itself has none.

## Crate attribute, modules and imports (L1–L16)
`unsafe` functions normally need a "Safety" section in doc comments, which the project does not write, so that lint is switched off for this crate. The shell-configuration reader comes from the core. Every public item of `types.rs` (the C structs and the numeric codes) is re-exported.

## Status codes (L18–L25)
Every function returns one of six numbers: success, an error the engine reported, a null pointer, an invalid argument (bad UTF-8, unknown code), no engine, or an internal panic. The user-data key is 32 bytes.

## LpEngine (L28–L33)
What a C caller holds as an opaque pointer: the engine itself (absent if creating it failed or it panicked), the errors of the last failed call, and the storage behind returned strings and actions. Each call reuses that storage, which is why returned data is valid only until the next call on the same engine (§12).

## Fail and Done (L35–L53)
The ways a call can go wrong inside this crate: messages from the core, a bad argument, or no engine. The `From` conversions let the `?` operator turn either kind of error into a `Fail` automatically. `Done` is the result type of every call body.

## impl LpEngine (L56–L80)
`new` builds a handle. `engine` gives the engine or `NoEngine`. `reply` stores bytes in the handle and points the caller's `LpStr` at them; `reply_json` does the same for a JSON value.

## status (L82–L101)
Turns a failure into the status code and stores the matching messages as the last error: the core's own messages, `ffi-null-argument` or `ffi-invalid-argument` naming the argument, or `ffi-no-engine`.

## guard (L103–L121)
The wrapper every engine call goes through. A null engine pointer is answered at once. Otherwise the last error is cleared and the call body runs inside `catch_unwind`, which stops a Rust panic at the boundary instead of letting it unwind into C, which would be undefined behaviour (§12, test 33). After a panic the engine is dropped from the handle, since its state can no longer be trusted, and `ffi-panic` names the function.

## buffer (L124–L132)
Hands a byte vector to the caller as an `LpBuffer` (pointer, length, capacity) and tells Rust not to free it; the caller gives it back with `lp_free_buffer`.

## build and lp_engine_new (L134–L190)
`build` reads the master file, the layout files and the settings from their `LpStr`s and creates the engine. `lp_engine_new` always returns a handle when its output pointer is valid, even on failure: then the handle has no engine, only the errors, so the caller can read them with `lp_last_error` and must still free it. A panic while building gives such a handle too.

## lp_engine_free (L192–L199)
Takes the handle back from C and drops it, ignoring a null pointer.

## lp_handle_event (L201–L220)
Converts the C event, gives it to the engine, keeps the resulting actions in the handle, and returns a pointer to their C form and their count.

## lp_state, lp_layout, lp_layout_info, lp_warnings, lp_backspace_modes (L222–L266)
Read-only views as JSON: the logical state (§5.3), the active layout (keys, screens, arrays, sources, hints, IPA), the headers of all loaded layouts (`layout_info`), the parse warnings with their rendered texts, and a layout's backspace modes, default first.

## lp_add_word_source, lp_add_conversion_source, lp_add_emoji_list, lp_add_emoji_names, lp_lexicon_complete (L268–L336)
The format and role come as their TOML names (`freq`, `words`), so shells and layouts use the same words. The emoji list and the emoji names of a locale are loaded like word sources. A conversion table is loaded into a layout's conversion engine. Completion returns `[[word, frequency], …]`, most frequent first.

## lp_add_speech_source, lp_spoken_name, lp_spoken_key_name (L338–L377)
Spoken names for screen readers (§3.1d). An unknown key gives an empty name.

## lp_compile_lexicon and lp_load_compiled_lexicon (L379–L392)
The lexicon cache, returned as a buffer the caller frees.

## lp_load_user_data, lp_export_user_data, lp_wipe_user_data (L394–L423)
The learning-store calls of §5.4. They load the encrypted store with the shell's key, export it as TSV and wipe it. The key must point to 32 bytes.

## lp_load_translations and lp_message (L425–L466)
Translation catalogs, and rendering any message ID with arguments given as a JSON object (`{"name": "key"}`); non-text values are written as JSON. Anything but an object is an invalid argument.

## lp_unicode_version (L468–L487)
The Unicode version the core follows, as three numbers.

## lp_toml_to_json (L489–L516)
Converts a shell configuration file to JSON for shells without a TOML reader (user decision, A1). It needs no engine. On success the buffer holds the file as a JSON object; on failure it holds the error list (in English, as there is no engine with translations) and the status is an error. Either way the caller frees the buffer.

## lp_check_pack (L518–L578)
Checks a language pack (spec §3.1g) without an engine: the shell passes `pack.toml`, `pack.sig`, the pack's files as two parallel lists (paths and contents, `file_count` of each) and the trusted public keys as 32-byte keys one after another (`key_count` of them; the multiplication is checked so a huge count cannot overflow). Missing pointers or a path that is not UTF-8 become the usual argument errors. The core's `check_pack` decides; the answer is a buffer holding either the accepted pack as JSON (id, name, version, format, layout IDs, files with role, hash and licence) with `LP_OK`, or the errors as JSON with `LP_ERROR`. A panic becomes `LP_PANIC`.

## lp_free_buffer and lp_last_error (L580–L602)
Freeing a buffer this library returned, and the errors of the last failed call as JSON, each with ID, arguments and the text in the user's language (English if the engine could not be created).

## tests (L604–L616)
A unit test, inside the crate because it needs the private `guard`: a call body that panics returns the panic status, records `ffi-panic` and leaves the handle without an engine.
