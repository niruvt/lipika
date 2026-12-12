# core/src/engine/mod.rs

The engine is the keyboard's state machine (spec §5). The shell feeds it events (touches, physical keys, timer ticks, the text around the cursor) and carries out the actions it returns (commit text, delete text, request a timer, switch input method). The engine holds only logical state; drawing stays with the shell. This file defines the event and action types, the engine's state, and the dispatch; touch, chakra and physical-key handling live in `touch.rs`, `chakra.rs` and `physical.rs`.

## Modules, imports and constants (L1–L22)
The engine is split into submodules for touches, the chakra (public, so its geometry rules can be tested) and the physical keyboard. The constants are the starting screen `main`, the backspace hold timings (first repeat after 400 ms, then every 50 ms), and the escalation threshold: after 10 repeats, a held backspace deletes whole words when escalation is on (spec §6.2).

## PointPx, RectPx, KeyId, KeyRef, Compass, Wheel (L26–L66)
Geometry the shell reports, in pixels. `contains` tells whether a point lies inside a rectangle (left and top edges inside, right and bottom edges outside, so neighbouring keys never both claim a point). A `KeyId` is a key's ID as text, the name shells use for keys. Inside the engine a `KeyRef` names a key by its position in the active screen's key list, which keeps touches small and copyable. `Wheel` is what a wheel shell sends with `SetWheel` (spec §5.1): the layout's start angle, per-key overrides, and the `Compass` table that tells which element a physical N, E, S or W selects (used by milestone 6).

## Dir4, PhysKey, Mods, FieldPurpose, FieldInfo (L68–L112)
The physical-keyboard and text-field types of spec §5.1: arrow directions, a physical key (a W3C key code, a character from the OS layout, or a special key), modifier keys, and what kind of field is being edited. `#[default]` marks `Normal` as the purpose when nothing else is known.

## Event (L114–L177)
Everything the shell can tell the engine, as an enum with data in each variant (spec §5.1). Geometry comes with key IDs; `SetWheel` gives wheel angles; `PickElement` lets a list shell commit an element of a key's array by its number, without a wheel. Timestamps are milliseconds supplied by the shell, because the core has no clock.

## Feedback and Action (L179–L201)
Everything the engine can ask of the shell (spec §5.2). Several variants (composing text, suggestions, user data) are defined now and used by later milestones. `NextLayout` stays in the list of spec §5.2 but is never emitted: the engine switches layouts itself.

## Geometry, Touch, ActivePreview, TouchHold (L203–L231)
`Geometry` is what the shell reported for one screen: the keyboard area, the optical centre for moved chakras, the key rectangles and the chakra radius. A `Touch` is one finger: the key it went down on, its chakra if that key opened one, where it went down, the dead-zone radius, when its long-press is due (if the key has one and it is still pending), and whether the long-press already fired. `ActivePreview` is a running preview: the prefix typed since it started. `TouchHold` is a held touch backspace: which touch holds it, how many repeats have happened, and when the next one is due.

## Engine (L233–L258)
The engine's memory: every parsed layout, the conversion engines of layouts that declare one and the reading being typed, the field information of the last `Context`, the loaded spoken-name sources, one lexicon per layout, the order in which `next_layout` visits them and which one is active, the settings, any warnings from parsing, the translations, the active screen with the screen to return to, whether that return happens after one key and whether the screen is locked, the running preview, the geometry per layout and screen, the wheel per layout, the touches in progress, the pressed key, the mirrored text before the cursor with the last input, and the backspace repeat counters.

