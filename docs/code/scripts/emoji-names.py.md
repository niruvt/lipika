# scripts/emoji-names.py

Makes `names-<locale>.tsv` (gzip it into the language pack's `imported/`, R1; English stays in `packs/emoji/imported/`) from CLDR's emoji annotations (user-approved, M8c). Run by hand, e.g. `python3 -I scripts/emoji-names.py <cldr>/common mr packs/emoji/names-mr.tsv`, then gzip the result.

## read (L6–L17)
Reads one CLDR annotation file: an entry marked `tts` is the emoji's name, any other entry its `|`-separated keywords.

## main (L20–L28)
Reads the locale's annotations and the derived ones (skin-tone and other sequences), and writes one line per named emoji: the emoji, its name and its keywords, in a stable order.

## Entry point (L31–L32)
Passes the CLDR folder, the locale and the output path to `main`.
