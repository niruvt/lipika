# core/tests/fixtures/mr.toml

The Marathi fixture, the example of spec §3.2. Ring contents are placeholders until the original project's files are available.

## [layout] (L3–L16)
ID, native name with an English display name, Devanagari script, left to right, no swipe, and three word sources (words, suffixes, bigrams; only named here). Every ring uses 10 slots with a start angle of −18°, the example of spec §3.2: slot 3 points right, slot 8 left. (The real layouts use the original orientation, 0°.) No `backspace` is declared, so the default comes from Unicode: Devanagari conjuncts cluster, so `grapheme`.

## [groups] and [preview] (L18–L24)
`consonants` names the consonant keys, र included; `ra` names र alone, so `$consonants - $ra` is every consonant but र. The preview starts after a halant and shows the typed prefix over every consonant (क् then shows क्ख, क्ग …); it changes only what is shown, never what is typed.

## [defaults] and [chakra.deva_matras] (L26–L32)
Every key gets the shared `deva_matras` ring unless something closer says otherwise. It uses the layout's 10 slots and `append` mode: the consonant followed by the slot's sign, halant in slot 0 and the matras after it. It has no physical table, so north and south, which fall exactly between two slots at −18°, produce direction-tie warnings.

## Key tables (L34–L72)
`a` is the vowel key: its label अ is what a tap types, and its inline ring holds the whole vowels in the matras' slots, with slot 0 empty where halant sits (default `replace` mode). `dquote` has its own 2-slot ring turned by 90°: right types ”, left types “. `nukta`, `trakar` and `rafar` open the screens of combined forms for one key; a long-press on `nukta` locks its screen until nukta is pressed again. `bksp`, `space` and `enter` are action keys; a long-press on `space` switches the input method.

## Screens (L74–L87)
`main` has अ followed by consonants and र, and a row of the special keys. `nukta` holds the nukta letters, written precomposed (NFC turns them into consonant + nukta, as Unicode requires), and the nukta key itself, so a locked nukta screen can be closed. `trakar` and `rafar` are generated from `main`: every consonant except र gets ्र appended (क्र) or र् put before it (र्क), in the same place and with the same ring; र and the other keys stay as they are.

## [physical] (L89–L91)
A small map from W3C key codes to letters.

## [ipa] (L93–L96)
A literal key, a key with two realizations, and a combined output (consonant + sign). It must stay the last table, because the IPA tests cut the file just before it and append entries to it.
