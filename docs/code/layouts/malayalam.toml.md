# layouts/malayalam.toml

The Malayalam layout (milestone 5d): designed fresh in our model on the grid of the old Swarachakra, so that keys sit where the user's hands expect them.

## [layout] (L3–L11)
ID `malayalam`, the native name with an English display name, the ISO 15924 script code, left to right, no swipe. Every ring has the 10 slots of the original with slot 0 straight up (`start_angle = 0`, spec §3.1a). No `backspace` is declared, so the default comes from Unicode (spec §6.1).

## [groups] and [preview] (L13–L24)
`consonants` lists the single consonants, `conjuncts` the conjunct keys. The preview starts after a virama and shows the typed prefix over every consonant and conjunct (spec §3.1b).

## [defaults] and [chakra.matras] (L26–L31)
Every key gets the `matras` ring unless it says otherwise: the old wheel's ten signs in `append` mode, so a swipe types the consonant followed by the sign, and a tap the bare consonant.

## Key tables (L33–L133)
Punctuation and the signs in the right column are key tables with `chakra = false`, so they type their label and open no ring. The matra key types the aa sign alone and offers every sign of the consonant ring on its own ring; the vowel key types the first independent vowel and offers the others. The chillu key types ർ; its ring holds the chillu letters ൿ ൺ ൻ ൔ ൕ ർ ൽ ൾ ൖ. The quote keys keep the old 10-slot rings with their few entries in the top slots. The symbols key toggles the symbols screen. Dash and currency carry their rings on the symbols screen. Backspace, space (long-press: next input method), enter and the globe key (next layout) are action keys.

## Main screen (L135–L160)
The old hive grid, position for position (`docs/gaps.md`, item 12, lists what it cannot reach): rows alternate seven and eight positions, with punctuation and quotes down the left, the five vargas in the middle and signs down the right. The second row's last position is empty in the old grid and is a gap here. There are no trakar, rafar or nukta screens. The fifth row starts with the au length mark ൌ instead of a danda. The right column holds ം, the short-vowel key എ, the short-sign key െ, avagraha ഽ and ഃ. The seventh row ends with ള and ഴ; the bottom letter row has റ, ക്ഷ, ശ്ര, the vertical-bar virama ഻, ഩ, ഺ and the ra sign ്ര. The last row holds the globe, space and enter.

## Symbols screen (L162–L196)
The old symbols page, row for row, without rings except on dash, currency and (here) the fraction key ൳, whose ring holds the Malayalam fraction signs: the ASCII digits beside the script's own digits, arithmetic signs, brackets and other symbols, then the symbols key (back to the letters) and the bottom row. Positions whose symbol this script lacks are gaps.