## new, layout, backspace_modes, warnings, state (L261–L364)
`new` takes the master file, the bytes of every layout it names (in the same order), and the settings (spec §5.4). It parses the master file first; if the number of layouts given differs from the number it names, that is the only error. Each layout is parsed; its errors and warnings carry the file name, and a layout id seen before is rejected. If any layout failed, all errors come back together and no engine is made. Then the settings are parsed, the layout order is worked out, and settings that ask for a backspace mode a layout's script cannot offer are rejected. Otherwise the warnings are kept, the translations get the user's UI locales, and the engine starts on the first layout of the order, on its `main` screen. `layout` gives shells read-only access to the active parsed layout, so they never parse TOML. `backspace_modes` lists a layout's available modes, its default first, for a settings screen (spec §6.1). `state` reports the logical state of spec §5.3: the active layout, screen, the pressed key's ID, the open array and the running preview; suggestions come with milestone 8.

## load_translations and message (L350–L352, L444–L446)
Pass-throughs to the engine's `Translations`, so a shell can load catalogs and render messages through the engine as spec §5.4 lists.

## add_word_source, lexicon, compile_lexicon, load_compiled_lexicon (L379–L407)
The lexicon calls of spec §5.4. `add_word_source` takes the layout it is for, the format, the role and the bytes, and adds the source to that layout's lexicon (created empty the first time); an unknown layout ID gives `word-source-unknown-layout`, and a bad source leaves the lexicon unchanged. `lexicon` gives read-only access to one layout's lexicon. `compile_lexicon` writes all lexicons as one cache, and `load_compiled_lexicon` replaces them from such a cache, ignoring lexicons of layouts the engine does not have.

## load_user_data, export_user_data, wipe_user_data (L409–L417)
The learning-store calls of §5.4, present now so the C interface has its final shape (milestone 11). Until milestone 9 they do nothing: loading accepts any blob and key, exporting gives empty text, wiping has nothing to remove. The underscores mark parameters that are not used yet.

## add_speech_source, spoken_name, spoken_key_name, fallback_name (L354–L361, L403–L442)
Spoken names for screen readers (spec §3.1d). `add_speech_source` takes one TSV of names for a locale (CLDR annotations, or Unicode character names under `und`) and merges it with what was loaded before for that locale. `spoken_name` names an output in the user's UI locales: first the layout's own `[speech.<locale>]` entry; otherwise the output itself, which the screen reader's voice pronounces; only text made of combining marks and invisible characters (ZWJ, ZWNJ) looks further, through the loaded sources, the UI locales first and Unicode names last, and if the whole text has no name, each character is named and the names are joined. `spoken_key_name` names a key on a screen: an action key by its translated default label (`Backspace`), any other key by its label or text. `fallback_name` is the lookup through the loaded sources.

## handle_event and dispatch (L464–L481, L538–L609)
The single entry point for events. `dispatch` routes each event: geometry is stored per layout and screen, and the wheel per layout, so a shell can report each layout's values as it shows it; `PickElement` commits an element directly; touch, physical-key and timer events go to their handlers. `Context` stores the field information and replaces the mirrored text; if the reported text differs from the mirror, the cursor moved or the text changed, so the last input is forgotten and any preview ends. If the suggestions differ afterwards, it returns `StateChanged` so the shell redraws its suggestion bar. `PickSuggestion` goes to `pick_suggestion`. While a reading is being composed, a `Context` whose text ends with the reading is the shell echoing the composing text back (Android counts it as text before the cursor), so the reading is cut off before the text is mirrored; any other text means the cursor moved, so the reading is left as typed (`FinishComposing`) and forgotten. Before the actions go back to the shell, `handle_event` updates the text mirror with them.

## add_conversion_source, convert, conversion_candidates (L483–L536)
On a layout with a conversion engine, the actions of key events pass through `convert` (spec §3.1e). A typed text joins the reading, which the shell shows as composing text (`SetComposing`). Backspace removes the reading's last character before it touches the text. Space commits the first candidate (or the reading itself if there is none), enter commits the reading as typed; neither types its own character then. With an empty reading, space, enter and backspace work as usual. A change of the reading announces `StateChanged`. `add_conversion_source` loads a source into a layout's engine; a layout without one gives `conversion-not-declared`.

