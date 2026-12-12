# android/app/src/main/kotlin/io/github/niruvt/chakra/ThemeActivity.kt

The colour-theme picker, as in Swarachakra: every theme is a plain colour tile without a name (names would mean little in other languages; people pick by colour). A tap selects a theme and rings its tile.

## Fields and onCreate (L19–L60)
Builds a three-column grid of 72 dp tiles with 12 dp margins, one per theme in `Theme.ALL`, each labelled for screen readers by its ID. Tapping a tile stores the theme, which also tells the keyboard to rebuild in the new colours.

## mark and dp (L62–L79)
Puts a 3 dp ring in the theme's main colour around the selected tile; the tile's padding leaves room so the ring shows.

## Swatch (L81–L107)
A tile draws a small picture of the theme: the background as a rounded square, a key and a function key along the bottom, and a little chakra (main colour, a highlighted slice in the light colour, a white centre).

## companion (L109–L121)
Tile sizes and the swatch's proportions.
