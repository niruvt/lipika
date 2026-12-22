# scripts/android-hive.py

Makes `android/app/src/main/assets/shell/hive.toml` once from the old app (`niruvt/swarachakra`) and our layouts, so the Android keyboard keeps the old key positions (milestone A1). Run by hand: `python3 -I scripts/android-hive.py <old repo> layouts android/app/src/main/assets/shell/hive.toml`. It prints what it could not place.

## Constants (L1–L55)
Android's XML namespace, the five old size files in our order (smallest first), the old language files per layout, the old special key codes, a few hand-checked matches (Marathi and Hindi ऱ्य, Asomiya শ্ৰ ত্ৰ, Malayalam ഻), the Latin base key height, and two symbols whose old and new characters differ. `COMPACT` places the Japanese and Korean main screens by hand (L1): slot → key ID on the compact grid, with the gojūon rows and the initial consonants on the hive's five- and six-key rows and the screen keys around them. `COMPACT_ROWS` names the hive rows the compact grid keeps (the first three key rows, the row with the symbols key and the space row). `SHARE_EMPTY` lists the Japanese keys whose empty wheel slots are shared (や, ヤ and the 拗音 letters on every 拗音 screen). `DIGIT_SLOTS` puts the digits of the Japanese and Korean symbols screens where the hive's symbols grid has its digits. Marathi and Hindi are separate layouts placed from the same old language file (MainLanguage), with the same hand-checked ऱ्य.

## fraction, grid, split_space, space_y, overlaps, common_gap (L58–L118)
Reads an old keyboard XML: key widths and gaps are percentages of the width, heights of the height; it walks the rows, adding gaps and widths, and keeps every visible key as a slot named by its old code. `split_space` then rebuilds the bottom row (A4). The globe key is gone on Android, so its slot becomes the emoji key's. Every key of the row is laid out with one common gap: the most frequent gap between neighbouring keys of the other rows (0 on the hive, where the outlines separate keys). The row starts after any taller key reaching into it from the left (the hive's symbols key), the other keys keep their widths, and the space bar takes what is left, so it widens by the width the emoji key no longer takes from it.

## compact (L121–L126)
Makes the compact grid from one level of the hive's main grid: it keeps only the rows named in `COMPACT_ROWS`, moves them up so they follow each other with the hive's own row spacing, and shortens the grid's height by the rows left out. The hive has none of the old app's Japanese or Korean keyboards, and nine hive rows would leave most of the keyboard empty for these layouts.

## labels (L129–L137)
Reads the old code → character table of a language file.

## keys_of, symbols_screen, opener (L140–L163)
Our side: a screen's key IDs with their labels (the globe key, `next_layout`, is left out, so it is never placed), the layout's symbols screen, and the key that opens a given screen.

## place and order (L166–L191)
Matches slots to keys: special codes first, then by character, also without a leading consonant (the old ক + ৃ shows as কৃ). A key without a match goes to the first free slot and is reported, so new keys (ৎ, ୟ) still appear and can be reviewed. The result keeps the grid's reading order.

## screen_openers (L194–L207)
Finds our nukta, trakar and rafar keys from the screens they open (a mapped screen, a suffix screen, a prefix screen) for the old codes 121, 52 and 53.

## main (L210–L261)
Reads the grids, places every Indic layout's main and symbols screens, places Japanese and Korean main screens from `COMPACT` on the compact grid and their symbols screens on the hive's symbols grid (digits in the digit slots, the rest in free slots, as reported), and places Latin by list order on the QWERTY grid, whose order our Latin lists follow once the globe key is taken out of them. It also writes `overflow = 0.5` in the chakra section.

## number, quote, write (L264–L315)
Writes the TOML: compact numbers, JSON-style quoted strings (valid TOML), the chakra, size and wheel sections (a `share_empty` list per layout in `SHARE_EMPTY`), every grid level and every placement.
