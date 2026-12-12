# core/tests/fixtures/kn.toml

A small Kannada fixture for the backspace-availability test (spec §6.1, test 49). Unicode's grapheme rules do not keep Kannada conjuncts together, so this layout offers no `grapheme` backspace and defaults to `akshara`.

## [layout] (L3–L9)
Kannada script, left to right, no swipe. No `backspace` is declared: the default comes from Unicode.

## [defaults] and [array.kn_signs] (L11–L16)
Every key gets a 4-element `append` array whose first element is the Kannada virama ್ (so the layout can type conjuncts) followed by three vowel signs.

## [key.bksp] and the main screen (L18–L23)
A backspace key and four consonants.
