# packs/hindi/pack.toml

The source form of the हिंदी pack's manifest (spec §3.1g), read by `scripts/pack-check.py` and `scripts/pack-build.py`; the builder turns it into the signed `pack.toml` that ships inside the pack.

## Header (L1–L4)
The pack's id `hindi` (it must equal the folder name), its name as shown on the pack page and in the app, its `version` (every hand-written file of the folder carries the same number, and any change to the folder raises it), and the licence of the hand-written files, GPL-3.0-or-later.

## [[imported]] entries (L6–L29)
One entry per file under `imported/`, each with its licence (SPDX), where it came from and, where needed, a note on the licence: `hi-hunspell.aff`, `hi-hunspell.dic.gz`, `hi_IN-Copyright.txt`, `hi_IN-README.txt`, `names-hi.tsv.gz`. The checker refuses a file under `imported/` that is not listed here, and an entry whose file is missing.
