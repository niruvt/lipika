# core/src/master.rs

The master file (spec §3.1c): the list of layout files the keyboard ships, in their default order. The engine is created from it plus the bytes of every layout it names; the core never opens files itself.

## Imports, FORMAT_VERSION, TOP_FIELDS (L1–L10)
The shared TOML helpers, the master file's size limit, and the message types. The master file has its own `format_version` (1) and may contain only `format_version` and `layouts`.

## Master (L12–L16)
The parsed master file: the layout file names, in order.

## parse_master (L18–L43)
Opens the file with the usual checks (size, UTF-8, TOML, version) and rejects unknown fields. `layouts` is required and must be a non-empty list; each entry must be a non-empty string, and a bad entry is reported with its index. Any error returns the whole list of errors; otherwise the file names come back with the (always empty) warnings. Whether the names are unique, and whether the right number of layouts was given, is checked by the engine, which also checks that the layout ids are unique.

The optional `emoji` switch (spec §3.1f) turns the emoji screen on or off for every layout; it defaults to on, and a user setting can override it.
