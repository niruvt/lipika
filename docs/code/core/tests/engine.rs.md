# core/tests/engine.rs

Acceptance tests 4–9, 29 (`last_input`) and 30 of spec §13, plus checks of screens, action keys, the swipe arrangement and default labels.

## Fixtures and settings (L1–L53)
The three layout fixtures; key size, margin, chakra radius and dead zone in pixels; a roomy keyboard area where every chakra fits, a tight one where edge keys' chakras must move, and the optical centre; an English test sentence with the letters a backspace removes from its end; and small settings files: defaults, escalation on, escalation with `code_point` backspace, `last_input` backspace, and Urdu with swipe switched on.

## Helpers (L55–L183)
`engine` builds an engine or stops the test with the errors. `add_geometry` reports a grid of 100-pixel keys for a screen, with a margin inside the roomy keyboard, as a shell would after drawing it; `add_geometry_with` chooses the margin and keyboard area. `center`, `touch_move`, `down`, `up` and `tap` press, slide and release at key centres. `highlighted` reads the open chakra's highlight from the state. `commits` and `deletions` pick the committed and deleted texts out of the actions. `context` reports the text before the cursor. `hold_backspace` holds the touch backspace through a number of timer repeats and then releases it, with one more timer after the release. `press_backspace` presses the physical backspace and auto-repeats it. `expected` builds the expected deletions: so many single letters from the end of the sentence, then the given words.

## Test 4: taps (L185–L199)
Tapping a key of the vowel row (no chakra) commits its letter and gives tap feedback. Tapping a chakra key without moving commits the bare consonant.

## Test 5: screens (L201–L237)
Nukta opens the nukta screen; the next key commits its letter, normalized to NFC, and the keyboard is back on `main`. Pressing shift twice returns too. Backspace on the shifted screen deletes but keeps the screen open; the next letter comes from the shifted screen, and then `main` returns.

## Action keys, pressed state, swipe arrangement (L239–L270)
Space commits a space, enter a newline, and the English layout's next-layout key gives `NextLayout`. The pressed key shows in the state while touched and is cleared on release. A touch outside every key does nothing. With swipe on, Urdu uses its swipe arrangement, whose first key differs from the chakra arrangement's.

## Test 30: repeat escalation (L272–L297)
Held for 12 repeats with escalation on, touch backspace deletes one letter on touch-down and one per repeat up to repeat 10, then a whole word per repeat: "de" (what is left of "delta") and then "gamma ". Without escalation every repeat deletes one letter. The physical key behaves the same, counting its auto-repeats. With `code_point` backspace the escalation works the same way.

## Text mirror (L299–L313)
Holding backspace on स्कूल without any new `Context` deletes ल, then स्कू, then nothing: each unit goes once, and an empty mirror deletes nothing. A committed letter enters the mirror, so the next backspace deletes it, and the one after deletes nothing.

## Timers, pass-through, labels (L315–L342)
A timer before the repeat is due does nothing. A physical backspace with no known text passes through to the app. Action keys have translatable default labels: `label-backspace`, and "Hide keyboard" in English.

## Tests 6 and 7: chakra selection and cancel (L344–L369)
Touching क opens a chakra at the touch point. Moving 50 pixels north (beyond the 20-pixel dead zone) and releasing commits का; moving only 10 pixels and releasing commits क. A cancelled touch commits nothing and closes the chakra.

## Test 8: moved chakra with hysteresis (L371–L394)
With a tight keyboard area, the top-left key's chakra moves to the optical centre. A northward move from the touch-down point, far from the moved chakra, selects north by direction. Moving onto the chakra's south-east segment selects SE by position. Jitter to the boundary band (distance 80, between 72 and 88) keeps the finger inside and SE selected. Leaving beyond 88 switches back to direction from the touch-down point (east). Returning to the band does not re-enter. Back deep inside, the chakra's own dead zone highlights nothing.

## Test 9: both rules agree for an at-touch chakra (L396–L422)
For a chakra centred at the touch point, along a path of moves, the engine's highlight equals rule 1 (direction from the touch-down point) and rule 2 (segment under the finger from the chakra centre).

## Test 29 (rest): last_input (L424–L440)
With `last_input` backspace, after the chakra typed कि, backspace deletes exactly कि; the next backspace falls back to the default mode and deletes the space before it. After typing कि again and a `Context` with different text, backspace falls back and deletes the last character of the new text.
