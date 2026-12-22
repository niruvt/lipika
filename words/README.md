# Dictionaries

Word lists the layouts name in `word_sources`, gzip-compressed (the core unpacks them). They were fetched by Claude with the user's approval (exception to "Things the user adds", see `docs/decisions.md`), and chosen for GPLv3 compatibility.

| File | Layout | Format | Source | Licence |
|---|---|---|---|---|
| `en-freq.txt.gz` | latin | freq | FrequencyWords, `content/2018/en/en_50k.txt` (Hermit Dave, from OpenSubtitles) | CC BY-SA 4.0 (one-way compatible with GPLv3) |
| `bn-freq.txt.gz` | bangla | freq | FrequencyWords, `content/2018/bn/bn_50k.txt` | CC BY-SA 4.0 |
| `ml-freq.txt.gz` | malayalam | freq | FrequencyWords, `content/2018/ml/ml_50k.txt` | CC BY-SA 4.0 |
| `hi-hunspell.dic.gz` | hindi | hunspell | LibreOffice dictionaries, `hi_IN/hi_IN.dic` | GPL-2.0-or-later (`notices/hi_IN-*`) |
| `hi-hunspell.aff` | hindi | affix rules (`[inflection] affixes`) | LibreOffice dictionaries, `hi_IN/hi_IN.aff` (same package as the `.dic`) | GPL-2.0-or-later (`notices/hi_IN-*`) |
| `mr-hunspell.dic.gz` | marathi | hunspell | Shantanu Oak and Omkar Joshi, `shantanuo/marathi_spell_check`, `dicts/mr_IN.dic` (commit 743c56f, 2021-02-08) | GPL-3.0 as published in that repository (`notices/mr_IN-oak-README.txt`); the user is confirming distribution rights with the author |
| `mr-hunspell.aff` | marathi | affix rules (`[inflection] affixes`) | same repository, `dicts/mr_IN.aff` | same |
| `as-hunspell.dic.gz` | asomiya | hunspell | LibreOffice dictionaries, `as_IN/as_IN.dic` (Lachit) | GPL-3.0 (`notices/as_IN-README.txt`) |
| `gu-hunspell.dic.gz` | gujarati | hunspell | LibreOffice dictionaries, `gu_IN/gu_IN.dic` (Utkarsh) | GPL, no version named, so any version may be chosen (`notices/gu_IN-README.txt`) |
| `te-hunspell.dic.gz` | telugu | hunspell | LibreOffice dictionaries, `te_IN/te_IN.dic` | GPL-2.0-or-later (`notices/te_IN-README.txt`) |
| `ja-skk-jisyo-l.txt.gz` | japanese | conversion source, SKK format | `skk-dev/dict`, `SKK-JISYO.L`, converted by `scripts/skk-dict.py` | GPL-2.0-or-later (`notices/ja-skk-README.txt`) |

Sources: <https://github.com/hermitdave/FrequencyWords>, <https://github.com/LibreOffice/dictionaries>, <https://github.com/shantanuo/marathi_spell_check>, <https://github.com/skk-dev/dict>.

Not included, for want of a clearly compatible licence: LibreOffice's Marathi and Bengali Hunspell lists (they ship a GPL-2.0 text but state no "or later"), and Kannada, Odia and Punjabi (no licence statement found). Malayalam and Bengali use the frequency lists instead.
