# scripts/pack-build.py

Builds the language packs (spec §3.1g, milestone P2) from the folders under `packs/`. It has three commands, run by the `packs.yml` workflow in this order, with signing in between: `stage <packs> <staged>`, `zip <staged> <dist>`, `page <staged> <dist> <download-url>`.

## Imports and constants (L1–L12)
Python's own TOML reader, hashing, HTML escaping, JSON and zip support. `LAYOUT_FORMAT` is the layout format the packs are written for (the core's `LAYOUT_FORMAT`). `KEPT_OUT` are the folder files that describe the pack but are not part of it. Zip entries get a fixed date so the same folder always gives the same file; compressed data (`.gz`) is stored as it is.

## fail (L15–L16)
Stops with a message naming the pack and the problem.

## roles_of (L19–L44)
Works out what each file of a pack is for. A TOML file with a `[layout]` table is a layout, and the files it names are words (`word_sources`), conversion tables (`conversion.sources`) or affix rules (`[inflection] affixes`). Unicode's emoji list (`emoji-test…`) and CLDR emoji names (`names-….tsv.gz`) are recognised by name. Everything else is a notice. A file a layout names but the folder lacks stops the build.

## pack_name and quote (L47–L55)
A pack is named after its layout's native name (मराठी); a pack without exactly one layout (the emoji pack) after its folder. `quote` writes a TOML string; JSON's string syntax is valid TOML.

## stage (L58–L91)
For every pack folder: reads `version` and `licences.toml`, copies the pack's files into a staging folder of the same name, and writes `pack.toml` there: id (the folder name), name, version, format, and for each file its path, role, SHA-256 and licence. A file without a licence entry, or a licence entry for a file that does not exist, stops the build, so no file ships with an unknown licence.

## zip_all (L94–L106)
After signing, zips each staged pack into `<id>.chakra`: `pack.toml`, `pack.sig`, then the listed files. A pack without `pack.sig` stops the build.

## page and TEMPLATE (L109–L175)
Writes the pack page, `index.html`, and the same data as `packs.json` for the app (P3). Each pack is a table row with its native name, version, size, licences and a download link to the release. The page's small script reads an optional `?installed=marathi:3,hindi:2` query (the app can open the page with it) and marks each installed pack as installed or, if the page lists a higher version, as having an update.

## main (L178–L187)
Picks the command and checks its number of arguments.
