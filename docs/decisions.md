# Settled decisions

One line each. The spec (`docs/core-spec.md`) has the details. New decisions are appended by the discussion session after user approval.

## Project
- Licence: GPL-3.0-or-later; all dependencies GPLv3-compatible.
- Free software first: libre Android (AOSP, GrapheneOS, LineageOS, Replicant) and Linux are the targets; proprietary platforms are optional and may never cost performance on free ones.
- Architecture: one portable Rust core + thin native shell per platform; C ABI boundary.
- The core is finished and tested before any shell is started.

## Workflow
- Both sessions push directly to `main` (no branches, no pull requests), pulling with rebase first; the discussion session edits only README, CLAUDE.md and docs/ after approval; the implementation session edits only code.
- No local compiling, building or testing; GitHub Actions only.
- No waiting for or polling CI; the user says "proceed" or "failed"; on failure the implementation session fetches only the trimmed failure summary itself (fallback: the user pastes it).
- No comment blocks in code; all code and configuration is explained in `docs/code/` as a story per block (one file per source file, sections by name and line range), written at the end of each milestone.
- Anything the user can add from the internet (licences, templates, data files) is added by the user, not by Claude.

## Core design
- No I/O, threads, clock or global state in the core; deterministic; never crashes the host.
- No visuals in the core; the shell owns geometry and reports it (`SetGeometry`).
- Latest Unicode standard and its defaults always; deviations only as user overrides (mechanism decided at UI stage); nothing legacy.
- Every user-facing string is translatable (Fluent catalogs); code stays English.
- Layout format: TOML; IPA optional per output text, never required.

## Input
- Swipe is a global switch per layout; chakra and swipe are mutually exclusive; layouts may define both arrangements.
- Swipe without a dictionary fails quietly with `Feedback(SwipeFailed)`; learning can fill the lexicon.
- Chakra centred on the touch-down point (revisit at UI stage); chakras that would leave the keyboard area move to the keyboard's optical centre.
- Direction is measured from the touch-down point; inside a moved chakra the segment under the finger wins, with hysteresis.
- Physical keyboard: ↑/← anticlockwise, ↓/→ clockwise, Ctrl+arrow cardinal, two arrows diagonal (chord window 50 ms), numpad 1–9 directions.
- Confirm with Numpad 5, Enter, Space or the next consonant; Space/Enter insert nothing; nothing selected → bare consonant; Esc → bare consonant.
- With a chakra open, Ctrl+arrow and Alt+arrow belong to the chakra.

## Text
- Backspace default: latest UAX #29 extended grapheme cluster (`grapheme`).
- Overrides: `code_point`, `word`, `akshara` (from Unicode data), `peel` (never default), `last_input` (falls back to the default mode).
- Repeat escalation to word deletion: global switch, off by default, works with any mode.

## Suggestions and learning
- Learning and suggestions are both opt-in and independent; auto-space is opt-in.
- Suggestions: completions, suffix attachments (inflections), next-word predictions after a space.
- Word sources in many formats with roles `words`, `suffixes`, `ngrams`.
- Learning store encrypted in the core; the key always comes from the shell.
- No IndoWordNet data bundled until its licence is checked.

## Open
- Long-press behaviour.
