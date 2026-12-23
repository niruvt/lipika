# scripts/pack-build.py

Builds the language packs (spec §3.1g, milestones P2 and R1) from the folders under `packs/`. It has three commands, run in this order, with signing in between (the `packs.yml` workflow runs `stage` and `zip`; `page` waits for publishing, milestone S1): `stage <packs> <staged>`, `zip <staged> <dist>`, `page <staged> <dist> <download-url>`.

## Imports and constants (L1–L13)
Python's own TOML reader, hashing, HTML escaping, JSON, zip support and a module loader. `LAYOUT_FORMAT` is the layout format the packs are written for (the core's `LAYOUT_FORMAT`). Zip entries get a fixed date so the same folder always gives the same file; compressed data (`.gz`) is stored as it is. `CHECKER` is `pack-check.py` next to this script.

## fail and checker (L16–L24)
`fail` stops with a message naming the pack and the problem. `checker` loads `pack-check.py` as a module (its name has a hyphen, so a plain import cannot), so the builder uses exactly the checker's rules and helpers.

## gather (L27–L34)
Collects the files that go into a pack, by the name they will have inside it: the hand-written files at the top of the folder (not `pack.toml` and not the standard names such as `README.md`), licensed under the pack's own `licence`, and every file listed under `[[imported]]`, taken from `imported/` with its own licence. The built pack has no folders, so imported files land beside the hand-written ones.

## roles_of (L37–L63)
Works out what each file of a pack is for. A hand-written TOML file with a `[layout]` table is a layout, and the files it names are words (`word_sources`), conversion tables (`conversion.sources`) or affix rules (`[inflection] affixes`); any other hand-written TOML file is shell placement data (`android.toml`). Unicode's emoji list (`emoji-test…`) and CLDR emoji names (`names-….tsv.gz`) are recognised by name. Everything else is a notice. A file a layout names but the folder lacks stops the build.

## quote (L66–L67)
Writes a TOML string; JSON's string syntax is valid TOML.

## stage (L70–L101)
First runs the checker on all packs and stops, listing every problem, if it found any, so a release with a version mismatch or an unlisted file never gets built. Then, for every pack folder, it reads `pack.toml`, copies the pack's files into a staging folder of the same name, and writes the manifest that ships in the pack: id (the folder name), name and version from the source manifest, format, and for each file its path, role, SHA-256 and licence.

## zip_all (L104–L116)
After signing, zips each staged pack into `<id>.lipika`: `pack.toml`, `pack.sig`, then the listed files. A pack without `pack.sig` stops the build.

## page and TEMPLATE (L119–L185)
Writes the pack page, `index.html`, and the same data as `packs.json` for the app (P3). Each pack is a table row with its native name, version, size, licences and a download link to the release. The page's small script reads an optional `?installed=marathi:3,hindi:2` query (the app can open the page with it) and marks each installed pack as installed or, if the page lists a higher version, as having an update.

## main (L188–L197)
Picks the command and checks its number of arguments.
