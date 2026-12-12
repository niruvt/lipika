# layouts/punjabi.toml

The Punjabi (Gurmukhi) layout (milestone 5d): designed fresh in our model on the grid of the old Swarachakra, so that keys sit where the user's hands expect them.

## [layout] (L3–L11)
ID `punjabi`, the native name with an English display name, the ISO 15924 script code, left to right, no swipe. Every ring has the 10 slots of the original with slot 0 straight up (`start_angle = 0`, spec §3.1a). No `backspace` is declared, so the default comes from Unicode (spec §6.1).

## [defaults] and [chakra.matras] (L13–L18)
Every key gets the `matras` ring unless it says otherwise: the old wheel's ten signs in `append` mode, so a swipe types the consonant followed by the sign, and a tap the bare consonant.

## Key tables (L20–L120)
Punctuation and the signs in the right column are key tables with `chakra = false`, so they type their label and open no ring. The matra key types the aa sign alone and offers every sign of the consonant ring on its own ring; the vowel key types the first independent vowel and offers the others. The rare-signs key types the bare virama ੍; its ring adds ੑ and ੵ. The danda and quote keys keep the old 10-slot rings with their few entries in the top slots. The symbols key toggles the symbols screen. Dash and currency carry their rings on the symbols screen. Backspace, space (long-press: next input method), enter and the globe key (next layout) are action keys.

## Main screen (L122–L147)
The old hive grid, position for position (`docs/gaps.md`, item 12, lists what it cannot reach): rows alternate seven and eight positions, with punctuation and quotes down the left, the five vargas in the middle and signs down the right. The second row's last position is empty in the old grid and is a gap here. Slot 0 of every consonant ring is addak ੱ instead of a halant, so there is no halant preview. The right column holds bindi ਂ, adhak-bindi ਁ, tippi ੰ, a gap and visarga ਃ. ਸ਼ and ੜ take the sha and ssha slots, ਲ਼ the lla slot, and the pairin keys ੍ਯ ੍ਰ ੍ਵ (without rings) the conjunct slots; the bottom letter row also has the bare nukta mark ਼. There are no trakar, rafar or nukta screens. The last row holds the globe, space and enter.

## Symbols screen (L149–L183)
The old symbols page, row for row, without rings except on dash and currency: the ASCII digits beside the script's own digits, arithmetic signs, brackets and other symbols, then the symbols key (back to the letters) and the bottom row. Positions whose symbol this script lacks are gaps.
