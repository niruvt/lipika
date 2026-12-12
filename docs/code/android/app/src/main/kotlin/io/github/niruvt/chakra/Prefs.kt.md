# android/app/src/main/kotlin/io/github/niruvt/chakra/Prefs.kt

The app's stored choices and the files it loads.

## LayoutInfo and Prefs (L1–L20)
Choices live in Android's shared preferences. `asset` reads a file the build copied from the repository.

## layouts and master (L21–L31)
Reads the master file's list of layout files and each layout's ID and name, through the core's TOML reader, so the settings screen lists what the core loads, in the master file's order.

## enabled, level, version (L33–L49)
The enabled layouts (all if none or none valid were chosen) and the size level. Every change raises a version number; the input method rebuilds its engine when it sees a new one.

## settingsToml (L51–L57)
Writes the user settings file of spec §4 that the engine is created with: the UI locale from the system and the enabled layouts.
