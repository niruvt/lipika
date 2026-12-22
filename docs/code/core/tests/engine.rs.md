# core/tests/engine.rs

Acceptance tests 4–9, 29 (`last_input`) and 30 of spec §13, plus checks of screens, action keys, the swipe arrangement and default labels.

## Fixtures and settings (L1–L67)
The three layout fixtures; key size, margin, chakra radius and dead zone in pixels; a roomy keyboard area where every chakra fits, a tight one where edge keys' chakras must move, and the optical centre; an English test sentence with the letters a backspace removes from its end; and small settings files: defaults, escalation on, escalation with `code_point` backspace for Marathi, `last_input` backspace for Marathi (backspace is chosen per layout), a plain two-key layout without rings, and Urdu with swipe switched on; and a master file naming one layout, since every engine is created from a master file.

## Helpers (L69–L218)
`engine` builds an engine from the one-layout master file, the layout and the settings, or stops the test with the errors; it also sends `SetWheel` with the Marathi fixture's old angles (−18°, and 90° for the quote key), so the swipe tests keep their directions. `add_geometry` reports a screen's keys as a grid of 100-pixel squares, eleven per row in the order the screen lists them, which puts the Marathi keys exactly where their old rows had them; `add_geometry_with` chooses the margin and keyboard area. `center`, `polar`, `touch_move`, `down`, `up` and `tap` press, slide and release at key centres, or at a point at a given angle and distance; `tap_id` taps a key named by its ID. `highlighted` reads the open array's highlight from the state. `commits` and `deletions` pick the committed and deleted texts out of the actions. `context` reports the text before the cursor. `hold_backspace` holds the touch backspace through a number of timer repeats and then releases it, with one more timer after the release. `press_backspace` presses the physical backspace and auto-repeats it. `expected` builds the expected deletions: so many single letters from the end of the sentence, then the given words.

## Test 4: taps (L220–L235)
Tapping a key of a layout without rings commits its letter and gives tap feedback. Tapping a ring key without moving commits its own text: क for a consonant, अ (its label) for the vowel key.

## Test 5: screens (L237–L278)
Nukta opens the nukta screen; the next key commits its letter, normalized to NFC, and the keyboard is back on `main`. Trakar works the same way with its combined forms; its screen is generated from `main`, so क्र sits where क is. A physical backspace on the nukta screen deletes but keeps the screen open; the next letter comes from the nukta screen, and then `main` returns.

## Action keys, pressed state, swipe arrangement (L280–L334)
Space commits a space, enter a newline, and the English layout's next-layout key is handled by the engine itself: it only asks for a redraw, never sends `NextLayout`, and with a single layout the layout stays English. The pressed key's ID (`rafar`) shows in the state while touched and is cleared on release. A touch outside every key does nothing. With swipe on, Urdu uses its swipe arrangement, whose keys (and so their IDs and geometry) differ from the chakra arrangement's.

## Test 30: repeat escalation (L336–L361)
Held for 12 repeats with escalation on, touch backspace deletes one letter on touch-down and one per repeat up to repeat 10, then a whole word per repeat: "de" (what is left of "delta") and then "gamma ". Without escalation every repeat deletes one letter. The physical key behaves the same, counting its auto-repeats. With `code_point` backspace the escalation works the same way.

## Text mirror (L363–L377)
Holding backspace on स्कूल without any new `Context` deletes ल, then स्कू, then nothing: each unit goes once, and an empty mirror deletes nothing. A committed letter enters the mirror, so the next backspace deletes it, and the one after deletes nothing.

## Timers, pass-through, labels (L379–L406)
A timer before the repeat is due does nothing. A physical backspace with no known text passes through to the app. Action keys have translatable default labels: `label-backspace`, and "Hide keyboard" in English.

## Tests 6 and 7: chakra selection and cancel (L408–L433)
Touching क opens a chakra at the touch point. Moving 50 pixels right (beyond the 20-pixel dead zone, slot 3 of the 10-slot ring) and releasing commits की; moving only 10 pixels and releasing commits क. A cancelled touch commits nothing and closes the chakra.

## Test 8: moved chakra with hysteresis (L435–L461)
With a tight keyboard area, the top-left key's chakra moves to the optical centre. A move to the right of the touch-down point, far from the moved chakra, selects slot 3 by direction. Moving into the chakra at 200° selects slot 6 by position. Jitter to the boundary band (distance 80, between 72 and 88) keeps the finger inside and slot 6 selected. Leaving beyond 88 switches back to direction from the touch-down point (slot 4). Returning to the band does not re-enter. Back deep inside, the chakra's own dead zone highlights nothing.

## Test 9: both rules agree for an at-touch chakra (L463–L489)
For a chakra centred at the touch point, along a path of moves, the engine's highlight equals rule 1 (direction from the touch-down point) and rule 2 (segment under the finger from the chakra centre), both for the 10-slot ring at −18°.

## Test 29 (rest): last_input (L491–L508)
With `last_input` backspace, after the chakra typed कि (slot 2, at 54°), backspace deletes exactly कि; the next backspace falls back to the default mode and deletes the space before it. After typing कि again and a `Context` with different text, backspace falls back and deletes the last character of the new text.

## Test 8 (movement gate): moved_under_finger and a_moved_chakra_under_the_finger_waits_for_movement (L510–L548)
The geometry puts the optical centre 70 px from the first key's centre, so a chakra opened there is moved and drawn under the finger. A 5 px move highlights nothing; once the finger has moved past the dead zone a slice is highlighted. A second touch that moves only a little and lifts types the key's own text.

## Test 61: selected and backspace_with_a_selection_deletes_only_the_selection (L550–L588)
For the default and the word backspace mode: with a selection reported, pressing the backspace key gives `DeleteSelection` and no other deletion; after a context without a selection, the held key's first repeat deletes normally. A physical backspace with a selection also gives only `DeleteSelection`.
