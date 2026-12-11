# Milestones (core only)

Every milestone ends with the story documentation in `docs/code/` for every file it added or changed (rules in `CLAUDE.md`, "Code documentation").

Status values: `todo`, `in progress`, `done`. Only the discussion session changes this file. One milestone per implementation session; a milestone is done when its commits are on `main` with CI green.

| # | Milestone | Spec sections to read | Tests (spec §13) | Status |
|---|---|---|---|---|
| 1 | Workspace, toolchain pin, cargo-deny, CI with failure summary, layout + settings parsing and validation | §1, §2, §3, §4, §11, §13 (tests 1–3) | 1–3 | todo |
| 2 | i18n catalog and message IDs | §1.9, §10, §13 (test 32) | 32 | todo |
| 3 | Text utilities and backspace modes (except `last_input`) | §6, §13 (tests 29, 31) | 29 (partly), 31 | todo |
| 4 | Engine: taps, screens, `state()`, `layout()`, repeat escalation | §5, §6.2, §7.1, §13 | 4–5, 30 | todo |
| 5 | Touch chakra incl. moved chakras; `last_input` | §5, §6.1, §7.2, §13 | 6–9, 29 (rest) | todo |
| 6 | Physical keyboard chakra, chords, timers | §5, §8, §13 | 10–16 | todo |
| 7 | Lexicon, v1 readers, compiled cache | §9.1, §11, §13 | 20–21 | todo |
| 8 | Suggestions (completions, suffixes, next word) | §9.2, §13 | 22–24 | todo |
| 9 | Learning store and encryption | §9.4, §11, §13 | 25–28 | todo |
| 10 | Swipe capture and decoding | §7.3, §9.3, §13 | 17–19 | todo |
| 11 | C ABI, header, panic safety | §12, §13 | 33 | todo |
| 12 | Fuzzing, determinism, benchmarks | §11, §13 | 34–35 | todo |

---

## Milestone 1: tasks

1. **Workspace** as in spec §2: root `Cargo.toml` workspace with `core/` (`swarachakra-core`) and `ffi/` (`swarachakra-ffi`, an empty stub for now). Edition 2021.
2. **`rust-toolchain.toml`** pinning a current stable Rust version.
3. **`deny.toml`** for `cargo-deny`: licence allowlist of GPLv3-compatible licences (spec §1.5) and the advisory check.
4. **GitHub Actions workflow** `.github/workflows/ci.yml`, triggered on every push:
   - steps: format check, clippy, build, tests, cargo-deny;
   - cache the Cargo registry and the target directory;
   - **failure summary:** when any step fails, a final step writes a trimmed summary of **at most 60 lines** containing the failed step's name, the first compiler errors in short form, and the names and messages of failed tests. It is written to the job summary (`$GITHUB_STEP_SUMMARY`) and uploaded as an artifact named `failure-summary`, so the implementation session can fetch it with `gh run download <run-id> -n failure-summary` (rules in `CLAUDE.md`), and the user can also copy it from the run's Summary page;
   - never prints full logs into the summary.
5. **Layout parsing and validation** (spec §3): TOML → typed model; every rule in §3.1; row-level attributes and precedence; `[ipa]` optional; validator rejections and warnings from §3.5. Errors and warnings are **message IDs with arguments** (the catalog itself comes in milestone 2; for now, define the IDs as constants).
6. **Settings parsing and validation** (spec §4), with the documented defaults and ranges.
7. **Size limits** from §11 for layout and settings files.
8. **Fixtures** in `layouts/`: `mr.toml`, `en.toml`, `ur.toml`, plus one failing fixture per rejection rule. Ring contents may be placeholders.
9. **Tests 1–3** from spec §13.

Out of scope for M1: engine, text handling, lexicon, i18n rendering, FFI functions.

Dependency candidates (all permissive): `serde`, `toml`, `thiserror`. Ask before adding anything else.
