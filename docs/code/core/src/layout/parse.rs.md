# core/src/layout/parse.rs

Turns a layout file into a `Layout` and checks every rule of spec §3. Reading happens in stages: the header, `[groups]` and `[preview]`, `[defaults]`, ring templates, key tables, the screens, then cross-checks that need everything at once (do referenced templates and screens exist? is the IPA text producible?). All errors are collected along the way. Only a file with no errors at all becomes a layout.

## Imports and field lists (L1–L51)
`use super::*` brings in everything from the layout model (`super` is the parent module). NFC normalization and the backspace check come from the text module. The constants list which field names each kind of table may contain: the top level (now with `groups` and `preview`), `[layout]` (with `directions`, `start_angle` and `backspace`), a word source, the two attributes every level shares (`chakra`, `swipeable`), what a row (`keys`) and a key (`label`, `opens`, `action`, `mode`, `long_press`) may add, a long-press, a `generate` table, `[preview]`, `opens`, a ring, `[physical]` and a screen (`row` or `generate`). Anything else is an unknown field, which is how the removed visual fields `width` and `shade` are rejected.

## parse_layout (L53–L111)
The entry point. It opens the file (size, UTF-8, TOML, `format_version`) and creates a `Parser`, the working state. It checks the top-level field names and reads the header, whose slot count and start angle the rings inherit. Then it reads `[groups]` and `[preview]` (which uses groups), `[defaults]`, the ring templates, the key tables, the `screen` arrangement (required), the optional `swipe_screen` arrangement, `[physical]` and `[ipa]`. Keys are read before screens because rows refer to them. Then come the cross-checks: template references, screen references from `opens`, lock keys on their screens, and IPA coverage.

Then the backspace modes are decided from Unicode, per layout (spec §6.1). All text the layout can type is gathered and `conjuncts_cluster` asks whether Unicode's grapheme rules keep this script's conjuncts together. If they do, `grapheme` is offered and is the default; if not, `akshara` is the default and `grapheme` is missing. A layout that declares `backspace = "grapheme"` for such a script is rejected. If any error was recorded, the full list goes back. Otherwise the pieces are assembled into a `Layout`, with `ltr` as the direction when none was given and the first offered mode as the backspace default when the layout names none, and returned with the warnings.

## ChakraAttr, Attrs, KeyDef, LongPressDef, Others, Generate, Header, ScreenSet, Parser (L113–L197)
Working types that never leave this file. A chakra attribute is off (`chakra = false`), a template name, or an inline ring. `Attrs` holds the attributes one level set; each may be unset. `KeyDef` is a `[key.id]` table before it is placed in a row, including its own ring `mode` and its long-press. `LongPressDef` is the long-press as written; a `keys` page still holds its texts here. `Others` says what a generated screen does with keys outside its group, and `Generate` is a whole `generate` table with its group already worked out. `Header` gathers `[layout]`. `ScreenSet` is one arrangement plus the key IDs it uses. `Parser` holds the error and warning collector, the template references found so far, the layout's slot count and start angle, the parsed templates and the groups.

## header, directions, start_angle (L200–L254)
`[layout]` must exist. `id`, `name` and `script` are required non-empty text, and the script code must have the ISO 15924 shape, one capital and three small letters (`Deva`, `Arab`). `display_names` becomes a map of locale to name. `direction`, `swipe_allowed` and `backspace` (a backspace mode name) are optional. `directions` must lie in 2–12 and `start_angle` must be a finite number of degrees (default 0). The same two readers serve rings that override them. Each word source is read in turn and keeps its position in the error path.

## required_text, string_map, strings, word_source (L256–L305)
Small readers. `required_text` insists on a non-empty string and normalizes it to NFC. `string_map` reads a table whose values must all be strings (display names, the physical key map). `strings` reads an array of strings (IPA values, group members, `starts_after`, long-press keys). A word source must be a table with a non-empty `file` and `format` and a `role` of `words`, `suffixes` or `ngrams`.

## defaults and attrs (L307–L346)
`[defaults]` may hold only the shared attributes. `attrs` reads them at any level. A template name is remembered with its path so it can be checked once all templates are known. An inline ring table is allowed only on a key; elsewhere it is the wrong type. `chakra = true` is rejected, because only a name, a ring or `false` means something.

## groups and group_expr (L348–L395)
Each `[groups]` entry is a list of key texts, normalized to NFC. A group expression is read left to right: terms are separated by `+` and `-`, each term is `$name`, a `+` adds the group's members (once each) and a `-` removes them, so `"$consonants - $ra"` is every consonant but र. Every unknown name is reported with the expression's path and the name; an expression with an unknown name gives no result.

## preview (L397–L425)
The optional `[preview]` table (spec §3.1b) needs `starts_after`, a non-empty list of non-empty triggers (normalized to NFC), and `keys`, a group expression. A trigger equal to another, or ending with another, is rejected as redundant, naming both: with `्` and `र्`, every text ending in `र्` already ends in `्`, so the longer trigger could never matter. The author has to resolve it; the core never picks one silently. A valid table becomes the layout's `Preview`.

