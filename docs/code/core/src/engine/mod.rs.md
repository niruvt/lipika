# core/src/engine/mod.rs

The engine is the keyboard's state machine (spec §5). The shell feeds it events (touches, physical keys, timer ticks, the text around the cursor) and carries out the actions it returns (commit text, delete text, request a timer, switch layout). The engine holds only logical state; drawing stays with the shell. This file defines the event and action types, the engine's state, and the dispatch; touch and physical-key handling live in `touch.rs` and `physical.rs`.

## Modules, imports and constants (L1–L17)
The engine is split into submodules for touch and physical-keyboard handling. The constants are the starting screen `main`, the backspace hold timings agreed for M4 (first repeat after 400 ms, then every 50 ms), and the escalation threshold: after 10 repeats, a held backspace deletes whole words when escalation is on (spec §6.2).

## PointPx, RectPx, KeyRef (L19–L43)
Geometry the shell reports, in pixels. `contains` tells whether a point lies inside a rectangle (left and top edges inside, right and bottom edges outside, so neighbouring keys never both claim a point). A `KeyRef` names a key by its row and column in the current screen.

## Dir4, PhysKey, Mods, FieldPurpose, FieldInfo (L45–L89)
The physical-keyboard and text-field types of spec §5.1: arrow directions, a physical key (a W3C key code, a character from the OS layout, or a special key), modifier keys, and what kind of field is being edited. `#[default]` marks `Normal` as the purpose when nothing else is known.

## Event (L91–L117)
Everything the shell can tell the engine, as an enum with data in each variant (spec §5.1). Timestamps are milliseconds supplied by the shell, because the core has no clock.

## Feedback and Action (L119–L141)
Everything the engine can ask of the shell (spec §5.2). Several variants (composing text, suggestions, user data) are defined now and used by later milestones.

## TouchHold (L143–L148)
The state of a held touch backspace: which touch holds it, how many repeats have happened, and when the next repeat is due.

## Engine (L150–L164)
The engine's memory: the parsed layout and settings, any warnings from parsing them, the translations, the active screen with the screen to return to and whether that return happens after one key, the key geometry reported per screen, the touches in progress, the pressed key, the text before the cursor, and the backspace repeat counters.

## new, layout, warnings, state (L167–L206)
`new` parses the layout and the settings. If either has errors, all of that file's errors come back and no engine is made. Otherwise the warnings of both are kept, the translations get the user's UI locales, and the engine starts on the `main` screen. `layout` gives shells read-only access to the parsed layout, so they never parse TOML (spec §5.4). `state` reports the logical state of spec §5.3. In M4 there is never an open chakra or a suggestion; milestones 5 and 8 fill those in.

## load_translations and message (L208–L214)
Pass-throughs to the engine's `Translations`, so a shell can load catalogs and render messages through the engine as spec §5.4 lists.

## handle_event (L216–L235)
The single entry point for events. Geometry is stored per screen. Touch, physical-key and timer events go to their handlers. `Context` replaces the text before the cursor. Touch moves and suggestion picks do nothing yet (milestones 5 and 8). The field information in `Context` is not used yet either. Every handler returns the list of actions for the shell.

## screens, layout_settings, key (L237–L252)
`screens` picks the arrangement in use: the swipe arrangement when the layout allows swipe, the user switched swipe on for this layout, and the layout defines one; otherwise the chakra arrangement (spec §3.1). `layout_settings` finds the user's settings for this layout, if any. `key` looks up a key of the active screen by row and column.

## backspace_mode, escalated, delete (L254–L273)
The backspace mode is the layout's own override from the settings, or else the global mode. A repeat is *escalated* when escalation is switched on and the repeat count is past the threshold; it then deletes a word, whatever the mode. `delete` asks the text module what to remove from the text before the cursor and returns it as one `DeleteBefore` action, or nothing when there is nothing to delete.

## set_before_cursor (L275–L281)
Stores the text before the cursor that the shell reports, keeping at most the last 256 characters (spec §11), the part nearest the cursor. The engine does not update this text itself after committing or deleting; it relies on the shell's next `Context`. Whether it should track the text itself is an open question for the discussion session.
