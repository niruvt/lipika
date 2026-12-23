# Emoji data

Data for the emoji screen (spec §3.1f), gzip-compressed (the core unpacks it). Fetched by Claude with the user's approval (see `docs/decisions.md`).

| File | Source | Licence |
|---|---|---|
| `emoji-test.txt.gz` | Unicode 17.0 `emoji-test.txt` (unicode-org/unicodetools, `unicodetools/data/emoji/17.0/`) | Unicode License v3 (Unicode-3.0) |
| `names-<locale>.tsv.gz` | CLDR 49 `common/annotations/<locale>.xml` and `common/annotationsDerived/<locale>.xml`, converted by `scripts/emoji-names.py` | Unicode License v3 (Unicode-3.0) |

Locales: en, hi, mr, bn, as, gu, kn, ml, or, pa, te; ja and ko are in the japanese and korean packs (CLDR 49, fetched by Claude with the user's approval). Unicode's terms of use: <https://www.unicode.org/terms_of_use.html>.
