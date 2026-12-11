# i18n/en/core.ftl

## Catalog (L1–L21)
The English source catalog in Project Fluent format, one line per message: the message ID, `=`, then the text. `{ $name }` marks where an argument goes. Its arguments are listed in `docs/code/core/src/message.rs.md`. The messages follow the order of the ID constants: shared file errors (`config-*`), layout errors and warnings (`layout-*`), and catalog loading errors (`i18n-*`). Translations live in `i18n/<locale>/core.ftl` with the same IDs; any ID they leave out falls back to this file. The core embeds this file at compile time. A test checks that it contains exactly the IDs the code declares.
