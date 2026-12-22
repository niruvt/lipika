# android/app/src/main/kotlin/io/github/niruvt/chakra/Prefs.kt

The app's stored choices and the files it loads.

## WordSourceInfo, LayoutInfo, LayoutSource, Startup and Prefs (L1–L51)
A layout's word sources (file, format, role) as listed in its file. A layout also lists the files of its conversion table, if it declares one, its short name, and the installed pack it comes from (none for Latin, which the app carries). `LayoutSource` says where a layout file is: a file name, and the pack it lives in (none for the app's own `layouts/`). `Startup` is what the keyboard needs to start: the master file, the ID → source map, the enabled layout files' bytes, and the enabled IDs in the user's order. Choices live in Android's shared preferences, among them the layout order, the colour theme, the chakra delay (70 ms unless changed), the cached ID → source map and a counter that changes whenever packs are installed or removed. `asset` reads a file the build copied from the repository.

## layoutBytes and wordData (L53–L61)
Read a layout file or one of its data files from where it lives: the app's assets (`layouts/`, `words/`) for Latin, or the pack's folder in the app's private storage (`files/packs/<id>/`, P3).

## layouts (L63–L79)
Used by the settings screen: every available layout (the app's and the installed packs'), with its ID, name, word sources and pack, read through the core's TOML reader. A layout's `[inflection] affixes` file is passed first, as a Hunspell source with the role `affixes`. A layout file that cannot be read is skipped.

## layoutFiles, packsChanged and disable (L81–L137)
`layoutFiles` maps each available layout ID to its source: the master file's entries that the app itself carries (since P3 only Latin; the master still names every layout, for the default order), then every layout file of every installed pack. Finding an ID means reading the layout file, so the map is kept in the preferences under a key made of the app's install time and the packs counter, and read anew only after an app update or a pack change. An ID seen twice keeps its first source. `packsChanged` moves the counter on and asks the keyboard to rebuild. `disable` switches the given layouts off before their pack is removed.

## startup, fromInfo and installStamp (L139–L178)
`startup` picks the enabled layouts (all if none or none valid were chosen), reads only their files, and pairs them with the master file, which only orders them (spec §3.1c). `fromInfo` turns the engine's `layout_info` answer into `LayoutInfo`s, with the affix file first among the sources and the file and pack from the map.

## data and master (L180–L184)
`data` reads a data file the app carries and, if the packaging tool stored a compressed file without its `.gz` ending, the same file without it; the core's readers accept both forms. `master` is the master file's bytes.

## ordered, orderedIds, setOrder, theme, chakraDelay (L186–L211)
`orderedIds` lists IDs in the order the user dragged them into, with any not in that list after them in the master file's order; `ordered` does the same for layout headers. The theme is stored by its ID. Changing the order or the theme raises the version so the keyboard rebuilds; the chakra delay is read by the keyboard at every touch and needs no rebuild.

## enabled, enabledIds, level, flags, version (L213–L255)
The enabled layouts (all if none or none valid were chosen), the size level, and the switches: suggestions, learning and swipe typing (all off by default, as spec §4 requires). `touch` only raises the version, so the keyboard rebuilds. Every change raises a version number; the input method rebuilds its engine when it sees a new one. `backspaceQuick` is the window for quick backspace taps (300 ms unless changed); changing it rebuilds the keyboard.

## settingsToml (L257–L273)
Writes the user settings file of spec §4 for the loaded layouts: the UI locale from the system, the loaded layouts as both `enabled` and `layout_order` (already in the user's order), `backspace_quick_ms`, and a `[layout."<id>"]` table per layout with `suggestions`, `learning` and `swipe` when any is on. For the first, quick engine (`full` false) suggestions and learning are written as off, so it neither suggests from an empty lexicon nor saves learning data; swipe keeps the user's choice (the core ignores it for layouts without `swipe_allowed`).
