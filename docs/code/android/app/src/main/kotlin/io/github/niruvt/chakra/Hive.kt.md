# android/app/src/main/kotlin/io/github/niruvt/chakra/Hive.kt

Reads the shell's visual configuration, `assets/shell/hive.toml` (spec §2: placement lives in the shell, keyed by key ID).

## Slot, Grid, Placement (L1–L15)
A slot is one place on a grid: its name and its rectangle as fractions of the screen width (x, w) and height (y, h). A grid is a list of slots and its total height. A placement says, for one layout, which grids it uses, which screen is its symbols screen, and which key ID sits in which slot.

## Hive (L17–L32)
Takes the JSON of the file and reads the chakra radius (a fraction of the smaller screen side, smaller on tablets), the start angle, the number of size levels and the default, and the Latin height table. `overflow` says how far, in radii, a chakra may reach past the screen edges before the core moves it (0 when the file does not say).

## placement and perKeyAngles (L33–L49)
Look up one layout's placement and its per-key wheel angles (Malayalam's എ wheel turned by 15°).

## grid and latinScale (L51–L77)
Indic grids have one version per size level. The Latin grid has one version; for other levels it is stretched vertically so its key height matches that level's Latin key height, as the old app scaled it.

## strings (L79–L80)
Turns a JSON object into a map of texts.
