# core/tests/fixtures/mr.toml

The Marathi fixture, the example of spec §3.2. Array contents are placeholders.

## [layout] (L3–L14)
ID, native name with an English display name, Devanagari script, left to right, no swipe, and three word sources (words, suffixes, bigrams; only named here). No `backspace` is declared, so the default comes from Unicode: Devanagari conjuncts cluster, so `grapheme`. Wheel angles are not in the file; tests send them with `SetWheel` (−18°, and 90° for the quote key).

## [groups] and [preview] (L16–L22)
`consonants` names the consonant keys, र included; `ra` names र alone, so `$consonants - $ra` is every consonant but र. The preview starts after a halant and shows the typed prefix over every consonant; it changes only what is shown, never what is typed.

## [defaults] and [array.deva_matras] (L24–L30)
Every key gets the shared `deva_matras` array unless something closer says otherwise: ten elements in `append` mode, the consonant followed by the element's sign, halant first and the matras after it.

## Key tables (L32–L71)
`a` is the vowel key: its label अ is what a tap types, and its inline array holds the whole vowels in the matras' positions, with element 0 empty where halant sits (default `replace` mode). `dquote` has its own 2-element array, ” and “. `nukta`, `trakar` and `rafar` open the screens of combined forms for one key (the default `after_one`); a long-press on `nukta` locks its screen until nukta is pressed again. `bksp`, `space` and `enter` are action keys; a long-press on `space` switches the input method. The space key's long press is `layouts`; the enter key's is `next_input_method`, so test 47 covers both.

## Screens (L73–L83)
`main` has अ, the consonants with र, and the special keys. `nukta` holds the nukta letters, written precomposed (NFC turns them into consonant + nukta, as Unicode requires), and the nukta key itself, so a locked nukta screen can be left. `trakar` and `rafar` are generated from `main`: every consonant except र gets ्र appended (क्र) or र् put before it (र्क), keeping the base key's ID and array.

## [physical] (L85–L87)
A small map from W3C key codes to letters.

## [ipa] (L89–L92)
A literal key, a key with two realizations, and a combined output (consonant + sign). It must stay the last table, because the IPA tests cut the file just before it and append entries to it.
