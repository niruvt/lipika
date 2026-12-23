# core/src/message.rs

Everything a user can see must be translatable (spec §10). So the core never builds English sentences. It returns *messages*: a message ID plus named arguments, which the translation catalog (milestone 2) will later turn into text in the user's language.

## Message (L1–L5)
A message has an `id` and a list of `args`, each a name and a value as text. The ID is `&'static str`: a reference to text that is built into the program and lives as long as it runs. That fits, because every ID is a constant from the `ids` module below. The `#[derive(...)]` line asks the compiler to generate standard abilities automatically: printing for debugging, copying with `clone`, and comparing for equality.

## impl Message (L7–L26)
An `impl` block attaches functions (methods) to a type. `new` creates a message with no arguments. `arg` adds one argument and hands the message back, so calls can be chained: `Message::new(id).arg("path", p).arg("value", v)`. It accepts any value that can be turned into text (`impl ToString`), so numbers and strings both work. `get` looks up an argument by name, which tests use to check what a message says.

## Parsed (L28–L32)
The result of reading a file successfully: the model itself (`value`) plus any warnings. Warnings never stop a file from loading. `Parsed<T>` is *generic*: `T` stands for the model type, so the same wrapper serves layouts (`Parsed<Layout>`) and settings (`Parsed<Settings>`).

## ids (L34–L180)
All message IDs as constants, in six groups. Generic `config-*` IDs are shared by layout and settings files: file too large, not UTF-8, TOML syntax error, missing or unsupported `format_version`, unknown field, missing field, wrong type, invalid value, and number out of range. `layout-*` errors are the layout-specific rejections from spec §3.5: an undefined key, screen or array template, an array of the wrong length or whose every element is empty, a duplicate key ID on one screen, an empty screen, a `map` entry naming no base key, an unknown group name, a screen both written and generated, a generated screen without prefix, suffix or map, a `lock` long-press on a key that opens nothing or that is missing from its own screen, a redundant preview trigger, and a backspace mode the script cannot offer. The warnings are IPA for text the layout cannot produce and an exemplar character of a listed language that no key can type. `i18n-*` errors come from loading a translation catalog: an invalid locale tag or a catalog syntax error. `speech-source-syntax` reports a malformed line in a spoken-name source. `word-source-*` errors come from word sources: a line that does not fit its format, damaged gzip data, or a layout ID the engine does not know. `lexicon-cache-*` errors refuse a compiled lexicon that is damaged or has another format version. `layout-unknown-conversion-engine` rejects a layout naming an engine that is not built in; `conversion-*` errors come from loading a conversion table or adding one to a layout without an engine. `emoji-data-syntax` and `emoji-names-syntax` reject malformed emoji data; `user-data-invalid` and `user-data-decrypt` refuse a learning blob that is not one or cannot be decrypted. `ffi-*` errors come from the C interface: a null pointer, an invalid argument, a call on a handle without an engine, and an internal panic stopped at the boundary. `master-*` and the M5c `settings-*` IDs come from creating the engine: the master file names a different number of layouts than were given, a layout id is used twice, a settings entry names an unknown layout (a warning), no layout is enabled, or a setting asks for a backspace mode a layout cannot offer. `label-*` IDs are the default labels of action keys, for keys whose layout gives no `label`. I1 adds the inflection errors (a class declared twice; a class without exactly one of `endings` or `starts`) and the affix-file syntax error. A4b adds the label of the `layouts` action.

The module ends with `ALL`, the list of every ID. Tests use it to check that the English catalog has every ID and nothing else, and that the pseudo-locale renders them all. A test also reads this file's source and compares the declared constants with `ALL`, so an ID added without being listed fails CI. Each message carries the arguments in the table below; the catalog (milestone 2) will use their names as placeholders in the translated text.

| ID | Arguments |
|---|---|
| config-file-too-large | limit, size |
| config-not-utf8 | – |
| config-toml-syntax | line, column |
| config-format-version-missing | – |
| config-format-version-unsupported | version |
| config-unknown-field, config-missing-field | path |
| config-invalid-type | path, expected |
| config-invalid-value | path, value |
| config-out-of-range | path, value, min, max |
| layout-undefined-key | path, key |
| layout-undefined-screen | path, screen |
| layout-undefined-array | path, array |
| layout-array-length | path, actual, min, max |
| layout-duplicate-key, layout-map-unknown-key | path, key |
| layout-empty-screen, layout-array-all-empty | path |
| layout-screen-both, layout-generate-needs-change, layout-lock-without-opens | path |
| layout-undefined-group | path, group |
| layout-preview-redundant | path, trigger, other |
| layout-lock-not-on-screen | path, screen |
| layout-backspace-unavailable | path, mode |
| layout-ipa-absent-text (warning) | text |
| layout-coverage-missing (warning) | language, text |
| i18n-invalid-locale | locale |
| i18n-catalog-syntax | locale, line, column |
| speech-source-syntax | locale, line |
| word-source-syntax | format, line |
| word-source-gzip | — |
| word-source-unknown-layout | layout |
| lexicon-cache-invalid | — |
| lexicon-cache-version | version, supported |
| layout-unknown-conversion-engine | engine |
| conversion-source-syntax | line |
| conversion-not-declared | layout |
| emoji-data-syntax | line |
| emoji-names-syntax | locale, line |
| user-data-invalid | — |
| user-data-decrypt | — |
| ffi-null-argument | name |
| ffi-invalid-argument | name |
| ffi-no-engine | — |
| ffi-panic | function |
| master-duplicate-layout | id, file |
| pack-untrusted-key, pack-bad-signature | – |
| pack-file-missing, pack-file-extra, pack-hash-mismatch | path |
| pack-format-newer | format, supported |
| pack-placement-invalid | path |
| settings-unknown-layout (warning) | path, id |
| settings-no-layout-enabled | – |
| settings-backspace-unavailable | path, mode |
| label-backspace, label-enter, label-space, label-next-layout, label-previous-layout, label-next-input-method, label-hide | – |

A `path` is the dotted location in the TOML file, such as `screen.main.keys[3]`. `expected` is a type token: `string`, `boolean`, `integer`, `number`, `table`, `array`, `string-or-false`, `string-table-array-or-false` or `string-or-array`.

When the engine is created, every error and warning of a layout file also carries a `file` argument naming that file as the master file lists it.
