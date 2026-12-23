# scripts/android-hive.py

Makes `android/app/src/main/assets/shell/hive.toml` once from the old app (`niruvt/swarachakra`), so the Android keyboard keeps the old key positions (milestone A1). Run by hand: `python3 -I scripts/android-hive.py <old repo> android/app/src/main/assets/shell/hive.toml`. Since R1 it writes only the shared grids and sizes; each layout's key placement and wheel data are hand-edited in its pack's `android.toml`.

## Constants (L1–L10)
Android's XML namespace, the five old size files in our order (smallest first), the width of the small layout-arrow keys beside space, the hive rows that make up the compact grid, and the Latin base key height.

## fraction, grid, split_space, space_y, overlaps, common_gap (L13–L81)
Reads an old keyboard XML: key widths and gaps are percentages of the width, heights of the height; it walks the rows, adding gaps and widths, and keeps every visible key as a slot named by its old code. `split_space` then rebuilds the bottom row (A4). The globe key is gone on Android, so its slot becomes the emoji key's. Every key of the row is laid out with one common gap: the most frequent gap between neighbouring keys of the other rows (0 on the hive, where the outlines separate keys). The row starts after any taller key reaching into it from the left (the hive's symbols key), the other keys keep their widths, and the space bar takes what is left, so it widens by the width the emoji key no longer takes from it. Since A6 two narrow slots (`ARROW_W`, 6 % of the width) flank the space bar, `@string/previous_layout` on its left and `@string/next_layout` on its right, and space gives up their width; `SPECIAL` maps them to the `previous` and `globe` keys every layout has. Latin's key list already names them in this order, so it is zipped with the grid's slots without filtering.

## compact (L84–L89)
Makes the compact grid from one level of the hive's main grid: it keeps only the rows named in `COMPACT_ROWS`, moves them up so they follow each other with the hive's own row spacing, and shortens the grid's height by the rows left out. The hive has none of the old app's Japanese or Korean keyboards, and nine hive rows would leave most of the keyboard empty for these layouts.

## main (L92–L101)
Reads the hive's main and symbols grids at every size level, derives the compact grid from the main one, reads the QWERTY grid, and writes them.

## number, quote, write and the entry point (L104–L142)
Writes the TOML: compact numbers, JSON-style quoted strings (valid TOML), the chakra and size sections, and every grid level.