## candidates, suggestions, pick_suggestion (L611–L656)
While a reading is being typed, the suggestions are its conversion candidates, shown whatever the suggestion setting, and picking one commits it and clears the reading. Otherwise suggestions (spec §9.2) appear only when the active layout's user settings switch them on and the field is not a password field, and only from that layout's lexicon. `suggest.rs` works out the candidates from the mirrored text; `state()` shows their texts and kinds. Picking one recomputes the same list, so the index means what the shell showed: a completion deletes the partial word and commits the whole word, a suffix or next word is just committed, with a space after it if `auto_space` is on. An index past the list does nothing.

## swipe_active, screens, open_array_state, key_id, start_angle (L658–L701)
Swipe is active when the layout allows it and the user switched it on for this layout. `screens` then picks the swipe arrangement if the layout defines one, otherwise the chakra arrangement (spec §3.1). `open_array_state` describes the first finger's open array for `state()`: the key's ID, the highlighted element, the elements as merged angle ranges, each with its combining flag and, for a single element, the spoken name of what it types (कि for the ि element of क), and the wheel's centre and placement. `key_id` turns an internal key position into its ID. `start_angle` finds a key's wheel angle: its per-key override from `SetWheel`, else the layout's angle, else 0.

## layout_settings, key, key_ref (L703–L716)
`layout_settings` finds the user's settings for the active layout, if any. `key` looks up a key of the active screen by its position; `key_ref` finds that position from a key's ID, or nothing when the key is not on this screen (a dropped key does not exist there).

## backspace_mode, escalated, delete (L718–L748)
The backspace mode is the user's choice for this layout from the settings, or else the layout's own default. There is no global backspace mode: what is available depends on each layout's script (spec §6.1). A repeat is *escalated* when escalation is switched on and the repeat count is past the threshold; it then deletes a word, whatever the mode. With `last_input`, the deletion is exactly the last committed input, as long as the mirror still ends with it (spec §6.1). Once that input was deleted, the context changed, or the mirror no longer ends with it, `last_input` falls back to the layout's default mode. `delete` returns the result as one `DeleteBefore` action. When the mirror is empty, nothing is deleted: the shell may still have text the core does not know about, and the core never guesses (spec §6, "Text mirror").

## mirror (L750–L771)
The core keeps its own copy of the text before the cursor. After every event, each `Commit` the engine emits is appended to the copy, becomes the last input and is shown to the preview tracking; each `DeleteBefore` is cut off its end, clears the last input and ends any preview. Switching the input method or hiding the keyboard also ends a preview. A held backspace therefore deletes successive units even if the shell reports nothing in between. Every `Context` from the shell replaces the copy, because the shell is the authority.

## follow_preview and preview_state (L773–L800)
The preview only changes what the shell shows, never what is typed (spec §3.1b). After each commit, if the output ends with one of the layout's triggers, the preview starts with the output as its prefix, or, if it was already running, the output is added to the prefix (क् then ख् gives क्ख्). Any other output ends it. `preview_state` turns the running preview into what `state()` reports: its prefix and the layout's key group.

## geometry, next_layout, set_before_cursor (L802–L825)
`geometry` finds the reported geometry for the active layout's active screen. `next_layout` moves to the next layout of the order, wrapping round, and starts it fresh: `main` screen, nothing to return to, no lock, no preview, no touches. `set_before_cursor` keeps at most the last 256 characters (spec §11), the part nearest the cursor; the mirror goes through it too.

## layout_order (L828–L867)
Works out which layouts `next_layout` visits, and in what order (spec §3.1c). The ids in the user's `layout_order` come first, each once; every other layout follows in the master file's order. If the user set `enabled`, only those layouts stay. An id that names no layout is ignored with a warning naming the setting. If nothing is left, the settings are rejected: at least one layout must be enabled.

## check_backspace (L869–L883)
A user may pick a backspace mode per layout, but only one that layout's script offers. Asking for `grapheme` on a script whose conjuncts Unicode does not keep together (Kannada, for example) is rejected, with the setting's path and the mode.