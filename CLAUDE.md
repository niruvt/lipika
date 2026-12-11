# Working rules for AI sessions

Two kinds of sessions work on this repository:

- **Discussion session:** plans with the user. Edits only `README.md`, `CLAUDE.md` and `docs/`, only after the user approves, and commits directly to `main`.
- **Implementation session:** implements one milestone at a time and pushes directly to `main`. Never edits `README.md`, `CLAUDE.md` or `docs/`.

No branches, no pull requests. Before every push, run `git pull --rebase` so the two sessions never overwrite each other.

## Build policy (strict)

1. **Never compile, build, test, lint or run code locally.** No `cargo`, `rustup`, toolchain installs or crate downloads in the session workspace.
2. All builds and tests run on **GitHub Actions** on every push.
3. **Never wait for a CI run, and never poll or fetch CI status or logs.** After pushing, report and stop.
4. The user reports the result:
   - "proceed" means CI passed;
   - otherwise the user pastes the **trimmed failure summary** produced by the pipeline. Fix the problem from that summary only. Ask for more lines only if the summary is genuinely insufficient.

## Things the user adds, not Claude

Anything the user can add from the internet is left to the user: licence texts, standard templates, downloadable data files (dictionaries, Unicode data, fonts), third-party files. Do not write, fetch or reproduce these. Tell the user exactly what to add and where, then continue with the rest of the work.

## Starting an implementation session

1. `git pull` (or clone) and check out `main`.
2. Read `docs/milestones.md`. Work on the milestone the user names; if none is named, take the first one with status `todo`.
3. Read **only** the spec sections listed for that milestone in `docs/core-spec.md`. Do not read the whole spec.
4. Implement the milestone and its acceptance tests. Stay strictly within its scope.
5. Commit with a message starting `MN:` (for example `M1: workspace and layout parsing`), run `git pull --rebase`, and push to `main`.
6. Tell the user in a few lines what was done and anything left open, then stop.

## Scope and permission

- Do only the named milestone. Ask the user before anything beyond it: web searches, dependencies not named in the spec, spec changes, or extra tools.
- If the spec is unclear or seems wrong, stop and ask. Do not reinterpret it silently; spec changes happen in the discussion session.
- New dependencies must be GPLv3-compatible (spec §1).

## Token economy

- Read files narrowly: only the files and line ranges needed.
- Never print full logs or large files into the conversation.
- Keep replies short: what changed, the commit, open questions.

## Code rules (summary; the spec is authoritative)

- The core has no I/O, no threads, no clock, no global state, no `unsafe`.
- Every user-facing string is a translatable message ID (spec §10).
- Follow the latest Unicode standard by default (spec §1, §6).
