# layouts/mr.toml

The Marathi fixture, following the example in spec §3.2. It uses chakra mode only. Ring contents are placeholders until the real ones come from the original project.

## [layout] (L3–L14)
ID, native name with an English display name, Devanagari script, left to right, no swipe, and three word sources (words, suffixes, bigrams). The word files are only named here; nothing reads them in this milestone.

## [defaults] and [chakra.deva_matras] (L16–L24)
Every key gets the `deva_matras` chakra unless something closer says otherwise. The chakra has 8 directions with vowel signs as placeholders. It has no physical map, so with 8 directions each physical direction lands exactly on its own slot.

## Key tables (L26–L51)
`nukta` and `shift` have no chakra and open other screens for one key (`after_one`). `space`, `bksp` and `enter` are action keys with their widths. They are defined explicitly because every `@id` must have a table.

## Screens (L53–L71)
`main` has a consonant row, a vowel row with a row-level `chakra = false`, and a function row of `@` references. `shifted` and `nukta` are the screens the two keys open. The nukta letters are written precomposed; NFC turns them into consonant + nukta, as Unicode requires for these characters.

## [physical] (L72–L74)
A small map from W3C key codes to letters.

## [ipa] (L76–L79)
A literal key, a key with two realizations, and a combined output (consonant + vowel sign). It must stay the last table, because the IPA tests cut the file just before it and append entries to it.
