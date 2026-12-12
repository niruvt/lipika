# ffi/src/json.rs

Builds the JSON the ABI returns for data too deep for C structs (user decision, M11), using `serde_json`'s `json!` macro. Field names match the Rust names; enums become their TOML or lower-case names.

## messages (L11–L25)
A list of messages as `[{"id", "args", "text"}]`. The text is rendered with the engine's translations in the user's language, or with the built-in English catalog when there is no engine.

## state and open_array (L27–L77)
The logical state of §5.3: layout, screen, pressed key, the open array (key, highlighted element, element ranges with angles, text, combining flag and spoken name, centre and placement), the preview and the suggestions (empty until milestone 8).

## layout (L79–L114)
The whole active layout as shells need it: names, script, direction, swipe permission, backspace default and modes, word sources, languages, spoken names, groups, preview, array templates, screens and swipe screens, the physical section and IPA.

## modes and completions (L116–L125)
Backspace modes as names; completions as `[word, frequency]` pairs, empty when the layout has no lexicon.

## screens, key, array, physical (L127–L176)
Each screen is a list of keys in order; each key gives its ID, source key, text, label, combining flag, array, swipeability, the screen it opens, its action and its long-press.

## action_name, format_name, role_name (L178–L207)
The names used in layout files, so the JSON reads like the TOML.
