# android/app/src/main/kotlin/io/github/niruvt/chakra/Prefs.kt

The app's stored choices and the files it loads.

## WordSourceInfo, LayoutInfo and Prefs (L1–L31)
A layout's word sources (file, format, role) as listed in its file. Choices live in Android's shared preferences. `asset` reads a file the build copied from the repository. A layout also lists the files of its conversion table, if it declares one.

## layouts and master (L33–L50)
Reads the master file's list of layout files and each layout's ID, name and word sources, through the core's TOML reader, so the settings screen lists what the core loads, in the master file's order.

## enabled, level, flags, version (L52–L89)
The enabled layouts (all if none or none valid were chosen), the size level, and three switches: suggestions, a space after a picked suggestion, and learning (all off by default, as spec §4 requires). `touch` only raises the version, so the keyboard rebuilds. Every change raises a version number; the input method rebuilds its engine when it sees a new one. `swipe` reads the swipe-typing switch (off by default).

## settingsToml (L91–L106)
Writes the user settings file of spec §4 that the engine is created with: the UI locale from the system, the enabled layouts and, when suggestions are on, a `[layout."<id>"]` table for every layout with `suggestions`, `auto_space` and `learning`, whenever suggestions or learning are on. The `swipe` flag is written for every layout too; the core ignores it for layouts without `swipe_allowed`.
