# Language packs

Every language except Latin (English) ships as a **pack** (spec §3.1g): one folder here per pack, built by CI into a signed file `<id>.chakra` that the app installs on demand. The app itself carries only the Latin layout and its word list (`layouts/`, `words/`), the UI translations and the speech names.

## A pack folder

- the layout file `<id>.toml` and every file it names (word lists, Hunspell affix rules, conversion tables), with their licence notices;
- `version`: a whole number, raised by hand on **any** change to the folder (installed packs update only to a higher version);
- `licences.toml`: the SPDX licence expression of every file in the folder (the notices are third-party texts, so their licences are recorded here rather than parsed from them).

`emoji/` holds the emoji data instead (Unicode's emoji list and CLDR emoji names, see `emoji/README.md`).

## Building

`scripts/pack-build.py` writes each pack's `pack.toml` (files, roles, SHA-256, licences) and zips it; `scripts/pack-sign.sh` signs the manifests; the workflow `.github/workflows/packs.yml` does both on every change here, checks the packs with the core, and publishes them with the pack page. The signing key pair is made once with `scripts/pack-key.sh` (private key: repository secret `PACK_SIGNING_KEY`; public key: `keys/pack-public-key.hex`).

## Data sources

| File | Pack | Source | Licence |
|---|---|---|---|
| `bn-freq.txt.gz` | bangla | FrequencyWords, `content/2018/bn/bn_50k.txt` | CC BY-SA 4.0 |
| `ml-freq.txt.gz` | malayalam | FrequencyWords, `content/2018/ml/ml_50k.txt` | CC BY-SA 4.0 |
| `hi-hunspell.dic.gz`, `hi-hunspell.aff` | hindi | LibreOffice dictionaries, `hi_IN/hi_IN.dic` and `.aff` | GPL-2.0-or-later (`hi_IN-*`) |
| `mr-hunspell.dic.gz`, `mr-hunspell.aff` | marathi | Shantanu Oak and Omkar Joshi, `shantanuo/marathi_spell_check`, `dicts/mr_IN.dic` and `.aff` (commit 743c56f, 2021-02-08) | GPL-3.0 as published there (`mr_IN-oak-README.txt`); the user is confirming distribution rights with the author |
| `as-hunspell.dic.gz` | asomiya | LibreOffice dictionaries, `as_IN/as_IN.dic` (Lachit) | GPL-3.0 (`as_IN-README.txt`) |
| `gu-hunspell.dic.gz` | gujarati | LibreOffice dictionaries, `gu_IN/gu_IN.dic` (Utkarsh) | GPL, no version named, so any version may be chosen (`gu_IN-README.txt`) |
| `te-hunspell.dic.gz` | telugu | LibreOffice dictionaries, `te_IN/te_IN.dic` | GPL-2.0-or-later (`te_IN-README.txt`) |
| `ja-skk-jisyo-l.txt.gz` | japanese | `skk-dev/dict`, `SKK-JISYO.L`, converted by `scripts/skk-dict.py` | GPL-2.0-or-later (`ja-skk-README.txt`) |
| `ja-naist-words.txt.gz`, `ja-naist-matrix.txt.gz` | japanese | NAIST-jdic 0.6.3b for MeCab (Nara Institute of Science and Technology), mirror `phoepsilonix/mecab-naist-jdic`, converted by `scripts/naist-dict.py` | BSD-3-Clause (`ja-naist-COPYING.txt`, `ja-naist-README.txt`) |

Sources: <https://github.com/hermitdave/FrequencyWords>, <https://github.com/LibreOffice/dictionaries>, <https://github.com/shantanuo/marathi_spell_check>, <https://github.com/skk-dev/dict>, <https://github.com/phoepsilonix/mecab-naist-jdic>.

Not included, for want of a clearly compatible licence: LibreOffice's Marathi and Bengali Hunspell lists (they ship a GPL-2.0 text but state no "or later"), and Kannada, Odia and Punjabi (no licence statement found). Malayalam and Bengali use the frequency lists instead.
