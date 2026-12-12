# layouts/devanagari.toml

The Devanagari, the reference layout of the old project layout (milestone 5d): designed fresh in our model on the grid of the old Swarachakra, so that keys sit where the user's hands expect them.

## [layout] (L3–L11)
ID `devanagari`, the native name with an English display name, the ISO 15924 script code, left to right, no swipe. Every ring has the 10 slots of the original with slot 0 straight up (`start_angle = 0`, spec §3.1a). No `backspace` is declared, so the default comes from Unicode (spec §6.1).

## [groups] and [preview] (L13–L25)
`consonants` lists the single consonants, `conjuncts` the conjunct keys, and `ra` the letter ra, so trakar and rafar can leave it out. The preview starts after a virama and shows the typed prefix over every consonant and conjunct (spec §3.1b).

## [defaults] and [chakra.matras] (L27–L32)
Every key gets the `matras` ring unless it says otherwise: the old wheel's ten signs in `append` mode, so a swipe types the consonant followed by the sign, and a tap the bare consonant.

## Key tables (L34–L147)
Punctuation and the signs in the right column are key tables with `chakra = false`, so they type their label and open no ring. The matra key types the aa sign alone and offers every sign of the consonant ring on its own ring; the vowel key types the first independent vowel and offers the others. The `ru` key types ृ and its ring holds the vocalic and loanword letters and signs (ॢ ऋ ॄ ॠ ॲ ऑ ऽ ॆ ॊ ऌ). The danda and quote keys keep the old 10-slot rings with their few entries in the top slots. Trakar, rafar and the other screen keys open their screens for one key (`after_one`), and a long-press locks the nukta screen until nukta is pressed again. The symbols key toggles the symbols screen. Dash and currency carry their rings on the symbols screen. Backspace, space (long-press: next input method), enter and the globe key (next layout) are action keys.

## Main screen (L149–L174)
The old hive grid, position for position (`docs/gaps.md`, item 12, lists what it cannot reach): rows alternate seven and eight positions, with punctuation and quotes down the left, the five vargas in the middle and signs down the right. The second row's last position is empty in the old grid and is a gap here. The right column holds anusvara ं, chandrabindu ँ, the candra signs ॅ and ॉ, and visarga ः. The bottom letter row has ज्ञ, श्र and त्र (प्र has no slot, see `docs/gaps.md`), then nukta, trakar, eyelash-ra and rafar. The last row holds the globe, space and enter.

## nukta screen (L176–L201)
The nukta screen is written by hand: it keeps the grid, replaces each consonant that has a nukta form with that form (with the matra ring), turns the other consonant and conjunct positions into gaps, and keeps every other key, the nukta key included, so a locked nukta screen can be left. A generated screen cannot express this (`docs/gaps.md`, items 1–2).

## eyelash screen (L203–L228)
The eyelash-ra screen is written by hand like the nukta screen: only य and ह become र्‍य and र्‍ह (ra, virama, zero width joiner, consonant); the other consonant and conjunct positions are gaps. A generated screen cannot express this (`docs/gaps.md`, items 1–2).

## Trakar and rafar (L230–L234)
Both are generated from `main`: every consonant and conjunct except ra gets virama + ra appended (trakar) or ra + virama put before it (rafar), in place and with its ring; every other key stays.

## Symbols screen (L236–L270)
The old symbols page, row for row, without rings except on dash and currency: the ASCII digits beside the script's own digits, arithmetic signs, brackets and other symbols, then the symbols key (back to the letters) and the bottom row. Positions whose symbol this script lacks are gaps.
