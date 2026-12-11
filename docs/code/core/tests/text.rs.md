# core/tests/text.rs

Acceptance test 29 (all modes except the engine part of `last_input`, which is milestone 5) and test 31 of spec §13.

## Constants and helpers (L1–L28)
The test word is स्कूल (स ् क ू ल) from spec §6.1. The Kannada word ಲಕ್ಷ್ಮಿ is the fixture outside the conjunct rule: Unicode's conjunct rule covers Bengali, Devanagari, Gujarati, Malayalam, Oriya, Telugu, Balinese, Javanese and the scripts with an invisible stacker, but not Kannada. `deletions` presses backspace until the text is empty and records what each press removed. It also fails if a press removes nothing, which would loop forever. `remaining` records what is left after each press instead.

## grapheme, code_point, peel (L30–L52)
`grapheme` removes ल, then the whole cluster स्कू. `code_point` removes the five code points one at a time. `peel` leaves स्कू, स्क, स, and finally nothing, so it never leaves a dangling virama. A second peel test shows that a zero width joiner left after a virama goes too.

## word (L54–L63)
A lone word is deleted whole. In a sentence only the last word goes, together with its trailing space. Text made only of spaces loses all of them.

## akshara (L65–L80)
For several Devanagari words, including conjuncts and a zero width joiner, `akshara` deletes exactly what `grapheme` deletes. In Kannada, `grapheme` deletes four pieces while `akshara` deletes two syllables, ಕ್ಷ್ಮಿ and ಲ.

## last_input and empty text (L82–L91)
Without the engine's memory of the last keystroke, `last_input` deletes like the default mode. Empty text deletes nothing.

## Test 31: other_normalization_forms_become_nfc (L93–L100)
Decomposed é, decomposed Hangul jamo and Devanagari क़ come out in NFC. Text already in NFC stays unchanged.
