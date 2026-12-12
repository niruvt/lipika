# layouts/punjabi.toml

The Punjabi (Gurmukhi) layout (milestones 5d and its follow-up): designed fresh in our model after the old Swarachakra. It lists which keys each screen has and what they type; placement is the shell's.

## [layout] (L3–L9)
ID `punjabi`, the native name with an English display name, the ISO 15924 script code, left to right, no swipe. No `backspace` is declared, so the default comes from Unicode (spec §6.1). Wheel angles are not part of the layout: the shell sends them with `SetWheel` (the original orientation is 0°, element 0 straight up).

## [defaults] and [array.matras] (L11–L16)
Every key gets the `matras` array unless it says otherwise: the old wheel's ten signs in `append` mode, so a swipe types the consonant followed by the sign, and a tap the bare consonant.

## Key tables (L18–L118)
Keys whose text is clear are named by that text (`[key."ं"]`); the screens and the keys that open them have native names (`docs/gaps.md`, "Names for native-speaker review"). `stop`, `comma` and `dquote` keep neutral names because the symbols screen has literal `.`, `,` and `"` keys at other places. Punctuation and signs have `array = false`, so they type their label and open no wheel. The matra key types the aa sign alone and offers every sign of the consonant array; the vowel key types the first independent vowel and offers the others. The `੍` key types the bare virama ੍; its array adds ੑ and ੵ. The danda and quote keys keep the old 10-element arrays with their few entries first. The symbols key toggles the symbols screen. Dash and currency carry their arrays on the symbols screen. Backspace, space (long-press: next input method), enter and the globe key (next layout) are action keys.

## Main screen (L120–L121)
The set of keys on the starting screen: punctuation and quotes, the vowel and matra keys, the five vargas, the remaining consonants, the signs, the conjunct keys, the screen keys and the action keys. There are no rows or gaps: where each key sits, in the old hive grid, is the shell's geometry file's business (spec §3.1). Element 0 of every consonant array is addak ੱ instead of a halant, so there is no halant preview. The signs are bindi ਂ, adhak-bindi ਁ, tippi ੰ and visarga ਃ; ਸ਼, ੜ and ਲ਼ are letters, and the pairin keys ੍ਯ ੍ਰ ੍ਵ have no array. The bare nukta mark ਼ is a key of its own. There are no trakar, rafar or nukta screens.

## Symbols screen `ਚਿੰਨ੍ਹ` (L123–L125)
The old symbols page as a set of keys, without arrays except on dash, currency: the ASCII digits beside the script's own digits, arithmetic signs, brackets and other symbols, then the symbols key (back to the letters), the globe, space and enter. Symbols this script lacks are simply absent.
