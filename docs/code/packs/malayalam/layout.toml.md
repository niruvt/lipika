# packs/malayalam/layout.toml

The Malayalam layout (milestones 5d and its follow-up): designed fresh in our model after the old Swarachakra. It lists which keys each screen has and what they type; placement is the shell's. Line 1, `version = N`, is the pack's version, shared by every hand-written file of the pack (spec §3.1g); the core ignores it.

## [layout] (L4–L12)
ID `malayalam`, the native name with an English display name, the ISO 15924 script code, left to right, no swipe. No `backspace` is declared, so the default comes from Unicode (spec §6.1). Wheel angles are not part of the layout: the shell sends them with `SetWheel` (the original orientation is 0°, element 0 straight up). `languages = ["ml"]` names the languages whose CLDR exemplar characters the coverage check looks for (spec §3.1d). `word_sources` names the dictionary `ml-freq.txt.gz` under this pack's `imported/` (sources in `pack.toml`).

## [groups] and [preview] (L14–L25)
`consonants` lists the single consonants, `conjuncts` the conjunct keys. The preview starts after a virama and shows the typed prefix over every consonant and conjunct (spec §3.1b).

## [defaults] and [array.matras] (L27–L32)
Every key gets the `matras` array unless it says otherwise: the old wheel's ten signs in `append` mode, so a swipe types the consonant followed by the sign, and a tap the bare consonant.

## Key tables (L34–L139)
Keys whose text is clear are named by that text (`[key."."]`, `[key."।"]`); the screens and the keys that open them have native names where a native speaker confirmed them, English ones otherwise (`docs/gaps.md`, "Names for native-speaker review"). Punctuation and signs have `array = false`, so they type their label and open no wheel. The matra key types the aa sign alone and offers every sign of the consonant array; the vowel key types the first independent vowel and offers the others. The quote keys keep the old 10-element arrays with their few entries first. The symbols key toggles the symbols screen. Dash and currency carry their arrays on the symbols screen. Backspace, space (long-press: the list of layouts, `ShowLayouts`), enter, the globe key (next layout, drawn ▸ right of space) and `previous` (previous layout, ◂ left of space, A6) are action keys. The `emoji` key (action `emoji`) opens the emoji screen; the shell places it at the left end of the space bar, as wide as the globe key (user decision, M8c).

## Main screen (L141–L141)
The set of keys on the starting screen: punctuation and quotes, the vowel and matra keys, the five vargas, the remaining consonants, the signs, the conjunct keys, the screen keys and the action keys. There are no rows or gaps: where each key sits, in the old hive grid, is the shell's geometry file's business (spec §3.1). There are no trakar, rafar or nukta screens. The au length mark ൌ takes the danda key's place. The `എ` key types എ and has a 12-element array: the vowels എ ഒ ഋ ൠ ഌ ൡ in elements 0–5 and their signs mirrored in elements 6–11 (ൣ ൢ ൄ ൃ ൊ െ), so with the shell's start angle of 15° the vowels sit on the right half and their signs on the left (`docs/gaps.md`, item 23). The signs are ം, ഽ and ഃ; ള, ഴ, റ, ഩ and ഺ are letters, ക്ഷ and ശ്ര conjunct keys, and the vertical-bar virama ഻ and the ra sign ്ര keys of their own. The `ചില്ല്` key (label ർ) opens the chillu screen for one key.

## Generated screens (L144–L146)
All are generated from `main`: every key gets its own ID, records the base key it came from as its source (so the shell draws it there) and keeps that key's array; keys with an action or a screen to open always stay. `ചില്ല്` maps the nine consonants that have a chillu (ക ണ ന ര ല ള മ യ ഴ) to their chillu letters, with no array (`array = false` on the screen), and drops every other plain key. Trakar and rafar keep the other keys; the screens that drop keys show only what they make plus the function keys, as intended.

## Symbols screen `ചിഹ്നങ്ങൾ` (L148–L150)
The old symbols page as a set of keys, without arrays except on dash, currency and the fraction key ൳, whose array holds the Malayalam fraction signs: the ASCII digits beside the script's own digits, arithmetic signs, brackets and other symbols, then the symbols key (back to the letters), the two layout arrows, space and enter. Symbols this script lacks are simply absent.
