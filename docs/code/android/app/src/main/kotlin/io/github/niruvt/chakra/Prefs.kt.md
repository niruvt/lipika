# android/app/src/main/kotlin/io/github/niruvt/chakra/Prefs.kt

The app's stored choices and the files it loads.

## WordSourceInfo, LayoutInfo, Startup and Prefs (L1–L47)
A layout's word sources (file, format, role) as listed in its file. A layout also lists the files of its conversion table, if it declares one, and its short name. `Startup` is what the keyboard needs to start: a master file of the enabled layouts, the ID → file map, the layout files' bytes, and the enabled IDs in the user's order. Choices live in Android's shared preferences, among them the layout order, the colour theme, the chakra delay (70 ms unless changed) and the cached ID → file map. `asset` reads a file the build copied from the repository.

## layouts (L49–L68)
Used by the settings screen, which may read every layout: the master file's list of layout files and each layout's ID, name and word sources, through the core's TOML reader. A layout's `[inflection] affixes` file is passed first, as a Hunspell source with the role `affixes`.

## layoutFiles, startup, masterFor, fromInfo and installStamp (L70–L139)
`layoutFiles` gives the layout ID of every file in the master file, in its order. Finding an ID means reading the layout file, so the map is kept in the preferences with the app's install time and read anew only after an install or update. `startup` picks the enabled layouts (all if none or none valid were chosen), reads only their files, and writes a master file of just those with `masterFor`, which also carries over the master file's `emoji` switch. `fromInfo` turns the engine's `layout_info` answer into `LayoutInfo`s, with the affix file first among the sources and the file name from the map.

## data and master (L141–L145)
`data` reads a data file and, if the packaging tool stored a compressed file without its `.gz` ending, the same file without it; the core's readers accept both forms. `master` is the master file's bytes.

## ordered, orderedIds, setOrder, theme, chakraDelay (L147–L172)
`orderedIds` lists IDs in the order the user dragged them into, with any not in that list after them in the master file's order; `ordered` does the same for layout headers. The theme is stored by its ID. Changing the order or the theme raises the version so the keyboard rebuilds; the chakra delay is read by the keyboard at every touch and needs no rebuild.

## enabled, enabledIds, level, flags, version (L174–L216)
The enabled layouts (all if none or none valid were chosen), the size level, and the switches: suggestions, learning and swipe typing (all off by default, as spec §4 requires). `touch` only raises the version, so the keyboard rebuilds. Every change raises a version number; the input method rebuilds its engine when it sees a new one. `backspaceQuick` is the window for quick backspace taps (300 ms unless changed); changing it rebuilds the keyboard.

## settingsToml (L218–L234)
Writes the user settings file of spec §4 for the loaded layouts: the UI locale from the system, the loaded layouts as both `enabled` and `layout_order` (already in the user's order), `backspace_quick_ms`, and a `[layout."<id>"]` table per layout with `suggestions`, `learning` and `swipe` when any is on. For the first, quick engine (`full` false) suggestions and learning are written as off, so it neither suggests from an empty lexicon nor saves learning data; swipe keeps the user's choice (the core ignores it for layouts without `swipe_allowed`).
