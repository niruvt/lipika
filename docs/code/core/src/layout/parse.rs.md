# core/src/layout/parse.rs

Turns a layout file into a `Layout` and checks every rule of spec §3. Reading happens in stages: the header, `[defaults]`, ring templates, key tables, the screens, then cross-checks that need everything at once (do referenced templates and screens exist? is the IPA text producible?). All errors are collected along the way. Only a file with no errors at all becomes a layout.

## Imports and field lists (L1–L44)
`use super::*` brings in everything from the layout model (`super` is the parent module). NFC normalization comes from the text module. The constants list which field names each kind of table may contain: the top level, `[layout]` (now with `directions` and `start_angle`), a word source, the two attributes every level shares (`chakra`, `swipeable`), what a row (`keys`) and a key (`label`, `opens`, `action`, `mode`) may add, `opens`, a ring, `[physical]` and a screen. Anything else is an unknown field, which is how the removed visual fields `width` and `shade` are now rejected.

## parse_layout (L46–L90)
The entry point. It opens the file (size, UTF-8, TOML, `format_version`) and creates a `Parser`, the working state. It checks the top-level field names and reads the header, whose slot count and start angle the rings inherit. Then it reads `[defaults]`, the ring templates, the key tables, the `screen` arrangement (required), the optional `swipe_screen` arrangement, `[physical]` and `[ipa]`. Keys are read before screens because rows refer to them. Then come the cross-checks: template references, screen references from `opens`, and IPA coverage. If any error was recorded, the full list goes back. Otherwise the pieces are assembled into a `Layout`, with `ltr` as the direction when none was given, and returned with the warnings.

## ChakraAttr, Attrs, KeyDef, Header, ScreenSet, Parser (L92–L140)
Working types that never leave this file. A chakra attribute is off (`chakra = false`), a template name, or an inline ring. `Attrs` holds the attributes one level set; each may be unset. `KeyDef` is a `[key.id]` table before it is placed in a row, including its own ring `mode`. `Header` gathers `[layout]`. `ScreenSet` is one arrangement plus the key IDs it uses. `Parser` holds the error and warning collector, the template references found so far, the layout's slot count and start angle, and the parsed templates.

## header, directions, start_angle (L143–L196)
`[layout]` must exist. `id`, `name` and `script` are required non-empty text, and the script code must have the ISO 15924 shape, one capital and three small letters (`Deva`, `Arab`). `display_names` becomes a map of locale to name. `direction` and `swipe_allowed` are optional. `directions` must lie in 2–12 and `start_angle` must be a finite number of degrees (default 0). The same two readers serve rings that override them. Each word source is read in turn and keeps its position in the error path.

## required_text, string_map, strings, word_source (L198–L247)
Small readers. `required_text` insists on a non-empty string and normalizes it to NFC. `string_map` reads a table whose values must all be strings (display names, the physical key map). `strings` reads an array of strings for IPA values. A word source must be a table with a non-empty `file` and `format` and a `role` of `words`, `suffixes` or `ngrams`.

## defaults and attrs (L249–L288)
`[defaults]` may hold only the shared attributes. `attrs` reads them at any level. A template name is remembered with its path so it can be checked once all templates are known. An inline ring table is allowed only on a key; elsewhere it is the wrong type. `chakra = true` is rejected, because only a name, a ring or `false` means something.

## chakras, ring, ring_entries (L290–L361)
Each `[chakra.<name>]` template and each inline ring go through `ring`. The ring may set its own `directions`, `start_angle` and `mode`; otherwise it inherits the layout's slot count and start angle, and the mode is `replace`. A ring that needs the layout's slot count when the layout gives none is reported as a missing `layout.directions`. The entries are normalized to NFC; empty entries are allowed. A ring whose length differs from its slot count is rejected with both numbers, and so is a ring whose every slot is empty. An entry of the wrong type is reported and kept as an empty placeholder, so the length check still counts every entry.

## physical_slots (L363–L406)
Decides which slot each of the eight physical directions selects. Explicit entries in the ring's `physical` table are used when valid; a slot outside the ring is rejected. Every other direction takes the nearest slot by angle, taking the ring's start angle into account. Direction *i* sits at *i*·45°, so its position in slots is (*i*·45° − start) × n / 360. Rounding that half up gives the nearest slot, and on an exact tie the clockwise one. A tie produces the `layout-direction-tie` warning naming the ring, the direction and the chosen slot. With the original 10-slot ring at −18°, north and south fall exactly between two slots, so such layouts warn unless their rings give a physical table.

## keys, key_def, opens (L408–L448)
Each `[key.<id>]` becomes a `KeyDef`: its attributes (where an inline ring is allowed), an NFC label, an optional `opens` (a target screen and a return mode, both required), an optional action and an optional ring mode. These are stored by ID until rows refer to them.

## screen_set and rows (L450–L517)
`screen_set` reads one arrangement (`screen` or `swipe_screen`); every arrangement must contain a screen called `main`, the starting screen. A screen without rows is rejected as an empty screen. Each row must be a table with `keys` and may set the shared attributes. An empty `keys` list is an empty row.

## row and resolve (L519–L583)
Each row entry is a string. `@id` (an `@` followed by at least one character) must name an existing `[key.id]`; the ID is recorded as used by this arrangement. A lone `@` is ordinary text. An empty string is rejected. Every key is resolved with key > row > defaults for its chakra and `swipeable`. A template name becomes a copy of the template, an inline ring is taken as is, and `false` means no ring. The key's own `mode`, if set, replaces the ring's. Label, `opens` and action exist only on key tables.

## physical and ipa (L585–L624)
`[physical]` needs a `source` (`os` or `map`) and may have a `map` of key codes to text. Each IPA entry maps output text to one IPA string or a list of them. Empty strings and lists are rejected, and text and values are normalized to NFC.

## check_chakra_refs and check_opens (L626–L658)
Every template name recorded by `attrs` must exist; each unknown one is reported where it was written. A key's target screen must exist in every arrangement that uses the key, and a key used nowhere must still point to a screen of some arrangement.

## check_ipa (L660–L689)
Collects all text the layout can produce: every key's own text and the physical map values (the "bases"), and every ring entry of every key. An IPA entry is fine if it is one of these, or a base followed by a ring entry (such as consonant + vowel sign, "का"). Anything else produces `layout-ipa-absent-text`, only a warning (spec §3.4).

## reference, is_present, is_script_code, message helpers (L692–L721)
`reference` splits `@id` into `id`. `is_present` is the IPA test described above. `is_script_code` checks the four-letter shape. The last two build the reference-error messages with the path and the missing name.
