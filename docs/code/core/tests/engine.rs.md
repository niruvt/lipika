# core/tests/engine.rs

Acceptance tests 4, 5 and 30 of spec §13, plus checks of screens, action keys, the swipe arrangement and default labels.

## Fixtures and settings (L1–L31)
The three layout fixtures, a key size of 100 pixels, an English test sentence with the letters a backspace removes from its end, and small settings files: defaults, escalation on, escalation with `code_point` backspace, and Urdu with swipe switched on.

## Helpers (L33–L149)
`engine` builds an engine or stops the test with the errors. `add_geometry` reports a grid of 100-pixel keys for a screen, row by row, as a shell would after drawing it. `center`, `down`, `up` and `tap` press and release a key at its centre. `commits` and `deletions` pick the committed and deleted texts out of the actions. `context` reports the text before the cursor. `hold_backspace` holds the touch backspace through a number of timer repeats and then releases it, with one more timer after the release. `press_backspace` presses the physical backspace and auto-repeats it. `expected` builds the expected deletions: so many single letters from the end of the sentence, then the given words.

## Test 4: taps (L151–L165)
Tapping a key of the vowel row (no chakra) commits its letter and gives tap feedback. Tapping a chakra key without moving commits the bare consonant.

## Test 5: screens (L167–L203)
Nukta opens the nukta screen; the next key commits its letter, normalized to NFC, and the keyboard is back on `main`. Pressing shift twice returns too. Backspace on the shifted screen deletes but keeps the screen open; the next letter comes from the shifted screen, and then `main` returns.

## Action keys, pressed state, swipe arrangement (L205–L236)
Space commits a space, enter a newline, and the English layout's next-layout key gives `NextLayout`. The pressed key shows in the state while touched and is cleared on release. A touch outside every key does nothing. With swipe on, Urdu uses its swipe arrangement, whose first key differs from the chakra arrangement's.

## Test 30: repeat escalation (L238–L263)
Held for 12 repeats with escalation on, touch backspace deletes one letter on touch-down and one per repeat up to repeat 10, then a whole word per repeat: "de" (what is left of "delta") and then "gamma ". Without escalation every repeat deletes one letter. The physical key behaves the same, counting its auto-repeats. With `code_point` backspace the escalation works the same way.

## Text mirror (L265–L279)
Holding backspace on स्कूल without any new `Context` deletes ल, then स्कू, then nothing: each unit goes once, and an empty mirror deletes nothing. A committed letter enters the mirror, so the next backspace deletes it, and the one after deletes nothing.

## Timers, pass-through, labels (L281–L308)
A timer before the repeat is due does nothing. A physical backspace with no known text passes through to the app. Action keys have translatable default labels: `label-backspace`, and "Hide keyboard" in English.
