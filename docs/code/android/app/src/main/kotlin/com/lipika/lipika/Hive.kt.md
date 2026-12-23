# android/app/src/main/kotlin/com/lipika/lipika/Hive.kt

Reads the shell's visual configuration, `assets/shell/hive.toml` (spec §2: placement lives in the shell, keyed by key ID).

## Slot, Grid, Placement (L1–L15)
A slot is one place on a grid: its name and its rectangle as fractions of the screen width (x, w) and height (y, h). A grid is a list of slots and its total height. A placement says, for one layout, which grids it uses, which screen is its symbols screen, and which key ID sits in which slot.

## Hive (L17–L34)
Takes the JSON of the file and reads the chakra radius (a fraction of the smaller screen side, smaller on tablets), the start angle, the number of size levels and the default, and the Latin height table. The placement and wheel tables start as whatever the file holds (since R1, nothing). `overflow` says how far, in radii, a chakra may reach past the screen edges before the core moves it (0 when the file does not say).

## setPacks and merged (L37–L50)
Since R1 each layout's placement and wheel data come from its pack's `android.toml`, not from `hive.toml`. `setPacks` takes those files (as JSON) and rebuilds the placement and wheel tables from what `hive.toml` itself still holds plus every pack's tables; `merged` copies the tables' entries one after another, so a later file's entry for the same layout wins. The keyboard calls it on every rebuild, so a pack installed or removed meanwhile is seen at once.

## placement, perKeyAngles and shareEmpty (L52–L71)
Look up one layout's placement, its per-key wheel angles (Malayalam's എ wheel turned by 15°) and the keys whose empty wheel slots are shared (Japanese や and the 拗音 letters).

## grid and latinScale (L73–L99)
Indic grids have one version per size level. The Latin grid has one version; for other levels it is stretched vertically so its key height matches that level's Latin key height, as the old app scaled it.

## strings (L101–L103)
Turns a JSON object into a map of texts.