## chakras, ring, ring_entries (L427–L498)
Each `[chakra.<name>]` template and each inline ring go through `ring`. The ring may set its own `directions`, `start_angle` and `mode`; otherwise it inherits the layout's slot count and start angle, and the mode is `replace`. A ring that needs the layout's slot count when the layout gives none is reported as a missing `layout.directions`. The entries are normalized to NFC; empty entries are allowed. A ring whose length differs from its slot count is rejected with both numbers, and so is a ring whose every slot is empty. An entry of the wrong type is reported and kept as an empty placeholder, so the length check still counts every entry.

## physical_slots (L500–L543)
Decides which slot each of the eight physical directions selects. Explicit entries in the ring's `physical` table are used when valid; a slot outside the ring is rejected. Every other direction takes the nearest slot by angle, taking the ring's start angle into account. Direction *i* sits at *i*·45°, so its position in slots is (*i*·45° − start) × n / 360. Rounding that half up gives the nearest slot, and on an exact tie the clockwise one. A tie produces the `layout-direction-tie` warning naming the ring, the direction and the chosen slot. With the original 10-slot ring at −18°, north and south fall exactly between two slots, so such layouts warn unless their rings give a physical table.

## keys, key_def, long_press, opens (L545–L623)
Each `[key.<id>]` becomes a `KeyDef`: its attributes (where an inline ring is allowed), an NFC label, an optional `opens` (a target screen and a return mode, both required), an optional action, an optional ring mode and an optional long-press. The id `gap` is reserved for empty grid positions and rejected. A long-press table must hold exactly one field: `action` (any key action), `lock = true` (only on a key that opens a screen, since it locks that screen), or `keys`, a non-empty list of non-empty texts. These are stored by ID until rows refer to them.

## screen_set, generate and rows (L625–L760)
`screen_set` reads one arrangement (`screen` or `swipe_screen`); every arrangement must contain a screen called `main`, the starting screen. A screen holds either rows or a `generate` table, never both. Hand-written screens are read first. Generated screens are then built from their base, repeatedly, so a generated screen may use another generated one as its base; a base that never appears is reported as an undefined screen. Last, every used key with a `keys` long-press gets its one-key page, `long_press.<key id>`: one row of those texts, resolved like any other row.

`generate` reads the table: `base` and `keys` are required, at least one of `prefix` and `suffix` must be given, and `others` defaults to `keep`. In `rows`, a screen without rows is rejected as an empty screen; each row must be a table with `keys` and may set the shared attributes, and an empty `keys` list is an empty row.

## row and resolve (L762–L837)
Each row entry is a string. `"@gap"` becomes a gap: no text, no ring, never swipeable. `@id` (an `@` followed by at least one character) must name an existing `[key.id]`; the ID is recorded as used by this arrangement. A lone `@` is ordinary text. An empty string is rejected. Every key is resolved with key > row > defaults for its chakra and `swipeable`. A template name becomes a copy of the template, an inline ring is taken as is, and `false` means no ring. The key's own `mode`, if set, replaces the ring's. Label, `opens`, action and long-press exist only on key tables; a `keys` long-press is resolved to the name of its page.

## physical and ipa (L839–L878)
`[physical]` needs a `source` (`os` or `map`) and may have a `map` of key codes to text. Each IPA entry maps output text to one IPA string or a list of them. Empty strings and lists are rejected, and text and values are normalized to NFC.

## check_chakra_refs and check_opens (L880–L912)
Every template name recorded by `attrs` must exist; each unknown one is reported where it was written. A key's target screen must exist in every arrangement that uses the key, and a key used nowhere must still point to a screen of some arrangement.

## check_locks (L914–L935)
A `lock` long-press keeps its screen until the same key is pressed again, so that key must be on the screen it opens; otherwise the screen could never be left. For every arrangement that uses a lock key, the target screen is searched for the key, and if it is missing, the long-press is rejected, naming the screen. A missing target screen is already reported by `check_opens`.

## check_ipa (L937–L966)
Collects all text the layout can produce: every key's own text and the physical map values (the "bases"), and every ring entry of every key. An IPA entry is fine if it is one of these, or a base followed by a ring entry (such as consonant + vowel sign, "का"). Anything else produces `layout-ipa-absent-text`, only a warning (spec §3.4).

## gap_key, generated, is_plain, all_texts (L971–L1022)
`gap_key` builds a gap. `generated` copies the base screen and walks its keys in place: a key whose own text is in the group becomes prefix + text + suffix (for a key table, its label changes, so a key table keeps its attributes). Every other key is kept or, with `blank`, turned into a gap, but only if it is plain: `is_plain` says a key has no action and opens no screen, so backspace, space, enter and screen keys always stay. Positions, rings and modes stay as they were, so क्र sits exactly where क is, with the same ring (spec §3.1b). `all_texts` gathers every key text and ring entry of every screen, and the physical map values, for the backspace check.

## reference, is_present, is_script_code, message helpers (L1024–L1053)
`reference` splits `@id` into `id`. `is_present` is the IPA test described above. `is_script_code` checks the four-letter shape. The last two build the reference-error messages with the path and the missing name.
