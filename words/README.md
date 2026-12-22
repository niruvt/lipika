# Dictionaries

The word list of the Latin layout, which the app carries itself (spec §3.1g), gzip-compressed (the core unpacks it). Every other layout's data lives in its pack folder under `packs/` (see `packs/README.md`). It was fetched by Claude with the user's approval (exception to "Things the user adds", see `docs/decisions.md`), and chosen for GPLv3 compatibility.

| File | Layout | Format | Source | Licence |
|---|---|---|---|---|
| `en-freq.txt.gz` | latin | freq | FrequencyWords, `content/2018/en/en_50k.txt` (Hermit Dave, from OpenSubtitles) | CC BY-SA 4.0 (one-way compatible with GPLv3) |

Source: <https://github.com/hermitdave/FrequencyWords>.
