# Working rules for AI sessions

Two kinds of sessions work on this repository:

- **Discussion session:** plans with the user; mainly edits `README.md`, `CLAUDE.md` and `docs/`.
- **Implementation session:** implements one milestone at a time; owns all code and build files, including `Cargo.lock` (kept fresh by the lock-file workflow, see `docs/milestones.md`). Either session may mark a milestone `done` in `docs/milestones.md` as soon as it sees CI passed on the milestone's last commit that CI ran on (pushes that change only `docs/` or Markdown files skip CI) (`gh run list --branch main --limit 3 --json headSha,conclusion`), without waiting for the user; commit as `MN: done` and push.

**Both sessions may edit any file in the repository.** Anything beyond the current task (rules, spec, docs, other milestones) needs the user's approval first: ask, then act. Both commit directly to `main`.

No branches, no pull requests. Before every push, run `git pull --rebase` so the two sessions never overwrite each other.

**When the user says "pull":** pull, then read only the diff of what came in (`git diff <old-head>..HEAD`, or `git log -p <old-head>..HEAD` for several commits) and work out from it what is to be done. Do not re-read whole files; open a file only for the specific lines the diff refers to, if the diff alone is not enough.

## Lipika repositories (from S1 on)

- Read from the workshop `niruvt/lipika` (rules, spec, plans, decisions, story docs); write product code in `lipika-keyboard/lipika-core`, `lipika-android`, `lipika-packs`.
- The lipika repos are a publishing archive: product files only, no Claude files, no docs. Commits there are rare, one line plus the usual trailer, direct to `main`, unsigned. Test anything uncertain in the workshop first (staging, see S1); never use lipika to try things.
- Story docs for lipika files live in the workshop under `docs/code/<repo>/…`.

## Build policy (strict)

1. **Never compile, build, test or run code locally.** No builds, tests, `rustup`, toolchain installs or binaries run in the session workspace. **Two exceptions:**
   - **Formatting.** Before every commit, run `bash scripts/format.sh`; it formats all Rust files with the session's already installed rustfmt (no download, no build). The git hook in `.githooks/` refuses commits rustfmt would change.
   - **Clippy.** Before every push that changes Rust code, run `bash scripts/clippy.sh` and fix what it reports. It uses the session's already installed toolchain (which may be older than CI's pinned one, so CI stays authoritative) and may download crates from crates.io. It type-checks only; it never builds or runs tests.
2. All builds and tests run on **GitHub Actions** on every push.
3. **Never wait for a CI run, and never poll CI status.** After pushing, report and stop.
4. The user reports the result:
   - "proceed" means CI passed;
   - "failed" means: fetch the **trimmed failure summary** yourself, once, from the run's error annotation titled `failure-summary` (artifacts can't be downloaded from these sessions). Get the latest run id with `gh run list --branch main --limit 1 --json databaseId -q '.[0].databaseId'`, its job ids with `gh run view <run-id> --json jobs -q '.jobs[].databaseId'`, then read only that annotation with `gh api repos/niruvt/lipika/check-runs/<job-id>/annotations`. **Never fetch full logs.** If this fails or the annotation is missing, ask the user to paste the summary from the run's Summary page (Actions tab → the failed run).
   - Fix the problem from that summary only. Ask for more lines only if the summary is genuinely insufficient.

## Things the user adds, not Claude

Anything the user can add from the internet is left to the user: licence texts, standard templates, downloadable data files (dictionaries, Unicode data, fonts), third-party files. Do not write, fetch or reproduce these. Tell the user exactly what to add and where, then continue with the rest of the work.

## Starting an implementation session

1. `git pull` (or clone) and check out `main`. Run `git config core.hooksPath .githooks` once per clone.
2. Read `docs/milestones.md`. Work on the milestone the user names; if none is named, take the first one with status `todo`.
3. Read **only** the spec sections listed for that milestone in `docs/core-spec.md`. Do not read the whole spec.
4. Implement the milestone and its acceptance tests. Stay strictly within its scope.
5. At the end of the milestone, write or update the story documentation in `docs/code/` for every file added or changed (see "Code documentation").
6. Run `bash scripts/format.sh`, then commit with a message starting `MN:` (for example `M1: workspace and layout parsing`), run `git pull --rebase`, and push to `main`.
7. Tell the user in a few lines what was done and anything left open, then stop. **Never report device behaviour as working unless a test covers it:** CI cannot check touch, timing or UI on a phone, so list such tasks as "done, not verified on a device".

## Code documentation (strict)

**No comment blocks in code.** No `/* */` blocks, no multi-line `//` comments, no `///` or `//!` doc comments. Informative text goes into `docs/code/`, never into the code. A one- or two-word comment is tolerated but discouraged. Do not enable lints that require doc comments.

**All code is explained in `docs/code/`, as a story.** This applies to every file in the repository that is code or configuration (Rust, TOML, CI workflows, scripts), including tests and fixtures.
- One Markdown file per source file, mirroring its path: `core/src/layout/mod.rs` → `docs/code/core/src/layout/mod.rs.md`.
- One short section per block of code (a function, type, test or config section), headed by its **name** and line range, for example `## parse_layout (L40–L95)`. Names keep sections findable when line numbers shift.
- Each section tells what happens as the code unfolds from top to bottom, like a story: what comes in, what is decided and why, what goes out. It doesn't repeat the code or describe syntax mechanically. Aim for understanding, not one sentence per line.
- Written for a reader who does not know Rust: plain language; explain a Rust concept briefly the first time it matters.
- Economical: as long as understanding needs, no longer. A small file may need a single paragraph.
- Written once, at the end of each milestone, so it matches the final code. When a later milestone changes a file, only the affected sections are rewritten, and line ranges are updated.

## Scope and permission

- Do only the named milestone. Ask the user before anything beyond it: web searches, dependencies not named in the spec, spec changes, or extra tools.
- If the spec is unclear or seems wrong, stop and ask. Do not reinterpret it silently. With the user's approval, either session may change the spec; record the change in `docs/decisions.md`.
- New dependencies must be GPLv3-compatible (spec §1).

## Token economy

- Read files narrowly: only the files and line ranges needed.
- Never print full logs or large files into the conversation.
- Keep replies short: what changed, the commit, open questions.

## Language packs

- Every language lives in one folder `packs/<id>/` (spec §3.1g): hand-written files at the top, each carrying the pack's `version`; outside data under `imported/`, listed in `pack.toml` with licence and source. Any change to a pack raises its version in `pack.toml` **and** in every hand-written file of that pack.
- Hand-written file names: lowercase, hyphens, no underscores, spaces, capitals or digits.
- **When a language is added, add its emoji names too** (CLDR `annotations/<lang>.xml` and `annotationsDerived/<lang>.xml`, converted with `scripts/emoji-names.py` into `imported/names-<lang>.tsv.gz`). If CLDR has none for that language, leave it out; that is allowed.

## Code rules (summary; the spec is authoritative)

- The core has no I/O, no threads, no clock, no global state, no `unsafe`.
- Every user-facing string is a translatable message ID (spec §10).
- Follow the latest Unicode standard by default (spec §1, §6).
