# layouts/mr.toml

The Marathi fixture, the example of spec §3.2. Ring contents are placeholders until the original project's files are available.

## [layout] (L3–L16)
ID, native name with an English display name, Devanagari script, left to right, no swipe, and three word sources (words, suffixes, bigrams; only named here). Every ring uses 10 slots with a start angle of −18°, as in the original Swarachakra: slot 3 points right, slot 8 left.

## [defaults] and [chakra.deva_matras] (L18–L24)
Every key gets the shared `deva_matras` ring unless something closer says otherwise. It uses the layout's 10 slots and `append` mode: the consonant followed by the slot's sign, halant in slot 0 and the matras after it. It has no physical table, so north and south, which fall exactly between two slots at −18°, produce direction-tie warnings.

## Key tables (L26–L62)
`a` is the vowel key: its label अ is what a tap types, and its inline ring holds the whole vowels in the matras' slots, with slot 0 empty where halant sits (default `replace` mode). `dquote` has its own 2-slot ring turned by 90°: right types ”, left types “. `nukta`, `trakar` and `rafar` open the screens of combined forms for one key. `bksp`, `space` and `enter` are action keys.

## Screens (L64–L77)
`main` has अ followed by consonants, and a row of the special keys. `nukta`, `trakar` and `rafar` hold combined forms, each with the matra ring. The nukta letters are written precomposed; NFC turns them into consonant + nukta, as Unicode requires for these characters.

## [physical] (L79–L81)
A small map from W3C key codes to letters.

## [ipa] (L83–L86)
A literal key, a key with two realizations, and a combined output (consonant + sign). It must stay the last table, because the IPA tests cut the file just before it and append entries to it.
