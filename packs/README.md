# Language packs

Every language, English included, is one folder here (spec §3.1g). CI builds each folder into a signed file `<id>.lipika` that the app installs on demand; the English pack is built into the app instead. `emoji/` holds the emoji list and the English emoji names.

## A pack folder

```
packs/marathi/
  pack.toml          id, name, version, licence, and one [[imported]] entry per imported file
  layout.toml        the layout (version = N on its first line)
  android.toml       where the Android keyboard puts each key (version = N)
  imported/          outside data, taken as it is or converted by a script
    mr-hunspell.dic.gz
    mr-hunspell.aff
    names-mr.tsv.gz
    ...
```

- **Hand-written files** sit at the top of the folder and carry the pack's version: TOML files a top-level `version = N`, other text files a first line `# version = N`. All must equal `pack.toml`'s `version`, and any change to the folder raises it in `pack.toml` and in every hand-written file. Their names use lowercase letters and hyphens only. Standard names such as `README.md` or `COPYING` are allowed, need no version and are not packed.
- **Imported files** sit under `imported/`, keep their names and carry no version. Each is listed in `pack.toml` with its licence (SPDX), its source (where it came from, with version or commit) and, if needed, notes. The licence must be compatible with GPL-3.0-or-later.
- **Emoji names** of the pack's language (`imported/names-<lang>.tsv.gz`, from CLDR, converted by `scripts/emoji-names.py`) are optional; the app uses them only while one of the pack's layouts is enabled.

## Checking and building

`scripts/pack-check.py packs` checks every folder against these rules and prints one line per problem; on a pull request, `--base <branch>` also requires a higher version for every changed pack. `scripts/pack-build.py` runs the checker first, then writes each pack's signed manifest (files, roles, SHA-256, licences) and zips it; `scripts/pack-sign.sh` signs. The workflow `.github/workflows/packs.yml` runs all of this on pull requests and on `main`, and checks the built packs with the core; until the packs move to their own repository (milestone S1) it signs with a throw-away key and publishes nothing.

## Data sources

Each pack's `pack.toml` lists the source and licence of every imported file. Main sources: <https://github.com/hermitdave/FrequencyWords>, <https://github.com/LibreOffice/dictionaries>, <https://github.com/shantanuo/marathi_spell_check>, <https://github.com/skk-dev/dict>, <https://github.com/phoepsilonix/mecab-naist-jdic>, <https://github.com/unicode-org/cldr>, <https://github.com/unicode-org/unicodetools>.

Not included, for want of a clearly compatible licence: LibreOffice's Marathi and Bengali Hunspell lists (they ship a GPL-2.0 text but state no "or later"), and Kannada, Odia and Punjabi dictionaries (no licence statement found). Malayalam and Bengali use frequency lists instead.
