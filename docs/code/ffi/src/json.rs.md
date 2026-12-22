# ffi/src/json.rs

Builds the JSON the ABI returns for data too deep for C structs (user decision, M11), using `serde_json`'s `json!` macro. Field names match the Rust names; enums become their TOML or lower-case names.

## messages (L11–L25)
A list of messages as `[{"id", "args", "text"}]`. The text is rendered with the engine's translations in the user's language, or with the built-in English catalog when there is no engine.

## state and open_array (L27–L95)
The logical state of §5.3: layout, screen, pressed key, the open array (key, highlighted element, element ranges with angles, text, combining flag and spoken name, centre and placement), the preview the suggestions with their kind, whether the emoji screen is enabled, and the open emoji screen (whether its data is there yet, `loaded`; categories, chosen category, emojis with names and variants, query, recents) (`completion`, `suffix`, `next_word`, `conversion`). The kind `DeleteChoice` is written as `delete_choice`.

## layout, layout_info and conversion_source (L97–L167)
The whole active layout as shells need it: names, short name, script, direction, swipe permission, backspace default and modes, word sources, the conversion engine and its sources, languages, spoken names, groups, preview, array templates, screens and swipe screens, the physical section and IPA. `layout_info` lists every loaded layout's header (ID, name, display names, short name, word sources, conversion sources, affix file), and `conversion_source` names a conversion file's format (`table` or `skk`).

## modes and completions (L169–L178)
Backspace modes as names; completions as `[word, frequency]` pairs, empty when the layout has no lexicon.

## screens, key, array, physical (L180–L229)
Each screen is a list of keys in order; each key gives its ID, source key, text, label, combining flag, array, swipeability, the screen it opens, its action and its long-press.

## action_name, format_name, role_name (L231–L263)
The names used in layout files, so the JSON reads like the TOML. The role `affixes` is named too. The key action `layouts` is named too.
