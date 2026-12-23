# packs/marathi/layout.toml

The Marathi layout (milestones 5d and its follow-up; split from the former shared Devanagari layout, which also served Hindi, in I1): designed fresh in our model after the old Swarachakra. It lists which keys each screen has and what they type; placement is the shell's. Line 1, `version = N`, is the pack's version, shared by every hand-written file of the pack (spec §3.1g); the core ignores it.

## [layout] (L4–L12)
ID `marathi`, the native name मराठी with the English display name Marathi, the ISO 15924 script code, left to right, no swipe. No `backspace` is declared, so the default comes from Unicode (spec §6.1). Wheel angles are not part of the layout: the shell sends them with `SetWheel` (the original orientation is 0°, element 0 straight up). `languages = ["mr"]` names the language whose CLDR exemplar characters the coverage check looks for (spec §3.1d). `word_sources` names Shantanu Oak's Marathi Hunspell dictionary `mr-hunspell.dic.gz` under this pack's `imported/` (sources in `pack.toml`).

## [groups] and [preview] (L14–L26)
`consonants` lists the single consonants, `conjuncts` the conjunct keys, and `ra` the letter ra, so trakar and rafar can leave it out. The preview starts after a virama and shows the typed prefix over every consonant and conjunct (spec §3.1b).

## [defaults] and [array.matras] (L28–L33)
Every key gets the `matras` array unless it says otherwise: the old wheel's ten signs in `append` mode, so a swipe types the consonant followed by the sign, and a tap the bare consonant.

## Key tables (L35–L156)
Keys whose text is clear are named by that text (`[key."."]`, `[key."।"]`); the screens and the keys that open them have native names where a native speaker confirmed them, English ones otherwise (`docs/gaps.md`, "Names for native-speaker review"). Punctuation and signs have `array = false`, so they type their label and open no wheel. The matra key types the aa sign alone and offers every sign of the consonant array; the vowel key types the first independent vowel and offers the others. The `ृ` key types ृ; its array holds the vocalic and loanword letters and signs (ॢ ऋ ॄ ॠ ॲ ऑ ऽ ॆ ॊ ऌ). The danda and quote keys keep the old 10-element arrays with their few entries first. Trakar, rafar and the other screen keys open their screens for one key (`after_one`, the default), and a long-press locks the nukta screen until nukta is pressed again. The symbols key toggles the symbols screen. Dash and currency carry their arrays on the symbols screen. Backspace, space (long-press: the list of layouts, `ShowLayouts`), enter, the globe key (next layout, drawn ▸ right of space) and `previous` (previous layout, ◂ left of space, A6) are action keys. The ॅ key has a ten-element array with only ऍ, at element 6, the direction of ए on the अ key. The `emoji` key (action `emoji`) opens the emoji screen; the shell places it at the left end of the space bar, as wide as the globe key (user decision, M8c).

## Main screen (L158–L158)
The set of keys on the starting screen: punctuation and quotes, the vowel and matra keys, the five vargas, the remaining consonants, the signs, the conjunct keys, the screen keys and the action keys. There are no rows or gaps: where each key sits, in the old hive grid, is the shell's geometry file's business (spec §3.1). The right-column signs are anusvara ं, chandrabindu ँ and the candra signs ॅ and ॉ, plus visarga ः; the conjunct keys are क्ष, ज्ञ, श्र and त्र (प्र has no key, see `docs/gaps.md`).

## Generated screens (L161–L171)
All are generated from `main`: every key gets its own ID, records the base key it came from as its source (so the shell draws it there) and keeps that key's array; keys with an action or a screen to open always stay. `नुक्ता` (nukta) maps each consonant that has a nukta form to that form and adds the bare nukta key (`add = ["@़"]`), and drops every other plain key; `ऱ्य` (eyelash-ra) maps य and ह to र्‍य and र्‍ह (ra, virama, zero width joiner, consonant) and drops every other plain key; `रकार` (trakar) appends virama + ra to every consonant and conjunct except ra; `रफार` (rafar) puts ra + virama before them. Trakar and rafar keep the other keys; the screens that drop keys show only what they make plus the function keys, as intended.

## Symbols screen `चिन्हे` (L173–L175)
The old symbols page as a set of keys, without arrays except on dash, currency: the ASCII digits beside the script's own digits, arithmetic signs, brackets and other symbols, then the symbols key (back to the letters), the two layout arrows, space and enter. Symbols this script lacks are simply absent.

## [inflection] (L177–L204)
The affix file `mr-hunspell.aff` (the rules of the same Marathi dictionary) and three hand-written Marathi classes for common noun endings (ला, ने, चा, ची, चे, त, तून, वर, साठी, शी, कडे, पासून), all `applies_to_all`: after a consonant the oblique adds ा (घर → घराला); a final ा becomes ्या (मुलगा → मुलग्याला); after the vowel signs ी ू े ै ो ौ nothing changes (गाडी → गाडीला). Listed for review in `docs/gaps.md`.
