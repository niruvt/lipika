# packs/punjabi/layout.toml

The Punjabi (Gurmukhi) layout (milestones 5d and its follow-up): designed fresh in our model after the old Swarachakra. It lists which keys each screen has and what they type; placement is the shell's. Line 1, `version = N`, is the pack's version, shared by every hand-written file of the pack (spec §3.1g); the core ignores it.

## [layout] (L4–L11)
ID `punjabi`, the native name with an English display name, the ISO 15924 script code, left to right, no swipe. No `backspace` is declared, so the default comes from Unicode (spec §6.1). Wheel angles are not part of the layout: the shell sends them with `SetWheel` (the original orientation is 0°, element 0 straight up). `languages = ["pa"]` names the languages whose CLDR exemplar characters the coverage check looks for (spec §3.1d).

## [defaults] and [array.matras] (L13–L18)
Every key gets the `matras` array unless it says otherwise: the old wheel's ten signs in `append` mode, so a swipe types the consonant followed by the sign, and a tap the bare consonant.

## Key tables (L20–L128)
Keys whose text is clear are named by that text (`[key."."]`, `[key."।"]`); the screens and the keys that open them have native names where a native speaker confirmed them, English ones otherwise (`docs/gaps.md`, "Names for native-speaker review"). Punctuation and signs have `array = false`, so they type their label and open no wheel. The matra key types the aa sign alone and offers every sign of the consonant array; the vowel key types the first independent vowel and offers the others. The `੍` key types the bare virama ੍; its array adds ੑ and ੵ. The danda and quote keys keep the old 10-element arrays with their few entries first. The symbols key toggles the symbols screen. Dash and currency carry their arrays on the symbols screen. Backspace, space (long-press: the list of layouts, `ShowLayouts`), enter, the globe key (next layout, drawn ▸ right of space) and `previous` (previous layout, ◂ left of space, A6) are action keys. The । key offers ੴ at element 1, and the ੍ key offers ੳ, ੲ and ੍ਹ at elements 3–5; both await a Punjabi speaker's review (`docs/gaps.md`, item 27). The `emoji` key (action `emoji`) opens the emoji screen; the shell places it at the left end of the space bar, as wide as the globe key (user decision, M8c).

## Main screen (L130–L130)
The set of keys on the starting screen: punctuation and quotes, the vowel and matra keys, the five vargas, the remaining consonants, the signs, the conjunct keys, the screen keys and the action keys. There are no rows or gaps: where each key sits, in the old hive grid, is the shell's geometry file's business (spec §3.1). Element 0 of every consonant array is addak ੱ instead of a halant, so there is no halant preview. The signs are bindi ਂ, adhak-bindi ਁ, tippi ੰ and visarga ਃ; ਸ਼, ੜ and ਲ਼ are letters, and the pairin keys ੍ਯ ੍ਰ ੍ਵ have no array. The bare nukta mark ਼ is a key of its own. There are no trakar, rafar or nukta screens.

## Symbols screen `symbols` (L133–L135)
The old symbols page as a set of keys, without arrays except on dash, currency: the ASCII digits beside the script's own digits, arithmetic signs, brackets and other symbols, then the symbols key (back to the letters), the two layout arrows, space and enter. Symbols this script lacks are simply absent.
