# core/src/layout/parse.rs

Turns a layout file into a `Layout` and checks every rule of spec §3. Reading happens in stages, from the header to the keys and screens, and then cross-checks that need everything at once (do referenced chakras and screens exist? is the IPA text producible?). All errors are collected along the way. Only a file with no errors at all becomes a layout.

## Imports and field lists (L1–L42)
`use super::*` brings in everything from the layout model (`super` is the parent module). NFC normalization comes from the text module. The constants list which field names each kind of table may contain: the top level, `[layout]`, a word source, the four attributes every level shares (`chakra`, `shade`, `swipeable`, `width`), and what a row (`keys`), a key (`label`, `opens`, `action`), `opens`, a chakra template, `[physical]` and a screen may add. Anything else is an unknown field.

## parse_layout (L44–L84)
The entry point. It opens the file (size, UTF-8, TOML, `format_version`) and creates a `Parser`, the working state. It checks the top-level field names, then reads in order: the header, `[defaults]`, chakra templates, key tables, the `screen` arrangement (required), the optional `swipe_screen` arrangement, `[physical]` and `[ipa]`. Keys are read before screens because rows refer to them. Then come the cross-checks, which need the complete picture: chakra references, screen references from `opens`, and IPA coverage. If any error was recorded, the full list goes back. Otherwise the pieces are assembled into a `Layout`, with `ltr` as the direction when none was given, and returned with the warnings.

## Attrs, KeyDef, Header, ScreenSet, Parser (L86–L123)
Working types that never leave this file. `Attrs` holds the four shared attributes as one level set them; each may be unset. Its `chakra` has three states: unset, set to "no chakra" (`chakra = false`), or set to a template name. That is why its type is an `Option` inside an `Option`. `KeyDef` is a `[key.id]` table before it is placed in a row. `Header` gathers `[layout]`. `ScreenSet` is one arrangement plus the key IDs it uses. `Parser` holds the error/warning collector and the chakra references found so far.

## header (L126–L155)
`[layout]` must exist. `id`, `name` and `script` are required non-empty text, and the script code must have the ISO 15924 shape, one capital and three small letters (`Deva`, `Arab`). `display_names` becomes a map of locale to name. `direction` and `swipe_allowed` are optional. Each word source is read in turn and keeps its position in the error path.

## required_text, string_map, strings (L157–L189)
Small readers. `required_text` insists on a non-empty string and normalizes it to NFC. `string_map` reads a table whose values must all be strings (display names, the physical key map). `strings` reads an array of strings for IPA values.

## word_source (L191–L206)
A word source must be a table with a non-empty `file` and `format` and a `role` of `words`, `suffixes` or `ngrams`. File and format are read before the role, so all three are checked even when the role is wrong.

## defaults, attrs, width (L208–L250)
`[defaults]` may hold only the four shared attributes. `attrs` reads them at any level (defaults, row or key). A chakra name is remembered with its path so it can be checked once all templates are known. `chakra = true` is rejected, because only a name or `false` means something. A width must be a finite number greater than zero.

## chakras and chakra (L252–L295)
Each `[chakra.<name>]` is read on its own. `directions` must be 4, 8 or 12. The ring is read even if `directions` is wrong, so its own errors still show. A ring whose length differs from `directions` is rejected with both numbers. A valid template also gets its physical slot table.

## ring (L297–L311)
Reads the ring entries in NFC. An entry of the wrong type is reported, and an empty placeholder takes its place, so the ring length still counts every entry and the length check stays honest.

## physical_slots (L313–L347)
Decides which ring slot each of the eight physical directions selects. Explicit entries in the template's `physical` table are used when valid; a slot outside the ring is rejected. Every other direction takes the nearest slot by angle. Direction *i* sits at *i*·45°, and slot *s* at *s*·360°/*n*, so the exact position is *i*·*n*/8. Rounding that up from the half (adding 4 before dividing by 8) gives the nearest slot, and on an exact tie it gives the clockwise one. A tie happens only with 4 or 12 directions, for the diagonals, and it produces the `layout-direction-tie` warning naming the chakra, direction and chosen slot.

## keys, key_def, opens (L349–L388)
Each `[key.<id>]` becomes a `KeyDef`: its attributes, an NFC label, an optional `opens` (a target screen and a return mode, both required) and an optional action. These are stored by ID until rows refer to them.

## screen_set (L390–L415)
Reads one arrangement (`screen` or `swipe_screen`). Every screen is a table whose rows are read by `rows`. A screen that produced rows is kept. Every arrangement must contain a screen called `main`, the starting screen; this was decided in this milestone and is listed as open for confirmation.

## rows (L417–L457)
A screen without rows is rejected as an empty screen. Each row must be a table. It may set the shared attributes plus `keys`, and `keys` is required. An empty `keys` list is an empty row. Otherwise the row's attributes are read and its keys resolved.

## row (L459–L502)
The heart of attribute precedence. Each entry is a string. `@id` (an `@` followed by at least one character) must name an existing `[key.id]`; the ID is recorded as used by this arrangement. A lone `@` is ordinary text. An empty string is rejected. Every key is resolved with key > row > defaults, and the widths are added up. A row wider than 12 produces the `layout-row-too-wide` warning.

## physical (L504–L518)
`[physical]` needs a `source` (`os` or `map`) and may have a `map` of key codes to text.

## ipa (L520–L543)
Each entry maps output text to one IPA string or a list of them. Empty strings and empty lists are rejected; the spec asks only that values be non-empty. Text and values are normalized to NFC, so an entry matches the layout's normalized text.

## check_chakra_refs (L545–L554)
Now that all templates are known, every chakra name recorded by `attrs` is checked. Each unknown one is reported at the place where it was written.

## check_opens (L556–L577)
A key's target screen must exist in every arrangement that uses the key. A key used nowhere must still point to a screen of some arrangement, so even unused keys cannot hold broken references.

## check_ipa (L579–L609)
Collects all text the layout can produce: literal keys from both arrangements and physical map values (the "bases"), plus the ring entries. An IPA entry is fine if it is one of these, or a base followed by a ring entry (such as consonant + vowel sign, "का"). Anything else produces `layout-ipa-absent-text`. It is only a warning, so a layout with surplus IPA still loads (spec §3.4).

## reference, resolve, is_present, is_script_code (L612–L650)
`reference` splits `@id` into `id`. `resolve` builds the final key: for each attribute it takes the key's value, else the row's, else the defaults', else the built-in default (width 1.0, swipeable). Label, `opens` and action exist only on key tables. `is_present` is the IPA test described above. `is_script_code` checks the four-letter shape.

## undefined_key and undefined_screen (L652–L662)
Message constructors for the two reference errors, carrying the path and the missing name.
