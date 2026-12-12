# core/src/settings.rs

The user's settings file (spec §4). It is separate from layouts, because layouts are shared and settings belong to the user. Anything absent takes its default, and every privacy feature is off unless switched on.

## Constants (L10–L39)
The supported format version and the allowed ranges. Rust writes `20..=150` for "from 20 up to and including 150". Chord window: 20–150 ms. Dead zone: 0–0.9 of the chakra radius. Hysteresis: 0–0.5 (both chosen with the user). Long-press delay: 200–1500 ms. Then the field lists that `check_fields` uses: the top level, `[global]` and `[layout.<id>]`. `[global]` has no `backspace`: each layout decides its own (spec §3.1, §6.1).

## Settings, GlobalSettings, LayoutSettings (L41–L85)
The model. `Settings` holds the global table and one entry per layout ID. `GlobalSettings` gets its own `Default` (L59–L73) with the documented values: no UI locales, no layout order of its own, every layout enabled (`enabled` is `None`, meaning "not set"), 400 ms long-press, incognito off, 50 ms chord window, dead zone 0.25, hysteresis 0.10, repeat escalation off. `LayoutSettings` defaults to everything off and no backspace choice, so `derive(Default)` is enough. Every opt-in switch starts as `false`.

## BackspaceMode (L87–L96)
The six modes from spec §6. `Grapheme` is marked `#[default]` only so the type has a default; what a layout really defaults to depends on its script (`text::backspace_modes`). `name` gives each mode's TOML spelling, for messages, and `named` maps a spelling back to its mode.

## parse_settings (L123–L151)
Opens the file (size limit, UTF-8, TOML, version), rejects unknown top-level fields, and starts from the defaults. If `[global]` exists, its values replace the defaults one by one. Each `[layout.<id>]` table becomes a `LayoutSettings`; anything that is not a table is an error. If any error was recorded, all errors are returned. Otherwise the settings come back with their (currently always empty) warnings.

## global (L153–L182)
Walks `[global]` field by field. A value that is missing or wrong leaves the default in place, and a wrong value has already been recorded as an error. `ui_locales`, `layout_order` and `enabled` are lists of strings; whether the layout ids exist is checked by the engine, which knows the layouts. Numbers go through the range checks below.

## layout_settings and flag (L184–L197)
A layout's switches are all read through `flag`: absent means off. The optional backspace choice stays "none" when not given, so the layout's own default applies; whether the chosen mode is available for that layout is checked by the engine.

## strings (L199–L210)
Reads a list that must hold non-empty strings (`ui_locales`, `layout_order`, `enabled`). An empty string or a non-string entry is reported with its index.

## millis_in and fraction_in (L212–L230)
Range checks. A value outside its range is reported with the value, the minimum and the maximum, and the default stays in place. The whole-number check first converts to a non-negative 32-bit number, so negative values are caught as out of range too. NaN, the special "not a number" value TOML allows, fails every range check.

The global `emoji` setting, when present, overrides the master file's emoji switch (spec §4, §3.1f); absent, the master file decides.
