# Chakra

A redesign of the Swarachakra keyboard: chakra (directional matra) typing and optional swipe typing for Indian and other scripts. A small portable Rust core holds all logic; thin native shells (libre Android and Linux first; proprietary platforms later and optional) connect it to each operating system.

Licence: GPL-3.0-or-later.

Inspired by Swarachakra, created by the Industrial Design Centre (IDC), IIT Bombay, and by the author's earlier rework of it. This project is written fresh; no code or data is copied from them.

Privacy: the keyboard never has network permission. Languages are added as pack files, which you download in your browser and open with the app.

## Contributing a language

Every language is one folder in `packs/`, in plain text you can edit:

1. Copy the folder of a similar language, e.g. `packs/marathi/` to `packs/<your-language>/` (lowercase, hyphens, no digits).
2. Edit `pack.toml`: `id` (same as the folder name), `name` in the language itself, `version = 1`.
3. Edit `layout.toml`: the keys, screens and arrays (see `docs/core-spec.md` §3). Put `version = 1` at its top.
4. Edit `android.toml`: where each key sits on the Android keyboard. Put `version = 1` at its top.
5. Put outside data (word lists, dictionaries, licence notices, CLDR emoji names) under `imported/`, and list each file in `pack.toml` with its licence and source. The licence must be compatible with GPL-3.0-or-later. Emoji names are optional.
6. Open a pull request. The checks tell you if something is missing: every hand-written file must carry the same version as `pack.toml`, and every change to a pack must raise that version.

Status: the core is being built. See `docs/milestones.md`.

## Documents

| File | Purpose |
|---|---|
| `CLAUDE.md` | Working rules for AI sessions (build policy, branches, token use). Humans should read it too. |
| `docs/core-spec.md` | The core specification. |
| `docs/milestones.md` | Milestones, their status, and the tasks for each. |
| `docs/decisions.md` | One line per settled design decision. |

## Build policy

Nothing is compiled, built or tested locally. All builds and tests run on GitHub Actions. On failure, the pipeline produces a short trimmed failure summary, and fixes are made from that summary only. Details in `CLAUDE.md`.
