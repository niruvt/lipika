# core/src/engine/mod.rs

The engine is the keyboard's state machine (spec §5). The shell feeds it events (touches, physical keys, timer ticks, the text around the cursor) and carries out the actions it returns (commit text, delete text, request a timer, switch layout). The engine holds only logical state; drawing stays with the shell. This file defines the event and action types, the engine's state, and the dispatch; touch, chakra and physical-key handling live in `touch.rs`, `chakra.rs` and `physical.rs`.

## Modules, imports and constants (L1–L20)
The engine is split into submodules for touches, the chakra (public, so its geometry rules can be tested) and the physical keyboard. The constants are the starting screen `main`, the backspace hold timings (first repeat after 400 ms, then every 50 ms), and the escalation threshold: after 10 repeats, a held backspace deletes whole words when escalation is on (spec §6.2).

## PointPx, RectPx, KeyRef (L22–L46)
Geometry the shell reports, in pixels. `contains` tells whether a point lies inside a rectangle (left and top edges inside, right and bottom edges outside, so neighbouring keys never both claim a point). A `KeyRef` names a key by its row and column in the current screen.

## Dir4, PhysKey, Mods, FieldPurpose, FieldInfo (L48–L92)
The physical-keyboard and text-field types of spec §5.1: arrow directions, a physical key (a W3C key code, a character from the OS layout, or a special key), modifier keys, and what kind of field is being edited. `#[default]` marks `Normal` as the purpose when nothing else is known.

## Event (L94–L147)
Everything the shell can tell the engine, as an enum with data in each variant (spec §5.1). Timestamps are milliseconds supplied by the shell, because the core has no clock.

## Feedback and Action (L149–L171)
Everything the engine can ask of the shell (spec §5.2). Several variants (composing text, suggestions, user data) are defined now and used by later milestones.

## Geometry, Touch, TouchHold (L173–L192)
`Geometry` is what the shell reported for one screen: the keyboard area, the optical centre for moved chakras, the key rectangles and the chakra radius. A `Touch` is one finger: the key it went down on and, if that key opened one, its chakra. `TouchHold` is a held touch backspace: which touch holds it, how many repeats have happened, and when the next one is due.

## Engine (L194–L209)
The engine's memory: the parsed layout and settings, any warnings from parsing them, the translations, the active screen with the screen to return to and whether that return happens after one key, the geometry per screen, the touches in progress, the pressed key, the mirrored text before the cursor with the last input, and the backspace repeat counters.

## new, layout, warnings, state (L212–L252)
`new` parses the layout and the settings. If either has errors, all of that file's errors come back and no engine is made. Otherwise the warnings of both are kept, the translations get the user's UI locales, and the engine starts on the `main` screen. `layout` gives shells read-only access to the parsed layout, so they never parse TOML (spec §5.4). `state` reports the logical state of spec §5.3: screen, pressed key and the open chakra; suggestions come with milestone 8.

## load_translations and message (L254–L260)
Pass-throughs to the engine's `Translations`, so a shell can load catalogs and render messages through the engine as spec §5.4 lists.

## handle_event and dispatch (L262–L303)
The single entry point for events. `dispatch` routes each event: geometry is stored per screen, and touch, physical-key and timer events go to their handlers. `Context` replaces the mirrored text; if the reported text differs from the mirror, the cursor moved or the text changed, so the last input is forgotten. Suggestion picks and the field information do nothing yet (milestone 8). Before the actions go back to the shell, `handle_event` updates the text mirror with them.

## swipe_active, screens, open_chakra_state (L305–L327)
Swipe is active when the layout allows it and the user switched it on for this layout. `screens` then picks the swipe arrangement if the layout defines one, otherwise the chakra arrangement (spec §3.1). `open_chakra_state` describes the first finger's chakra for `state()`, with its slots as merged angle ranges.

## layout_settings and key (L329–L336)
`layout_settings` finds the user's settings for this layout, if any. `key` looks up a key of the active screen by row and column.

## backspace_mode, escalated, delete (L338–L365)
The backspace mode is the layout's own override from the settings, or else the global mode. A repeat is *escalated* when escalation is switched on and the repeat count is past the threshold; it then deletes a word, whatever the mode. With `last_input`, the deletion is exactly the last committed input, as long as the mirror still ends with it (spec §6.1). Once that input was deleted, the context changed, or the mirror no longer ends with it, `last_input` falls back to the default mode, `grapheme`. `delete` returns the result as one `DeleteBefore` action. When the mirror is empty, nothing is deleted: the shell may still have text the core does not know about, and the core never guesses (spec §6, "Text mirror").

## mirror and set_before_cursor (L367–L393)
The core keeps its own copy of the text before the cursor. After every event, each `Commit` the engine emits is appended to the copy and becomes the last input, and each `DeleteBefore` is cut off its end and clears the last input. A held backspace therefore deletes successive units even if the shell reports nothing in between. Every `Context` from the shell replaces the copy, because the shell is the authority. `set_before_cursor` keeps at most the last 256 characters (spec §11), the part nearest the cursor; the mirror goes through it too.
