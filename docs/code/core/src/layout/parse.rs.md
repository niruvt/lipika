# core/src/layout/parse.rs

Turns a layout file into a `Layout` and checks every rule of spec §3. Reading happens in stages: the header, `[groups]` and `[preview]`, `[defaults]`, array templates, key tables, the screens, then cross-checks that need everything at once (do referenced templates and screens exist? is a lock key on its screen? is the IPA text producible?). All errors are collected along the way. Only a file with no errors at all becomes a layout.

## Imports and field lists (L1–L48)
`use super::*` brings in everything from the layout model (`super` is the parent module). NFC normalization and the backspace check come from the text module. The constants list which field names each kind of table may contain: the top level (with `array`, `groups` and `preview`), `[layout]`, a word source, the two attributes every level shares (`array`, `swipeable`), what a key adds (`label`, `opens`, `action`, `mode`, `long_press`), a long-press, a `generate` table (with `map` and `add`), `[preview]`, `opens`, an array, `[physical]`, and what a screen adds (`keys` or `generate`). Anything else is an unknown field: that is how the old names `ring`, `chakra`, `directions`, `start_angle` and `row`, and the visual fields `width` and `shade`, are rejected.

## parse_layout (L50–L104)
The entry point. It opens the file (size, UTF-8, TOML, `format_version`) and creates a `Parser`, the working state. It checks the top-level field names and reads the header, then `[groups]` and `[preview]` (which uses groups), `[defaults]`, the array templates, the key tables, the `screen` arrangement (required), the optional `swipe_screen` arrangement, `[physical]` and `[ipa]`. Keys are read before screens because screens refer to them. Then come the cross-checks: template references, screen references from `opens`, lock keys and IPA coverage.

Then the backspace modes are decided from Unicode, per layout (spec §6.1). All text the layout can type is gathered and `conjuncts_cluster` asks whether Unicode's grapheme rules keep this script's conjuncts together. If they do, `grapheme` is offered and is the default; if not, `akshara` is the default and `grapheme` is missing. A layout that declares `backspace = "grapheme"` for such a script is rejected. If any error was recorded, the full list goes back. Otherwise the pieces are assembled into a `Layout`, with `ltr` as the direction when none was given and the first offered mode as the backspace default when the layout names none, and returned with the warnings.

## ArrayAttr, Attrs, KeyDef, LongPressDef, Others, Generate, MapTarget, Header, ScreenSet, Parser (L106–L195)
Working types that never leave this file. An array attribute is off (`array = false`), a template name, or an inline array. `Attrs` holds the attributes one level set; each may be unset. `KeyDef` is a `[key.id]` table before it is placed on a screen, including its own array `mode` and its long-press. `LongPressDef` is the long-press as written; a `keys` page still holds its texts here. `Others` says what a generated screen does with keys it does not change (`keep` or `drop`), and `Generate` is a whole `generate` table with its group worked out, its map, the keys to add, and the screen-level attributes that apply to the changed keys. A `MapTarget` is new text or, written `"@id"`, a key table made from the base key. `Header` gathers `[layout]`. `ScreenSet` is one arrangement plus the key-table IDs it uses. `Parser` holds the error and warning collector, the template references found so far, the parsed templates and the groups.

## header (L198–L228)
`[layout]` must exist. `id`, `name` and `script` are required non-empty text, and the script code must have the ISO 15924 shape, one capital and three small letters (`Deva`, `Arab`). `display_names` becomes a map of locale to name. `direction`, `swipe_allowed` and `backspace` (a backspace mode name) are optional. Each word source is read in turn and keeps its position in the error path.

## required_text, string_map, strings, word_source (L230–L279)
Small readers. `required_text` insists on a non-empty string and normalizes it to NFC. `string_map` reads a table whose values must all be strings (display names, the physical key map). `strings` reads an array of strings (IPA values, group members, `starts_after`, long-press keys). A word source must be a table with a non-empty `file` and `format` and a `role` of `words`, `suffixes` or `ngrams`.

## defaults and attrs (L281–L326)
`[defaults]` may hold only the shared attributes. `attrs` reads them at any level. A template name is remembered with its path so it can be checked once all templates are known. An inline array, either a table or a plain list of elements (the shorthand for `{ elements = [ … ] }`), is allowed only on a key; elsewhere it is the wrong type. `array = true` is rejected, because only a name, an array or `false` means something.

## groups and group_expr (L328–L375)
Each `[groups]` entry is a list of key texts, normalized to NFC. A group expression is read left to right: terms are separated by `+` and `-`, each term is `$name`, a `+` adds the group's members (once each) and a `-` removes them, so `"$consonants - $ra"` is every consonant but र. Every unknown name is reported with the expression's path and the name; an expression with an unknown name gives no result.

## preview (L377–L405)
The optional `[preview]` table (spec §3.1b) needs `starts_after`, a non-empty list of non-empty triggers (normalized to NFC), and `keys`, a group expression. A trigger equal to another, or ending with another, is rejected as redundant, naming both. A valid table becomes the layout's `Preview`.

