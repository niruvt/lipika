# Dictionaries

Word lists the layouts name in `word_sources`, gzip-compressed (the core unpacks them). They were fetched by Claude with the user's approval (exception to "Things the user adds", see `docs/decisions.md`), and chosen for GPLv3 compatibility.

| File | Layout | Format | Source | Licence |
|---|---|---|---|---|
| `en-freq.txt.gz` | latin | freq | FrequencyWords, `content/2018/en/en_50k.txt` (Hermit Dave, from OpenSubtitles) | CC BY-SA 4.0 (one-way compatible with GPLv3) |
| `bn-freq.txt.gz` | bangla | freq | FrequencyWords, `content/2018/bn/bn_50k.txt` | CC BY-SA 4.0 |
| `ml-freq.txt.gz` | malayalam | freq | FrequencyWords, `content/2018/ml/ml_50k.txt` | CC BY-SA 4.0 |
| `hi-hunspell.dic.gz` | devanagari | hunspell | LibreOffice dictionaries, `hi_IN/hi_IN.dic` | GPL-2.0-or-later (`notices/hi_IN-*`) |
| `as-hunspell.dic.gz` | asomiya | hunspell | LibreOffice dictionaries, `as_IN/as_IN.dic` (Lachit) | GPL-3.0 (`notices/as_IN-README.txt`) |
| `gu-hunspell.dic.gz` | gujarati | hunspell | LibreOffice dictionaries, `gu_IN/gu_IN.dic` (Utkarsh) | GPL, no version named, so any version may be chosen (`notices/gu_IN-README.txt`) |
| `te-hunspell.dic.gz` | telugu | hunspell | LibreOffice dictionaries, `te_IN/te_IN.dic` | GPL-2.0-or-later (`notices/te_IN-README.txt`) |

Sources: <https://github.com/hermitdave/FrequencyWords>, <https://github.com/LibreOffice/dictionaries>.

Not included, for want of a clearly compatible licence: Marathi and Bengali Hunspell lists (they ship a GPL-2.0 text but state no "or later"), and Kannada, Odia and Punjabi (no licence statement found). Malayalam and Bengali use the frequency lists instead.
