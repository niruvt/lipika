# core/src/config.rs

Helpers shared by the layout and settings readers. The core reads TOML into a generic tree of tables and values, then walks that tree by hand rather than letting a library map it straight onto Rust types. Walking it by hand gives full control over every error: each one becomes a message ID with exactly the right path and arguments. Errors are collected rather than stopping at the first, so the user sees every problem in a file at once.

## Imports (L1–L6)
`Table` and `Value` are the toml crate's tree types: a table maps names to values, and a value is a string, number, boolean, array, nested table or date. `UnicodeNormalization` adds the `.nfc()` method to text. The message ID constants and the `Message` type come from the message module.

## Diag (L8–L12) and impl Diag (L14–L22)
A collector with two lists, errors and warnings. Every reading function receives it and adds what it finds. In Rust, a function that should change something it is given takes it as `&mut`, a *mutable reference*: borrowed access that allows changes, without taking ownership.

## open (L24–L33)
The front door for both file kinds. It takes the raw bytes, the size limit and the supported format version. It returns either the parsed tree or a list of errors. That is Rust's `Result` type: a value that holds either `Ok(...)` or `Err(...)`, never both. A failure here (too large, not text, broken TOML, wrong version) means nothing else can be checked, so it returns at once with that single error.

## load (L35–L50)
Checks the size before looking at the content, so an oversized file costs nothing. It then requires UTF-8 text, drops a leading byte-order mark if an editor added one, and hands the text to the toml crate. If the TOML is broken, the crate's error becomes a `config-toml-syntax` message.

## line_column (L52–L60)
Parsers report an error position as a byte offset. People think in lines and columns, so this turns the offset into both. It counts the newlines before the offset to get the line, then counts the characters (not bytes, because Devanagari and Arabic letters take several bytes each) from the start of that line to get the column. The i18n module uses it for catalog syntax errors too.

## syntax_error (L62–L68)
Takes the toml crate's error position and turns it into a `config-toml-syntax` message with line and column.

## check_format_version (L70–L79)
`format_version` must exist and equal the supported number. A missing field and an unsupported value get different messages, and the second one reports the value that was found.

## check_fields (L81–L87)
Rejects unknown fields (spec §3.5). The caller passes the allowed names, sometimes as several lists combined (for example, the attributes every level shares plus the fields only a key table has). Any key outside those lists is reported with its full path. This also catches misspellings like `widht`, which would otherwise be silently ignored.

## join and index (L89–L99)
Build the dotted paths used in messages: `screen.main` plus `row` gives `screen.main.row`, and index 2 gives `screen.main.row[2]`.

## nfc (L101–L103)
Converts text to Unicode Normalization Form C, where a letter plus a combining mark that has a precomposed form becomes that single character. Every piece of layout text passes through here, so two layouts typing "the same" text really produce the same code points (spec §3.1).

## with_path, invalid_type, invalid_value, out_of_range (L105–L132)
Small constructors for the most common messages, so call sites stay short and every message of a kind has the same arguments.

## opt_str, opt_bool, opt_int, opt_num (L134–L173)
Each reads one optional field. A missing field gives "nothing": Rust's `Option` type, which is either `Some(value)` or `None`. The `?` after `t.get(key)` returns `None` early when the key is absent. A field with the wrong type records an error and also gives `None`, so callers simply fall back to defaults while the error makes the file fail anyway. `opt_num` accepts whole numbers too, because `width = 2` should mean 2.0.

## opt_table and opt_array (L175–L203)
The same pattern for nested tables and arrays. They hand back a reference into the tree instead of a copy. The `'a` in their signatures is a *lifetime*: it tells the compiler that the returned reference lives as long as the table it was taken from.

## opt_enum (L205–L218)
Reads a string and translates it into one of a fixed set of choices (an *enum*, a type whose value is exactly one of a named list). The translation function is passed in, so the same reader serves every enum. An unknown name becomes `config-invalid-value` with the offending text.

## require and require_enum (L220–L246)
Wrappers for fields that must be present. They report `config-missing-field` if the field is absent, and otherwise call the given reader. `require` accepts the reader as a parameter (`impl FnOnce`, meaning "any function with this shape"), so it works with every `opt_*` function.