## arrays, array, elements (L407–L456)
Each `[array.<name>]` template and each inline array have `elements` (required) and an optional `mode` (default `replace`). The elements are normalized to NFC; empty ones are allowed. An array has 2 to 12 elements, its length being its count; any other length is rejected with the actual length and the limits, and so is an array whose every element is empty. An element of the wrong type is reported and kept as an empty placeholder, so the count still includes it.

## keys, key_def, long_press, opens (L458–L535)
Each `[key.<id>]` becomes a `KeyDef`: its attributes (where an inline array is allowed), an NFC label, an optional `opens`, an optional action, an optional array mode and an optional long-press. `opens` needs a target screen; its `return` is optional and means `after_one` when absent (spec §7.1). A long-press table must hold exactly one field: `action` (any key action), `lock = true` (only on a key that opens a screen), or `keys`, a non-empty list of non-empty texts. These are stored by ID until screens refer to them.

## screen_set (L537–L620)
Reads one arrangement (`screen` or `swipe_screen`); every arrangement must contain a screen called `main`, the starting screen. Each screen may set the shared attributes for its keys, and holds either `keys` or a `generate` table, never both. A written screen without keys is an empty screen. Written screens are read first. Generated screens are then built from their base, repeatedly, so a generated screen may use another generated one as its base; a base that never appears is reported as an undefined screen. Last, every used key with a `keys` long-press gets its one-key page, `long_press.<key id>`, made of those texts.

## generate and map (L622–L677)
`generate` reads the table: `base` is required; `keys` (a group expression), `prefix`, `suffix`, `map` and `add` are optional, but at least one of `prefix`, `suffix`, `map` and `add` must be given; `others` defaults to `keep`. `add` is a list written like a screen's `keys`. Each `map` entry names a base key by its text (or ID) and gives new text, or, written `"@id"`, a key table to make from it.

## screen (L679–L718)
Turns a `keys` list into a screen. `@id` must name an existing `[key.id]`; the key's ID is `id`, and the ID is recorded as used by this arrangement. Any other entry is a literal key whose text, normalized, is also its ID. A lone `@` is ordinary text and an empty entry is rejected. The list has no order that matters: a screen is a set of keys, so a second key with the same ID is rejected (spec §3.1).

## generated, push_unique and apply (L720–L812)
Builds a generated screen from its base, key by key. First, every `map` entry must name a key of the base screen. Then each base key is either changed or not. A key named in `map` takes the mapped text, or, for `"@id"`, the key table itself is resolved in its stead. A key whose own text is in the group becomes prefix + text + suffix (a key table keeps its attributes and changes its label). Every key of the generated screen has its own ID: a changed key takes its new text as ID (क्र), a mapped key table its own name. Each records its **source**, the ID of the base key it came from, also when it is copied unchanged; the shell draws it where its source is (spec §3.1b). IDs alone never decide placement. Changed keys keep the base key's array and mode, unless the screen sets attributes: `apply` lays those over the changed keys only (the chillu screen's `array = false`). Unchanged keys are kept, or with `drop` left out, unless they have an action or open a screen: those always stay. Last, the `add` entries become keys like a screen's own, with no source, so the shell's geometry file places them. `push_unique` refuses a second key with an ID already on the screen, an added one included.

## resolve (L814–L854)
Gives a key its final attributes (and no source) with key > screen > defaults for its array and `swipeable`. A template name becomes a copy of the template, an inline array is taken as is, and `false` means none. The key's own `mode`, if set, replaces the array's. Label, `opens`, action and long-press exist only on key tables; a `keys` long-press is resolved to the name of its page.

## physical and ipa (L856–L895)
`[physical]` needs a `source` (`os` or `map`) and may have a `map` of key codes to text. Each IPA entry maps output text to one IPA string or a list of them. Empty strings and lists are rejected, and text and values are normalized to NFC.

## check_array_refs and check_opens (L897–L929)
Every template name recorded by `attrs` must exist; each unknown one is reported where it was written. A key's target screen must exist in every arrangement that uses the key, and a key used nowhere must still point to a screen of some arrangement.

## check_locks (L931–L950)
A `lock` long-press keeps its screen until the same key is pressed again, so that key must be on the screen it opens; otherwise the screen could never be left. For every arrangement that uses a lock key, the target screen is searched for the key's ID, and if it is missing, the long-press is rejected, naming the screen. A missing target screen is already reported by `check_opens`.

## check_ipa (L952–L981)
Collects all text the layout can produce: every key's own text and the physical map values (the "bases"), and every array element of every key. An IPA entry is fine if it is one of these, or a base followed by an element (such as consonant + vowel sign, "का"). Anything else produces `layout-ipa-absent-text`, only a warning (spec §3.4).

## is_plain and all_texts (L984–L1004)
`is_plain` says a key has no action and opens no screen, so `drop` may leave it out. `all_texts` gathers every key text and array element of every screen, and the physical map values, for the backspace check.

## reference, is_present, is_script_code, message helpers (L1006–L1035)
`reference` splits `@id` into `id`. `is_present` is the IPA test described above. `is_script_code` checks the four-letter shape. The last two build the reference-error messages with the path and the missing name.
