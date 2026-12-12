# scripts/android-hive.py

Makes `android/app/src/main/assets/shell/hive.toml` once from the old app (`niruvt/swarachakra`) and our layouts, so the Android keyboard keeps the old key positions (milestone A1). Run by hand: `python3 -I scripts/android-hive.py <old repo> layouts android/app/src/main/assets/shell/hive.toml`. It prints what it could not place.

## Constants (L1–L34)
Android's XML namespace, the five old size files in our order (smallest first), the old language files per layout, the old special key codes, a few hand-checked matches (Devanagari ऱ्य, Asomiya শ্ৰ ত্ৰ, Malayalam ഻), the Latin base key height, and two symbols whose old and new characters differ.

## fraction and grid (L37–L60)
Reads an old keyboard XML: key widths and gaps are percentages of the width, heights of the height; it walks the rows, adding gaps and widths, and keeps every visible key as a slot named by its old code.

## labels (L63–L71)
Reads the old code → character table of a language file.

## keys_of, symbols_screen, opener (L74–L95)
Our side: a screen's key IDs with their labels, the layout's symbols screen, and the key that opens a given screen.

## place and order (L98–L123)
Matches slots to keys: special codes first, then by character, also without a leading consonant (the old ক + ৃ shows as কৃ). A key without a match goes to the first free slot and is reported, so new keys (ৎ, ୟ) still appear and can be reviewed. The result keeps the grid's reading order.

## screen_openers (L126–L139)
Finds our nukta, trakar and rafar keys from the screens they open (a mapped screen, a suffix screen, a prefix screen) for the old codes 121, 52 and 53.

## main (L142–L179)
Reads the grids, places every Indic layout's main and symbols screens, and places Latin by list order on the QWERTY grid, whose order our Latin lists follow.

## number, quote, write (L182–L227)
Writes the TOML: compact numbers, JSON-style quoted strings (valid TOML), the chakra, size and wheel sections, every grid level and every placement.
