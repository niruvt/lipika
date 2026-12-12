# android/app/src/main/kotlin/io/github/niruvt/chakra/Prefs.kt

The app's stored choices and the files it loads.

## WordSourceInfo, LayoutInfo and Prefs (L1–L35)
A layout's word sources (file, format, role) as listed in its file. A layout also lists the files of its conversion table, if it declares one. Choices live in Android's shared preferences, among them the layout order, the colour theme and the chakra delay (70 ms unless changed). `asset` reads a file the build copied from the repository.

## layouts, data, master (L37–L58)
`layouts` reads the master file's list of layout files and each layout's ID, name and word sources, through the core's TOML reader. `data` reads a data file and, if the packaging tool stored a compressed file without its `.gz` ending, the same file without it; the core's readers accept both forms.

## ordered, setOrder, theme, chakraDelay (L60–L80)
`ordered` lists the layouts in the order the user dragged them into, with any layout not in that list after them in the master file's order. The theme is stored by its ID. Changing the order or the theme raises the version so the keyboard rebuilds; the chakra delay is read by the keyboard at every touch and needs no rebuild.

## enabled, level, flags, version (L82–L119)
The enabled layouts (all if none or none valid were chosen), the size level, and the switches: suggestions, a space after a picked suggestion, learning and swipe typing (all off by default, as spec §4 requires). `touch` only raises the version, so the keyboard rebuilds. Every change raises a version number; the input method rebuilds its engine when it sees a new one.

## settingsToml (L121–L137)
Writes the user settings file of spec §4 that the engine is created with: the UI locale from the system, the enabled layouts, the `layout_order` from the settings screen and, whenever suggestions, learning or swipe are on, a `[layout."<id>"]` table for every layout with `suggestions`, `auto_space`, `learning` and `swipe` (the core ignores `swipe` for layouts without `swipe_allowed`).
