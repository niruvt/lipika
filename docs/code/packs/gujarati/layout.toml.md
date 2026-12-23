# packs/gujarati/layout.toml

The Gujarati layout (milestones 5d and its follow-up): designed fresh in our model after the old Swarachakra. It lists which keys each screen has and what they type; placement is the shell's. Line 1, `version = N`, is the pack's version, shared by every hand-written file of the pack (spec §3.1g); the core ignores it.

## [layout] (L4–L12)
ID `gujarati`, the native name with an English display name, the ISO 15924 script code, left to right, no swipe. No `backspace` is declared, so the default comes from Unicode (spec §6.1). Wheel angles are not part of the layout: the shell sends them with `SetWheel` (the original orientation is 0°, element 0 straight up). `languages = ["gu"]` names the languages whose CLDR exemplar characters the coverage check looks for (spec §3.1d). `word_sources` names the dictionary `gu-hunspell.dic.gz` under this pack's `imported/` (sources in `pack.toml`).

## [groups] and [preview] (L14–L26)
`consonants` lists the single consonants, `conjuncts` the conjunct keys, and `ra` the letter ra, so trakar and rafar can leave it out. The preview starts after a virama and shows the typed prefix over every consonant and conjunct (spec §3.1b).

## [defaults] and [array.matras] (L28–L33)
Every key gets the `matras` array unless it says otherwise: the old wheel's ten signs in `append` mode, so a swipe types the consonant followed by the sign, and a tap the bare consonant.

## Key tables (L35–L151)
Keys whose text is clear are named by that text (`[key."."]`, `[key."।"]`); the screens and the keys that open them have native names where a native speaker confirmed them, English ones otherwise (`docs/gaps.md`, "Names for native-speaker review"). Punctuation and signs have `array = false`, so they type their label and open no wheel. The matra key types the aa sign alone and offers every sign of the consonant array; the vowel key types the first independent vowel and offers the others. The `ૃ` key types ૃ; its array holds ૢ ઋ ૄ ૠ ઍ ઑ ઽ and ઌ. The danda and quote keys keep the old 10-element arrays with their few entries first. Trakar, rafar and the other screen keys open their screens for one key (`after_one`, the default), and a long-press locks the nukta screen until nukta is pressed again. The symbols key toggles the symbols screen. Dash and currency carry their arrays on the symbols screen. Backspace, space (long-press: the list of layouts, `ShowLayouts`), enter, the globe key (next layout, drawn ▸ right of space) and `previous` (previous layout, ◂ left of space, A6) are action keys. The `emoji` key (action `emoji`) opens the emoji screen; the shell places it at the left end of the space bar, as wide as the globe key (user decision, M8c).

## Main screen (L153–L153)
The set of keys on the starting screen: punctuation and quotes, the vowel and matra keys, the five vargas, the remaining consonants, the signs, the conjunct keys, the screen keys and the action keys. There are no rows or gaps: where each key sits, in the old hive grid, is the shell's geometry file's business (spec §3.1). The signs are ં, ઁ, ૅ, ૉ and ઃ; the conjunct keys are ક્ષ, જ્ઞ, શ્ર and ત્ર.

## Generated screens (L156–L163)
All are generated from `main`: every key gets its own ID, records the base key it came from as its source (so the shell draws it there) and keeps that key's array; keys with an action or a screen to open always stay. `નુક્તો` (nukta) maps each consonant that has a nukta form to that form and adds the bare nukta key (`add = ["@઼"]`), and drops every other plain key; `રકાર` (trakar) appends virama + ra to every consonant and conjunct except ra; `રેફ` (rafar) puts ra + virama before them. Trakar and rafar keep the other keys; the screens that drop keys show only what they make plus the function keys, as intended.

## Symbols screen `ચિહ્નો` (L165–L167)
The old symbols page as a set of keys, without arrays except on dash, currency: the ASCII digits beside the script's own digits, arithmetic signs, brackets and other symbols, then the symbols key (back to the letters), the two layout arrows, space and enter. Symbols this script lacks are simply absent.
