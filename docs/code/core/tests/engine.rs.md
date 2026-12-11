# core/tests/engine.rs

Acceptance tests 4, 5 and 30 of spec §13, plus checks of screens, action keys, the swipe arrangement and default labels.

## Fixtures and settings (L1–L27)
The three layout fixtures, a key size of 100 pixels, and small settings files: defaults, escalation on, escalation with `code_point` backspace, and Urdu with swipe switched on.

## Helpers (L29–L145)
`engine` builds an engine or stops the test with the errors. `add_geometry` reports a grid of 100-pixel keys for a screen, row by row, as a shell would after drawing it. `center`, `down`, `up` and `tap` press and release a key at its centre. `commits` and `deletions` pick the committed and deleted texts out of the actions. `context` reports the text before the cursor. `hold_backspace` holds the touch backspace through a number of timer repeats and then releases it, with one more timer after the release. `press_backspace` presses the physical backspace and auto-repeats it. `expected` builds the expected deletions: so many times ल (the last character of स्कूल), then so many times the whole word.

## Test 4: taps (L147–L161)
Tapping a key of the vowel row (no chakra) commits its letter and gives tap feedback. Tapping a chakra key without moving commits the bare consonant.

## Test 5: screens (L163–L185)
Nukta opens the nukta screen; the next key commits its letter, normalized to NFC, and the keyboard is back on `main`. Pressing shift twice returns too.

## Action keys, pressed state, swipe arrangement (L187–L218)
Space commits a space, enter a newline, and the English layout's next-layout key gives `NextLayout`. The pressed key shows in the state while touched and is cleared on release. A touch outside every key does nothing. With swipe on, Urdu uses its swipe arrangement, whose first key differs from the chakra arrangement's.

## Test 30: repeat escalation (L220–L240)
Held for 12 repeats with escalation on, touch backspace deletes ल once on touch-down and for repeats 1–10, then the whole word for repeats 11 and 12; nothing comes after release. Without escalation every repeat deletes ल. The physical key behaves the same, counting its auto-repeats. With `code_point` backspace the escalation works the same way.

## Timers, pass-through, labels (L242–L269)
A timer before the repeat is due does nothing. A physical backspace with no known text passes through. Action keys have translatable default labels: `label-backspace`, and "Hide keyboard" in English.
