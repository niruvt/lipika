# Chakra

A redesign of the Swarachakra keyboard: chakra (directional matra) typing and optional swipe typing for Indian and other scripts. A small portable Rust core holds all logic; thin native shells (libre Android and Linux first; proprietary platforms later and optional) connect it to each operating system.

Licence: GPL-3.0-or-later.

Inspired by Swarachakra, created by the Industrial Design Centre (IDC), IIT Bombay, and by the author's earlier rework of it. This project is written fresh; no code or data is copied from them.

Privacy: the keyboard never has network permission. Languages are added as pack files, which you download in your browser and open with the app.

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
