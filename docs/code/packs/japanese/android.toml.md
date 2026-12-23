# packs/japanese/android.toml

Where the Android keyboard puts each key of this layout (spec §3.1g, `role = placement`). The core checks only that it is TOML and carries the pack's version; the Android shell reads it next to the shared grids of `android/app/src/main/assets/shell/hive.toml`. Hand-edited.

## version (L1)
The pack's version, the same as in `pack.toml`.

## [placement.japanese] (L3–L8)
Which grid the main and symbols screens use (`main_grid`, `symbols_grid`, named grids of `hive.toml`), which screen of the layout is its symbols screen, and two tables mapping each grid slot to the ID of the key that sits there (`main`, `symbols`). Slots are the old Swarachakra's key codes or `@string/…` names for the shared action keys; every key of the screen must have a slot (checked by the ABI test `the_android_hive_places_existing_keys`).

## [wheel.japanese] (L10–L11)
Wheel data for this layout's chakras, sent to the core with `SetWheel`: `share_empty` lists the keys whose empty elements give their angle to their neighbours (spec §7.2).
