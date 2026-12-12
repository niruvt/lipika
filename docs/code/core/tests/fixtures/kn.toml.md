# core/tests/fixtures/kn.toml

A small Kannada fixture for the backspace-availability test (spec §6.1, test 49). Unicode's grapheme rules do not keep Kannada conjuncts together, so this layout offers no `grapheme` backspace and defaults to `akshara`.

## [layout] (L3–L10)
Kannada script, left to right, no swipe, rings of 4 slots. No `backspace` is declared: the default comes from Unicode.

## [defaults] and [chakra.kn_signs] (L12–L18)
Every key gets a 4-slot `append` ring whose first slot is the Kannada virama ್ (so the layout can type conjuncts) followed by three vowel signs. The physical table is given explicitly, so there are no direction ties.

## [key.bksp] and the main screen (L20–L25)
A backspace key and one row of four consonants.
