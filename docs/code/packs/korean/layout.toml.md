# packs/korean/layout.toml

The Korean layout of milestone L1. It lists which keys each screen has and what they type; placement is the shell's. The variant screens are generated from the main screen, so every key keeps the place of the initial consonant it belongs to. The file was produced once by a small script and is now edited by hand. Line 1, `version = N`, is the pack's version, shared by every hand-written file of the pack (spec §3.1g); the core ignores it.

## [layout] and [defaults] (L4–L14)
ID `korean`, native name 한국어 with the English display name Korean, script code `Kore`, language `ko`, left to right, no swipe, no word source. Keys have no array unless they say so.

## Initial consonant keys (L16–L71)
The fourteen basic initials ㄱ ㄴ ㄷ ㄹ ㅁ ㅂ ㅅ ㅇ ㅈ ㅊ ㅋ ㅌ ㅍ ㅎ. A tap types the compatibility letter (ㄱ, as in ㅋㅋ); this is still open for the user to decide. Each has a ten-element `replace` array of the syllables with the basic vowels ㅏ ㅑ ㅓ ㅕ ㅗ ㅛ ㅜ ㅠ ㅡ ㅣ, so a swipe up on ㄱ types 가. Syllables are used rather than separate vowel jamo because the compatibility letter typed by a tap does not combine with a vowel (see `docs/gaps.md`).

## Tense consonant keys (L72–L91)
ㄲ ㄸ ㅃ ㅆ ㅉ with the same ten-vowel arrays (꼬 for ㅗ).

## Complex-vowel keys (L92–L147)
The fourteen initials again (IDs ending in `+`), each with an eleven-element array of the syllables with ㅐ ㅒ ㅔ ㅖ ㅘ ㅙ ㅚ ㅝ ㅞ ㅟ ㅢ.

## Final consonant keys (L148–L194)
The fourteen finals as conjoining jamo. Those that start clusters carry them: ᆨ (ᆩ ᆪ), ᆫ (ᆬ ᆭ), ᆯ (ᆰ ᆱ ᆲ ᆳ ᆴ ᆵ ᆶ), ᆸ (ᆹ) and ᆺ (ᆻ); arrays need two elements, so the last two have an empty second place. A final typed after a syllable composes with it (가 + ᆨ → 각), by the core's composing with the text before the cursor.

## Screen keys and function keys (L195–L229)
복모음 (labelled ㅘ) opens the complex-vowel screen, 된소리 (ㄲ) the tense screen and 받침 the finals screen, each for one letter; 기호 (123) toggles the symbols screen. Then backspace, space (long-press shows the layout list), enter, the previous- and next-layout arrows beside space (A6), and emoji.

## Screens (L230–L242)
The main screen has `.`, `,` and `?`, the fourteen initials, the screen keys and the function keys. 복모음 maps each initial to its complex-vowel key and drops the punctuation; 된소리 maps ㄱ ㄷ ㅂ ㅅ ㅈ to the tense keys and keeps the rest; 받침 maps each initial to the final of the same consonant and drops the punctuation. 기호 is written by hand: digits, punctuation, brackets, arithmetic signs, ₩ and shapes.
