# Milestones

**Order.** Milestones run in table order. Stage 1: the core the Android shell needs (through 7, then 11, the C ABI). Stage 2: the Android shell (A1). Stage 3: the remaining core features (8, 8b, 8c, 9, 10, then 12); each also adds its small Android part (suggestion bar, conversion candidates, emoji screen, user-data storage, swipe trail), which A1 leaves room for. Stage 4: desktop (6: physical keyboard and compose; Linux shell), then other platforms, each as its own milestone.

**Milestone 11 (moved before A1):** expose the complete §5 API and §12 ABI from the spec, including the parts whose features come later (suggestions, conversion, emoji, user data, swipe); until their milestone, they return empty results. The ABI's shape must not change when those features arrive.

Every milestone ends with the story documentation in `docs/code/` for every file it added or changed (rules in `CLAUDE.md`, "Code documentation").

Status values: `todo`, `in progress`, `done`. The implementation session marks its milestones `done`; other changes to this file need the user's approval (rules in `CLAUDE.md`). One milestone per implementation session; a milestone is done when its commits are on `main` with CI green.

| # | Milestone | Spec sections to read | Tests (spec §13) | Status |
|---|---|---|---|---|
| 1 | Workspace, toolchain pin, cargo-deny, CI with failure summary, layout + settings parsing and validation | §1, §2, §3, §4, §11, §13 (tests 1–3) | 1–3 | done |
| 2 | i18n catalog and message IDs | §1.9, §10, §13 (test 32) | 32 | done |
| 3 | Text utilities and backspace modes (except `last_input`) | §6, §13 (tests 29, 31) | 29 (partly), 31 | done |
| 4 | Engine: taps, screens, `state()`, `layout()`, repeat escalation | §5, §6.2, §7.1, §13 | 4–5, 30 | done |
| 5 | Touch chakra incl. moved chakras; `last_input` | §5, §6.1, §7.2, §13 | 6–9, 29 (rest) | done |
| 5b | Flexible rings: 2–12 slots, start angle, empty slots, append/replace, inline rings; visual fields removed | §3.1, §3.1a, §3.2, §3.5, §5.3, §7.2, §13 (tests 6, 36–42) | 36–42 (incl. 37a) | done |
| 5c | Groups, generated screens, preview, long-press, master file and layout order, per-script backspace availability | §3.1b, §3.1c, §3.5, §4, §5.3, §5.4, §6.1, §13 (tests 43–49) | 43–49 | done |
| 5d | First real layouts: 9 Indic scripts + Latin, designed fresh from the old Swarachakra; gap report | §3 (all), §6.1, this file | all layouts parse and validate | done |
| 5e | Unicode-driven layout features: case transform, coverage check, combining-mark flags, spoken names, Hangul via NFC | §3.1d, §13 (tests 50, 52–54, 57) | 50, 52–54, 57 | done |
| 7 | Lexicon, v1 readers, compiled cache; word segmentation for scripts without spaces | §6, §9.1, §11, §13 | 20–21, 55 | done |
| 11 | C ABI, header, panic safety | §12, §13 | 33 | done |
| A1 | **Android shell** emulating `niruvt/swarachakra` with our spec (see "Milestone A1") | "Milestone A1" below, §5, §12 | runs on a device | done |
| 8 | Suggestions (completions, suffixes, next word) | §9.2, §13 | 22–24 | done |
| 8b | Conversion interface and built-in `table` engine | §3.1e, §13 (test 58) | 58 | done |
| 8c | Emoji screen with categories, variants, recents, search | §3.1f, §13 (test 59) | 59 | done |
| 9 | Learning store and encryption | §9.4, §11, §13 | 25–28 | done |
| 10 | Swipe capture and decoding | §7.3, §9.3, §13 | 17–19 | done |
| 12 | Fuzzing, determinism, benchmarks | §11, §13 | 34–35 | done |
| A2 | **Android shell corrections** after testing on a device (see "Milestone A2") | "Milestone A2" below | user's checklist | done |
| A3 | Comparison report: Swarachakra vs Chakra Android (see "Milestone A3") | "Milestone A3" below | report written | done |
| A4 | Android bottom row and space bar (see "Milestone A4") | "Milestone A4" below | user's checklist | done |
| I1 | Inflection: stems and ending classes; provisional space (see "Milestone I1") | §9.1a, §9.2, tests 23, 71–74 | tests pass | done |
| A4b | Space long-press really opens the layout list (see "Milestone A4b") | "Milestone A4b" below | test 47; on device | done |
| L1 | Korean and Japanese prototype layouts; core gaps they need (see "Milestone L1") | "Milestone L1" below | tests 67–70, layouts validate | done |
| A5 | Android: keyboard opens at once (see "Milestone A5") | "Milestone A5" below; §3.1, §5 (`layout_info()`, engine hand-over), §3.1f data line; tests 75–76 | tests pass; on device | done |
| A6 | Android: emoji tray, layout short name, icons, centred layout menu, layout arrows, smaller suggestions (see "Milestone A6") | "Milestone A6" below; §3.1 (`short_name`), §3.1f, §3.1b key actions; test 48 | tests 48, 75, 77; on device | done |
| P1 | Language packs: core (see "Milestone P1") | §3.1c, §3.1g, §5; tests 78–79 | tests pass | done |
| P2 | Language packs: repository and CI (see "Milestone P2") | "Milestone P2" below, §3.1g | packs and page built by CI | done |
| P3 | Language packs: Android (see "Milestone P3") | "Milestone P3" below, §3.1g | on device | done |
| J1 | Whole-sentence Japanese conversion (see "Milestone J1") | "Milestone J1" below, §3.1 conversion | 80 | done |
| R1 | Rename the app to lipika; pack sources: one transparent folder per language, one version, checks that fail the release (see "Milestone R1") | "Milestone R1" below; §3.1, §3.1g | packs workflow passes; a mismatched version fails it | todo |
| S1 | Publish lipika 0.1.0 to the organisation (see "Milestone S1") | "Milestone S1" below | staged CI green in the workshop; one commit and tag `v0.1.0` per repo | todo |
| A7 | Android corrections: Hindi row, emoji tray, English symbols (see "Milestone A7") | "Milestone A7" below; §3.1f, §3.1g; tests 80–81 | tests pass; on device | todo |
| 6 | Physical keyboard chakra, chords, timers; compose sequences | §5, §8, §13 | 10–16, 60 | todo (desktop stage) |

---

## Milestone 2: tasks

1. **Housekeeping from M1** (do these first, in the same push):
   - Pin the toolchain to Rust **1.100.1** in `rust-toolchain.toml`.
   - Set the CI workflow's permissions back to **read-only** (`contents: read`); remove the step that commits `Cargo.lock`.
   - **Failure summary as an annotation:** when a step fails, besides the job summary and the `failure-summary` artifact, CI also emits the same trimmed summary (≤ 60 lines) as **one error annotation** titled `failure-summary`, so it can be read through GitHub's API (rules in `CLAUDE.md`). Needs no write permission.
2. **i18n** (spec §10): Fluent catalog `i18n/en/core.ftl` holding every message ID defined so far (including M1's validation IDs); `load_translations`, `message(id, args)`, fallback along `ui_locales` to English.
3. **Test 32** from spec §13.

Dependency candidates: `fluent-bundle` (and what it needs). Ask before adding anything else.

## Milestone 3: note

Besides its own tasks, replace the `unicode-normalization` crate with ICU4X `icu_normalizer` (spec §6), so all Unicode behaviour comes from ICU4X.

**Housekeeping, first push of M3: `Cargo.lock` refresh workflow.** Add a separate workflow `.github/workflows/lockfile.yml`, triggered on pushes to `main` that change any `Cargo.toml`, and manually (`workflow_dispatch`). It runs `cargo generate-lockfile` (dependency resolution only) and, if `Cargo.lock` changed, commits and pushes only that file. It is the only workflow with `contents: write`; the main CI stays read-only. This also refreshes the currently stale lock file (`fluent-bundle`, `unic-langid`).

## Milestone 5c: follow-up (same push as the Clippy fix)

- Drop the `preserve_order` feature of `toml` (and with it `indexmap`). Replace named `[mode.*]` tables with a single `[preview]` table per layout; reject redundant triggers (equal to, or the ending of, another) (spec §3.1b, §3.5, §5.3).
- `others = "blank"` keeps keys with an `action` or `opens`.
- Validator: a `lock` key must appear on the screen it opens.
- Update tests 45–47.

## Milestone 5d: follow-up (key IDs, no positions)

Spec §3.1, §3.1b, §3.5, §5.1, §7.1, tests 1, 42, 43, 45.

1. **Parser:** a screen is `keys = [ … ]` (unordered) instead of `[[screen.x.row]]`; remove rows, row-level attributes (screen-level attributes replace them) and `"@gap"`. Key IDs: literal text, or the `[key.id]` name; reject duplicate IDs on one screen. `SetGeometry` keys are by ID.
2. **Generated screens:** add `map` (base key text → new text; mapped keys keep their base ID, array and mode; an entry naming no base key is rejected); `others = "keep" | "drop"` replaces `blank` (function keys always kept).
3. **`opens`** without `return` means `after_one`.
4. **Layouts:** convert every layout in `layouts/` and every fixture; drop all `@gap`s and row order (placement goes to the shell's geometry file later; the hive grid is reproduced there, see "Later: shell stage").
5. **Malayalam:**
   - Remove the `short_vowels`, `short_signs` and old `chillu` array keys.
   - New key `[key."എ"]`: label/text `എ`, 12-element array (mode `replace`); with the shell's `start_angle = 15`, vowels sit on the right half (elements 0–5) and their signs mirrored on the left half (element 11 − i): `array = ["എ","ഒ","ഋ","ൠ","ഌ","ൡ","ൣ","ൢ","ൄ","ൃ","ൊ","െ"]`.
   - New key `[key."ചില്ല്"]`: label `ർ`, `opens = { screen = "ചില്ല്" }`.
   - `[screen."ചില്ല്"]`: `generate = { base = "main", map = { "ക" = "ൿ", "ണ" = "ൺ", "ന" = "ൻ", "ര" = "ർ", "ല" = "ൽ", "ള" = "ൾ", "മ" = "ൔ", "യ" = "ൕ", "ഴ" = "ൖ" }, others = "drop" }`; chillu keys have no array (`array = false`).
5a. **Arrays** (spec §3.1a, §3.5, §5.1, §5.3, §7.2, §8, tests 36–42): rename rings to arrays (`[array.name]`, `elements`, key attribute `array` = template | inline table | plain list | `false`); remove `directions`, `start_angle` and the ring-level `physical` from layouts; array length is the count (2–12). Add events `SetWheel` (start_angle default and per-key overrides, compass table) and `PickElement`. In the Malayalam എ key, drop `start_angle = 15` (it goes to the shell's geometry file in A1; note it in `docs/gaps.md` as a shell-stage item).
6. **Native names:** in every layout, rename script-specific key IDs and screen names to the layout's language (`नुक्ता`, `ऱ्य`, `ചില്ല്`, …); keep `main` and the shared action keys neutral (spec §3.1).
7. Update tests 1, 42, 43, 45 and the code docs.

## Milestone 5d: follow-up 3 (missing characters)

1. **Coverage check:** accept an exemplar that a sequence of key and element outputs can type (e.g. Malayalam അം = അ + ം; Punjabi ਖ਼ = ਖ + ਼), so these stop warning.
2. **Devanagari:** the ॅ key gets a 10-element array with only ऍ at element 6 (the direction of ए on अ); all other elements empty.
3. **Bangla:** ৗ at element 7 of the ৃ key's array. **Bangla and Asomiya:** ৎ as a main-screen key.
4. **Odia** (needs an Odia speaker's review; record in `docs/gaps.md`): ୟ as a main-screen key; ଵ through the nukta screen, `map` ୱ → ଵ.
5. **Punjabi** (needs a Punjabi speaker's review; record in `docs/gaps.md`): ੴ at element 1 of the । array; ੳ, ੲ, ੍ਹ at elements 3, 4, 5 of the ੍ key's array.
6. **Kannada and Telugu, no duplicates:** independent vowels only on the എ-style vowel key (ಎ/ఎ array: ಋ ೠ ಌ ೡ / ఋ ౠ ఌ ౡ, as now); vowel signs only on the signs key. The ೆ/ె array becomes `ೆ ೊ ೃ ೄ ೢ ೣ ೕ ೖ ಼ ಽ` / `ె ొ ృ ౄ ౢ ౣ ౕ ౖ ఁ ఽ`. Remove the ೃ/ృ key (everything on it now lives elsewhere).
7. Close the matching entries in `docs/decisions.md` "Open" (ৎ, ୟ, ੍ਹ) and `docs/gaps.md`. प्र and પ્ર are **not** added (the old grid never showed them; the trakar screen types them).

## Milestone 5d: follow-up 2

0. **IDs never place keys** (spec §3.1, §3.1b, §5.4, test 45): generated keys get their own ID and record their **source** base key (from `map`, the group, or the copied key); `layout()` reports it. Rename `stop`, `comma`, `dquote` back to literal `.`, `,`, `"` on every screen.

1. **`add` on generated screens** (spec §3.1b, §3.5, test 45): keys the base screen lacks. Use it for the bare nukta on every nukta screen that had one in the old project (Devanagari, Gujarati, Bangla, Asomiya), instead of borrowing another key's place.
2. **Native names:** the user confirmed Devanagari, Asomiya, Bangla, Gujarati and Malayalam. Rename Odia, Kannada, Telugu and Punjabi key IDs and screen names back to English (spec §3.1). Update the table in `docs/gaps.md`.
3. **`docs/gaps.md`:** item 1 (`drop` removes more than the old pages) is closed by the user: vowels and punctuation on the old nukta page were a bug; ours is intended. Item 2 (bare nukta) is solved by `add`.

## Milestone 5d: tasks

Goal: the first real layouts, written **fresh in our model**, using the old project only as inspiration. Nothing is copied or converted mechanically.

1. **Learn the old project** (`niruvt/swarachakra`, read access): its `README.md` first, then only what is needed, narrowly (grep the `*Language.java` key tables, one `hex_port_phone_main_default_themea_1.xml`, the exception handler's rafar/trakar/eyelash-ra/nukta pages, halant mode). Do not read whole large files.
2. **Design each layout** as a TOML file in `layouts/`, with the master file `layouts/keyboards.toml`: Devanagari first, then Asomiya, Odia, Kannada, Telugu, Gujarati, Punjabi (Gurmukhi), Bangla, Malayalam, and Latin. Use our features where they fit: groups, generated screens (trakar, rafar, eyelash-ra, nukta), the `[preview]` table (halant), inline rings, `append`/`replace`, `lock` on shift and nukta, the symbols screen.
3. ~~Keep the grid identical~~: superseded; positions are no longer in layouts (see the follow-up above). The hive grid is reproduced in the shell's geometry file.
4. Move test fixtures to `core/tests/fixtures/` if needed, so `layouts/` holds only real layouts.
5. **Gap report**: whenever our model cannot express something the old project does, or expresses it awkwardly, **do not work around it**. Record it in `docs/gaps.md` (what, where in the old code, why it matters) and tell the user. Linguistic doubts (e.g. repha forms in non-Devanagari scripts) also go there.
6. Tests: every layout and the master file parse and validate without errors; a smoke test per script (a consonant + matra, the vowel key, one generated screen).
6a. Every script that has its own digits gets them as keys (as in the old project's symbols page); scripts without native digits need nothing.
7. Latin swipe dictionaries and the Latin variants list are data the user adds; leave clear placeholders and say exactly what to add.



1. **Groups** with `+`/`-` expressions, **generated screens** (spec §3.1b).
2. **Preview** (§3.1b) with prefix growth and ending rules; report in `state()` (§5.3).
3. **Long-press** (§3.1b): `action`, `lock`, `keys`; `long_press_ms` setting; never while a chakra is open. Uses the existing timer mechanism.
4. **Master file and layout order** (§3.1c, §4): `Engine::new(master, layouts, settings)`; `layout_order`, `enabled`; `next_layout` cycles; `state()` reports the active layout. Adapt existing tests and fixtures (add a master fixture).
5. **Per-script backspace availability** (§6.1): derive from Unicode data whether `grapheme` is available; default `akshara` otherwise; reject settings asking for an unavailable mode; `backspace_modes(layout_id)`. Add a Kannada fixture.
6. Tests 43–49; update the Marathi fixture: consonant group, trakar and rafar as generated screens, the halant `[preview]`, nukta and shift with `lock`.

## Milestone 5b: tasks

1. **Rings** (spec §3.1a): layout-level `directions` (2–12) and `start_angle` (degrees, default 0), which rings inherit unless they override either; slots always spread evenly; empty entries `""` allowed (reject a ring with every slot empty); `mode = "replace" | "append"` on templates and keys, key wins, default `replace`; `chakra` may be an inline ring table on a key.
2. **Selection** (spec §7.2): equal slices centred on each slot's angle; release on an empty slot commits nothing; output by mode.
3. **State** (spec §5.3): report the open chakra's slots as angle ranges with their text, with consecutive empty slots merged into one range.
4. **Remove visual fields**: `width` and `shade` are no longer layout fields (they become unknown fields); remove the row-width warning. Update all fixtures and the Marathi fixture to the §3.2 example (no vowel row; अ with an inline whole-vowel ring; nukta, trakar and rafar screens; 10-slot matra template in `append` mode). Ring contents may stay placeholders until the original files are in `reference/`.
5. Update existing tests that depended on the old 8-slot ring or on `width`; add tests 36–42.

## Milestone 5e: tasks

1. Case transform for generated screens; use it for the Latin shift screen from 5d.
2. Script check and optional `languages` coverage check (CLDR exemplar characters) as validator warnings; add `languages` to the real layouts from 5d.
3. Combining-mark flags in `layout()` and `state()`.
4. Hangul composition test via NFC (no new code expected).
4a. Spoken names: the output itself by default; `[speech.<locale>]` overrides; CLDR annotations and Unicode names only for outputs a voice cannot pronounce.
5. Check that every ICU4X data set used is under Unicode-3.0 and allowed by `deny.toml`.
6. Tests 50–54, 57. CLDR annotation data is added by the user; if missing, tests use small fixtures.

## Milestone 7: note

Also: word boundaries via the ICU4X word segmenter for Thai, Lao, Khmer and Burmese (LSTM or dictionary data) in `word` backspace, lexicon tokenizing and learning; test 55. Keep the Chinese/Japanese dictionary disabled until its third-party licences (notably IPADIC) are confirmed GPLv3-compatible.

## Later: shell stage (not core)

Visual configuration lives in the shells' own TOML files, designed when the shells are built: key widths and sizes, shades and colours, hive or rectangle style, wheel angles (`start_angle`, per-key overrides, compass ties; sent with `SetWheel`), how empty elements and merged blanks are drawn, chakra radius.

**Shell-stage items from Unicode:** right-to-left layouts follow the Unicode Bidirectional Algorithm, and bracket labels are mirrored using Unicode `Bidi_Mirrored` data (via ICU4X or the MIT/Apache `unicode-bidi` crate); labels flagged as combining marks are drawn on ◌.

## Milestone A1: Android shell (after milestone 11)

Goal: a working Android keyboard that reproduces the `niruvt/swarachakra` keyboard using our spec, layouts and features. Starts with the learning task below; details are planned with the user before it begins. Leave room in the UI for the later features (suggestion bar, emoji screen, swipe trail) and handle every action of §5.2, even those the core does not emit yet.

## Milestone A2: Android shell corrections (after milestone 12)

The user tested the A1 app on a device. Reference for "as in Swarachakra": the user's earlier app `niruvt/swarachakra` (study it first; match its look and behaviour exactly). **Recreate, never copy:** write everything fresh from what you learn (sizes, colours, behaviour); no code or resource files are copied, so the README's promise stays true.

1. **Key label sizes:** labels are far too big. Use Swarachakra's sizes on every layout and screen (e.g. its keyboard views' `keyTextSize` / `labelTextSize` and the hive layouts' equivalents).
2. **Material 3 design:** match Swarachakra's Material 3 look for keys, keyboard and settings screens.
3. **Themes:** theme support exactly as in Swarachakra (its theme settings screen, colour themes and how they apply to keys and the chakra).
4. **Layout order:** a settings screen to reorder the enabled layouts by dragging, as Swarachakra's script-order screen does; it writes `layout_order` (spec §4).
5. **Space bar:** long-press opens the system list of all installed keyboards (input-method picker), as in Swarachakra.
6. **Dictionaries:** suggestions come only from learned words; the dictionaries in `words/` are not reaching the app. Bundle them into the APK, pass them as the layouts' `word_sources`, and check that suggestions come from them (with the suggestions setting on).
7. **Chakra placement:** every chakra is currently moved to the centre. Only chakras that would extend beyond the keyboard may move (spec §7.2); find why all of them move (likely the radius or `keyboard_rect` sent in `SetGeometry`).
8. **Chakra size:** too big. Use Swarachakra's outer radius (a fraction of the smaller screen dimension, `SwaraChakra.setMetrics`) and its inner/text proportions.
9. **Moved chakra under the finger** (core, spec §7.2 rule 2, test 8): implement the movement gate, so nothing is selected until the finger has moved beyond the dead zone from its touch-down point. In the shell, add Swarachakra's short delay before the chakra is shown (`DELAY_BEFORE_SHOW`, 70 ms) as a setting with that default, so quick taps don't flash a chakra.
10. **Backspace with selected text** (core and shell; spec §5.1 `Context.has_selection`, §5.2 `DeleteSelection`, §6, test 61): backspace deletes the selection. The shell reports whether text is selected in every `Context` and performs `DeleteSelection`. This changes the ABI (one field, one action); update the header and the Android bridge.
11. **No `auto_space`** (core and shell; spec §4, §7.3, §5.1, test 19): remove the setting and the Android switch; a picked suggestion or decoded swipe word is always followed by a space.
12. **Choice on backspace** (core and shell; spec §4 `backspace_quick_ms`, §5.1 `Dismiss`, §5.3 kind `DeleteChoice`, §6.3, tests 62–66): implement the rules of §6.3 in the core. Android shows a `DeleteChoice` list as its own screen with the options, a backspace key and a keep key (`Dismiss`); add the `backspace_quick_ms` setting to the settings screen. Generic vocabulary only; nothing Android-specific in the core.
13. Update the code docs and `docs/gaps.md`.

## Milestone A3: Swarachakra comparison (after A2)

A written report, `docs/comparison.md`, comparing `niruvt/swarachakra` with the Chakra Android app, feature by feature: typing (chakra, screens, preview, backspace), layouts and scripts, suggestions and dictionaries, swipe, learning and privacy, themes and settings, accessibility, size and speed. For each: where Chakra is better, where it is not yet there, and what would close the gap. No code changes; the gaps become proposals for the user.

## Milestone A4: Android bottom row and space bar

Found on the device after A2 (recreate Swarachakra's behaviour, never copy).

1. **No globe key; long-press on space opens a popup** (A2 task 5 was not met: it switches directly). The popup lists the enabled layouts in their order (tap one to switch) and, last, "Other keyboards…", which opens the system's input-method picker. Android's own navigation-bar switcher handles keyboard apps. The freed key becomes the emoji key and the space bar widens accordingly (geometry). Remove `globe` from the Android key set; layouts keep working without it.
2. **Icon colours:** the emoji and globe icons use other colours than the letters. All key icons use the letters' colour of the current theme, as in Swarachakra.
3. **Bottom-row spacing:** the gaps between the globe, space and enter keys differ. Use one common gap for every key of the bottom row (and the same gap as between other keys).
4. **System navigation bar:** the enter key overlaps the keyboard-switch button Android draws in its navigation bar. Respect the window insets so no key sits under system buttons, on gesture and three-button navigation.
5. Update the code docs.

## Milestone I1: inflection (after A4)

1. Implement §9.1a: `[inflection]` with Hunspell `.aff` rules and hand-written classes (`strip`, `add`, `condition`, `endings` / `starts`, `attached`); class names from Hunspell flags, SKK okurigana letters and a third `freq` column. Recognition, inflected completions, learning by stem, conversion split (stem + ending).
2. Replace suffix attachments by endings of the word's classes (§9.2); the provisional space (§9.2).
3. Hindi: use `words/` Hindi Hunspell rules if its `.aff` is present (the user adds it if missing). Marathi: a small hand-written class set for common noun endings (ला, ने, चा/ची/चे, त, तून, वर, साठी, ची …) with their oblique stem changes; record it in `docs/gaps.md` for review by the user.
4. Tests 23, 71–74; code docs.

## Milestone A4b: space long-press (before L1)

**Why A2 and A4 did not work:** two long-press timers race. Every layout gives the space key `long_press = { action = "next_input_method" }`, so the core fires after `long_press_ms` (400 ms) and the shell's `ChakraIme` answers `NextInputMethod` with `switchToNextInputMethod`, a direct switch. The shell's own timer in `KeyboardView.watchSpace` (`ViewConfiguration.getLongPressTimeout()`, also about 400 ms) opens the menu at the same moment or later, so the switch wins.

1. **One owner: the core.** In every layout, the space key becomes `long_press = { action = "layouts" }`; the core emits `ShowLayouts` (spec §3.1b, §5.2, test 47).
2. **Shell:** delete the shell's own space timer (`spaceLongPress`, `watchSpace`'s long-press part); on `ShowLayouts`, show the layout menu (enabled layouts, then "Other keyboards…" → system picker). `NextInputMethod` keeps its direct switch (physical keyboards).
3. Test 47 in the core; in the report, say plainly that the menu was **not checked on a device**.

## Milestone L1: Korean and Japanese prototypes (after A4b)

Purpose: test how far the spec carries new scripts. Report anything that still does not fit in `docs/gaps.md`.

1. **Core** (spec §3.1b, §5.1 `SetWheel.share_empty`, §6 composing with the text before the cursor, §7.2 shared empty slices, tests 67–70): `map` may name function keys by ID; `elements = true`; `compose = true`; generated screens based on generated screens; shared empty slices; composing with the text before the cursor.
2. **Japanese** (`layouts/japanese.toml`, semantic, nothing placed for its own sake):
   - **Main (hiragana):** あ か さ た な は ま や ら わ, each a 5-element `replace` array of its row in vowel order a i u e o (か: か き く け こ). や: `[や, "", ゆ, 𛀁, よ]` (𛀁 U+1B001 archaic ye; no standard hiragana yi), with `share_empty` in the shell. わ: `[わ, ゐ, 𛄟, ゑ, を]` (𛄟 U+1B11F archaic wu). ん is its own key (not part of the わ row). っ and ー are direct keys (frequent). 、 。 「 」 on a punctuation key.
   - **拗音 key** (label 拗音) → screen of き し ち に ひ み り, each with `[ゃ, "", ゅ, "", ょ]` in `append` mode, `share_empty`. On a 濁点 or 半濁点 screen the 拗音 key opens the matching 拗音+濁点 / 拗音+半濁点 screen (ぎゃ, じゃ, ぢゃ, びゃ / ぴゃ), generated from the 拗音 screen.
   - **濁点 / 半濁点 keys** → generated screens with `suffix` U+3099 / U+309A, `elements = true, compose = true`: only valid letters remain (が … ぼ, ゔ; ぱ … ぽ). In both, `return = "after_one"`.
   - **小 key** (small kana) → generated screen mapping to small forms with `elements = true`: ぁぃぅぇぉ, ゕ (on か) and ゖ (on け), っ, ゃ ゅ ょ, ゎ, and the small archaic ゐ ゑ を (U+1B150–U+1B152). For loanword sounds (ファ, ティ, ウィ) typed as letter + small vowel.
   - **Katakana:** a かな/カナ key toggles to katakana screens generated by `map` (hiragana → katakana, `elements = true`), with the katakana-only letters: ヤ row `[ヤ, 𛄠, ユ, 𛄡, ヨ]` (archaic yi, ye U+1B120, U+1B121; no empty element), ワ row `[ワ, ヰ, 𛄢, ヱ, ヲ]`, ヴ and ヷ ヸ ヹ ヺ through 濁点, small ヵ ヶ ヮ and small archaic (U+1B164–U+1B167). Screen keys on katakana screens open the katakana variants (`map` to `@…`).
   - **Marks key** (iteration marks): ゝ ゞ ヽ ヾ 々 〻 〆.
   - **合略 key** (ligatures that Unicode encodes): ゟ (yori, U+309F), ヿ (koto, U+30FF), 〼 (masu, U+303C), 𪜈 (tomo, U+2A708), 𬼀 (shite, U+2CF00), 𬼂 / 𬻿 (nari, U+2CF02 / U+2CEFF). Kashiko, sama and mairasesōrō are **not encoded** in Unicode (they are written with hentaigana or kanji sequences); hiragana koto and katakana yori are only proposals. Leave them out and note them in `docs/gaps.md`.
   - **Kanji conversion:** `conversion = "table"`; source SKK-JISYO.L (GPL-2.0-or-later, `skk-dev/dict`), fetched with the user's approval (exception to "Things the user adds", like `words/`), converted by a script to `reading<TAB>candidate<TAB>frequency` (candidate order turned into a descending frequency). Entries with okurigana use I1's classes: one `starts` class per okurigana letter (e.g. `r` = ら り る れ ろ っ), declared in the layout. Keep the licence notice in `words/notices/`.
3. **Korean** (`layouts/korean.toml`): main screen of the 14 initial consonants (conjoining jamo U+1100…, labels in compatibility jamo ㄱ ㄴ …), each with a 10-element `append` array of the basic vowels ㅏ ㅑ ㅓ ㅕ ㅗ ㅛ ㅜ ㅠ ㅡ ㅣ (conjoining forms), so ㄱ + ㅏ commits 가. A **complex-vowel screen** (same consonants, screen-level `array` with ㅐ ㅒ ㅔ ㅖ ㅘ ㅙ ㅚ ㅝ ㅞ ㅟ ㅢ, 11 elements). A **tense screen** (`map` ᄀ→ᄁ, ᄃ→ᄄ, ᄇ→ᄈ, ᄉ→ᄊ, ᄌ→ᄍ, arrays kept). A **받침 (finals) screen** (`map` to final jamo U+11A8…, `array` with cluster finals on the keys they start with, e.g. ᆨ: ᆩ ᆪ; ᆯ: ᆰ ᆱ ᆲ ᆳ ᆴ ᆵ ᆶ), relying on composing with the text before the cursor (가 + ᆨ → 각). **Open:** what a tap on a bare initial consonant types (nothing, the compatibility jamo ㄱ as in ㅋㅋ, or something else); the user decides after trying it. Use compatibility jamo for now and record it.
4. Tests for both layouts (validation, a few typed words: 가, 각, 꽃; きゃ, ぎゃ, ぱ, ヴァ, ゟ), code docs, and the report in `docs/gaps.md`.

## Milestone A5: keyboard opens at once (after L1)

**Why it is slow:** `ChakraIme.onCreate` does everything on the main thread before the first draw: it parses all bundled layouts twice (`Prefs.layouts` for headers, then `Engine.create`), loads the dictionaries of every layout, even disabled ones (about 4.5 MB compressed), decompresses the whole emoji list and names, reads conversion tables and decrypts learning data. The compiled-lexicon cache is keyed by the app's update time and the settings version, so every installed CI build and every settings change rebuilds all dictionaries. The published APK is a debug build.

1. **Show first, load after.** At start the core is created with the enabled layouts only, and the keyboard is drawn at once. Dictionaries, conversion tables and learning data are loaded into a second engine on a background thread, which then replaces the first on the main thread (spec §5: engine hand-over); events typed meanwhile go to the first engine, and the context is sent again after the swap. Suggestions may appear a moment later.
2. **Only enabled layouts** and their data are loaded; changing the enabled set rebuilds as now.
3. **One lexicon cache per dictionary file,** keyed by a hash of that file's bytes (and the core's lexicon format version), not by app update time or settings version. A settings change or an app update reuses the caches.
4. **Emoji data on demand:** passed in only when the emoji screen first opens (or emoji suggestions are first needed), on the background thread (spec §3.1f, test 76).
5. **Read each layout once:** the keyboard reads the master file and the enabled layouts once; headers come from `layout_info()` (test 75). The settings screen may still parse all layouts, as it does not run when the keyboard opens.
6. **Release build:** the Android workflow builds a release APK (not debuggable, R8 shrinking on), signed with the committed `debug.keystore` so it still installs over the current app.
7. Report time-to-first-draw as **not checked on a device**.

## Milestone A6: emoji tray, layout short name, icons, layout menu, layout arrows (after A5)

1. **Smaller emojis, WhatsApp-style tray.** Now 8 columns with the glyph at 60 % of the cell (about 31 dp on a 412 dp-wide phone). Target: cell width about 44 dp, so about 9 columns on a phone, glyph about 28 dp; rows as tall as they are wide. (Only Gboard's count could be confirmed: it moved from 9 to 8 columns in late 2025. WhatsApp, Telegram and Signal sizes were not found; tune by eye against them on the device.) Category tabs stay at the top as small icons; the grid scrolls vertically.
2. **The way back sits where the way in was.** The tray gets a bottom bar, one row high, which costs one row of emojis. The key back to text sits in exactly the rectangle of the layout's emoji key; backspace sits in the backspace key's rectangle if that key is in the bottom row, otherwise at the bar's right end; search goes into this bar too. The top `ABC` tab is removed.
3. **Its label is the layout's `short_name`** (spec §3.1, test 75): हि, म, മ, and so on, so each layout shows its own sign. Default: the first akshara of the native name; the Latin layout sets `short_name = "En"` (other Latin-script languages added later get `De`, `Fr`, `Es`, …).
4. **Emoji and enter icons** about 20–25 % larger and bolder than now (the other action icons keep their size).
5. **The layout menu** (space long-press, A4b) opens centred on the keyboard's optical centre (horizontally centred, a little above the vertical middle), not at the top of the keyboard. Emoji skin-tone variants still open just above the pressed emoji.
6. **Layout arrows beside space.** Every layout's main screen gets two small keys, `previous_layout` (◂) left of space and `next_layout` (▸) right of it (spec §3.1b actions, tests 48, 77); the shell's geometry places them and narrows space accordingly. With only one layout enabled the core hides them from `state()`, and space takes their room back.
7. **Smaller suggestions.** The suggestion strip (also used for conversion candidates, emoji search results and the choice on backspace) now scales with the screen: strip 5 % of the screen height, text 45 % of the strip (about 20 sp on a phone), 40 % of the strip as padding on each side, and no cell narrower than a sixth of the width, so only 3–4 suggestions fit. Instead, use fixed sizes: text about 16 sp (Indic scripts may need about 17 sp so matras stay legible; tune by eye), strip about 40 dp high, about 10 dp padding on each side, minimum cell an eighth of the width. About 5–7 suggestions then fit.
8. Report all of it as **not checked on a device**.

## Milestone P1: language packs, core (after A6)

1. Master file: `layouts` becomes the default order only; the engine takes every installed layout's bytes (§3.1c).
2. `check_pack` (§3.1g): `pack.toml` parsing, Ed25519 signature check, SHA-256 per file, exact file set, `format` against `LAYOUT_FORMAT`, layout validation; one error per kind. Dependencies `ed25519-dalek` and `sha2` (both BSD-3-Clause or MIT/Apache-2.0, GPL-compatible; add to `deny.toml` if needed).
3. FFI: `check_pack` through the C interface (files passed as a list of path/bytes pairs; result as JSON like `layout()`).
4. Tests 78–79, with a test key pair generated inside the test (no key in the repository).

## Milestone P2: language packs, repository and CI (after P1)

1. **One folder per pack:** `packs/<id>/` holds the layout, its word sources, affix and conversion files, and their notices (moved from `layouts/`, `words/`, `words/notices/`); `packs/emoji/` holds the emoji data. The Latin `En` layout and its word list stay in the app (`layouts/`, `words/`). Tests and the Android asset copy follow the new paths.
2. **Pack builder:** a script writes `pack.toml` (file list, roles, SHA-256, licences taken from the notices) and zips `<id>.chakra`; `version` comes from `packs/<id>/version` (raised by hand on any change).
3. **CI workflow `packs.yml`:** on changes under `packs/`, builds every pack, signs each `pack.toml` with the key in the secret `PACK_SIGNING_KEY`, uploads the packs to a release `packs` with the MIME type `application/vnd.chakra.pack`, and publishes the pack page.
4. **Pack page:** a static HTML page listing each pack's native name, version, size and licences, with a download link. It reads an optional `?installed=marathi:3,hindi:2` query and marks packs with newer versions as updates.
5. **Things the user adds:** the signing key pair (the private key as the repository secret `PACK_SIGNING_KEY`, the public key committed for the app; a script `scripts/pack-key.sh` explains how to make them), and the choice of the public repository that hosts the release and page (open).

## Milestone P3: language packs, Android (after P2)

1. **No network permission, ever:** the manifest has no `INTERNET` permission. Downloads happen only in the browser.
2. **Add a layout:** Settings opens the pack page in the browser, with `?installed=…` for the installed packs.
3. **Install:** an activity handles `ACTION_VIEW` for `application/vnd.chakra.pack` (and `.chakra` files), so "Open" in the browser's download notification leads straight to "Install Marathi (2.1 MB)?". It unzips in memory, calls `check_pack` with the built-in public key, and only then stores the pack under the app's own storage (`files/packs/<id>/`). A newer version replaces the older one.
4. **Fallback:** Settings has "Install from file", opening the system file picker in Downloads with only `.chakra` files shown.
5. **Cleanup:** after installing, offer to delete the downloaded file (Android's own confirmation dialog).
6. **Use:** the keyboard reads layouts and data from the app (Latin) and from installed packs (A5's loading and caches unchanged otherwise); Settings lists installed packs with version, size and a remove button; removing an enabled layout disables it first.
7. **First run:** with only `En` installed, Settings offers "Add your language".
8. Report all of it as **not checked on a device**.

## Milestone R1: pack sources, versions and checks (after J1; immediate priority)

Goal: anyone can read, change or add a language by editing plain files in one folder, and a pull request shows at once whether it is acceptable (spec §3.1g "Pack sources").

1. **Renaming the app at all the levels, removing the reference to chakra from everywhere and using the new name: lipika.**
   - **The name is written `lipika`, always lowercase,** wherever people see it (launcher label, Android's keyboard list, settings title, pack page and release titles, every UI translation) and in identifiers alike. Never `Lipika`, never लिपिका.
   - Repository files: `README.md`, `CLAUDE.md`, `docs/` (all of it, including `docs/code/`), scripts, workflows, comments and messages.
   - Rust: crates `swarachakra-core`, `swarachakra-ffi` → `lipika-core`, `lipika-ffi`; library and header names; the C prefix `sc_` → `lp_`.
   - Android: application id `io.github.niruvt.chakra` → `io.github.niruvt.lipika` (a new app id: it installs beside the old app instead of updating it, so settings and learning data start fresh; say so in the report), Kotlin package, class names (`ChakraIme` → `LipikaIme`, …), the native bridge library, app and keyboard names in every UI string and translation.
   - Packs: file extension `.chakra` → `.lipika`, MIME type `application/vnd.lipika.pack`, pack page title, release title.
   - Pack page address: `https://lipika-keyboard.github.io/lipika-packs/`.
   - **"Chakra" stays as the name of the typing method** (the directional matra wheel: spec terms, `[chakra]` settings, layout keys, UI text about the wheel). Only the app and project name changes.
   - Keep the credit to Swarachakra in the README ("Inspired by Swarachakra…"), which names the original project, not this app.
   - The workshop repository is `niruvt/lipika` (renamed from `niruvt/chakra` by the user); update every reference to the old name.
2. **One folder per pack, every language the same way**, English included (`packs/english/`, still built into the app rather than downloaded) and the emoji pack:
   ```
   packs/marathi/
     pack.toml          id, name, version, licence, [[imported]] list
     layout.toml        the layout (version = N at the top)
     android.toml       Android placement of this layout's keys (version = N)
     imported/          verbatim or converted outside data, listed in pack.toml
       mr-hunspell.dic.gz
       mr-hunspell.aff
       names-mr.tsv.gz
       ...
   ```
   - Move each layout `packs/<id>/<id>.toml` → `layout.toml` (and `layouts/latin.toml`, `words/en-freq.txt.gz` → `packs/english/`).
   - **Latin becomes English:** layout `id = "english"`, `name = "English"` (`short_name = "En"` stays), and every name, string and doc that says Latin for this layout says English. The script stays `Latn`. Existing users' settings (`enabled`, `layout_order`) and learning data keyed by `latin` are moved to `english` once, silently.
   - Move each layout's `[placement.<id>]` (and its `[wheel.<id>]`, if any) out of `android/app/src/main/assets/shell/hive.toml` into `packs/<id>/android.toml`; `hive.toml` keeps only what all layouts share (chakra, sizes, grids). Placements are hand-edited from now on; `scripts/android-hive.py` no longer writes them.
   - Move dictionaries, emoji names and notices into `imported/`; replace `version` and `licences.toml` with `pack.toml` (with each imported file's source, taken from `packs/README.md`'s table and the notices).
   - Emoji names move into their language packs (`imported/names-<lang>.tsv.gz`); `packs/emoji/` keeps the emoji list and English names.
   - Rename hand-written files to the naming rule; imported files keep their names.
3. **Checker `scripts/pack-check.py`** (spec §3.1g), run by the builder and on its own:
   - `pack.toml` present, `id` equals the folder name;
   - every top-level file carries `version = N` (or `# version = N`) equal to `pack.toml`'s; a mismatch names the file and both versions;
   - every file under `imported/` is listed with licence and source, and every listed file exists;
   - hand-written names follow the naming rule;
   - on a pull request: if anything in a pack changed, its version must be higher than on `main`.
   Each failure prints one clear line per problem.
4. **Builder:** `scripts/pack-build.py` runs the checker first and stops on any failure, so a release with a version mismatch fails.
5. **Pull requests:** the packs workflow also runs on `pull_request` (check and core validation only, with a throw-away key; no signing, release or page), so a contributor's PR shows pass or fail. The CI and Android workflows also run on `pull_request`.
6. **Shell:** Android reads its placements from each pack's `android.toml` (bundled English and installed packs alike) and loads a pack's emoji names only while one of its layouts is enabled; a pack without names is silently fine.
7. Update tests, the Android asset copy, `packs/README.md` (structure, the data-source table) and `docs/code/` for moved files; bump every pack's version once (the format changed).
8. Report the Android parts as **not checked on a device**.

## Milestone S1: publish lipika 0.1.0 (after R1)

The user is renaming the GitHub organisation `lipika-keyboard`. Use its new name for every repository path, the pack page address (`https://<organisation>.github.io/lipika-packs/`) and the dispatch targets; ask the user for it if it is not yet recorded here.


`lipika-keyboard/lipika-core`, `lipika-android`, `lipika-packs` are a publishing archive, not a workspace: product files only (code, tests, fixtures, build and CI files, pack data, `COPYING` copied from the workshop). No `CLAUDE.md`, `docs/`, README, story docs or Claude tooling. Code stays comment-less.

1. **Stage in the workshop first.** Build each repo's exact tree under `publish/<repo>/` in `niruvt/lipika`, with staging workflows (`stage-*.yml`, `workflow_dispatch` and on changes under `publish/`) that run each tree's CI. Fix everything here until green.
2. **lipika-core:** Cargo workspace (`core`, `ffi`), toolchain pin, `deny.toml`, CI. Release workflow on tag `v*`: GitHub release, then a `repository_dispatch` (`core-release`, with the tag) to `lipika-android` and `lipika-packs`, using the secret `CORE_DISPATCH_TOKEN` (present in all three repos).
3. **lipika-android:** the app. The core version it builds is pinned in one file (`core-version`, `0.1.0`); CI checks out `lipika-core` at that tag. On `core-release`: build and test against the new tag only, no commit. Release workflow on tag `v*`: release APK signed with the secrets `ANDROID_KEYSTORE`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`. Pack page address `https://lipika-keyboard.github.io/lipika-packs/`. Pack public key (Ed25519, given by the user): `6c4b2513e96fa9cb1e40a4d0529f3a14830ecf41bbccaf7152cd6ad4032fb42c`, in both `lipika-android` and `lipika-packs` (`keys/pack-public-key.hex`).
4. **lipika-packs:** pack folders, checker, builder, signer, public key, the packs workflow (PR checks; on `main`: build, sign with `PACK_SIGNING_KEY`, release, Pages). It validates with `lipika-core` at its pinned tag; on `core-release` it re-checks every pack against the new tag, no commit.
5. **Publish:** when the staged CI is green, push each tree as **one commit** (`lipika 0.1.0` plus the trailer) and tag `v0.1.0`; core first, then packs, then Android.
6. Story docs move to `docs/code/lipika-core/…`, `docs/code/lipika-android/…`, `docs/code/lipika-packs/…` in the workshop.
7. **App icon** (files in the workshop, `assets/icon/`; the user commits nothing):
   - `lipika-icon.svg`, `lipika-icon.png` (1024 px): the square icon, Phosphor `PenNib` bold, `#343330` on `#EEEAE3`. Also the Android legacy icon (render `mipmap-*` sizes from the SVG in the build or commit them).
   - `lipika-icon-foreground.svg`: the Android adaptive icon's foreground (pen inside the 66/108 safe zone, transparent background); the adaptive background is the colour `#EEEAE3`. Convert to a vector drawable for `mipmap-anydpi-v26`, and use the same foreground as the monochrome layer (themed icons).
   - `phosphor-licence.txt`: Phosphor's MIT notice (© Phosphor Icons); ship it in `lipika-android` (e.g. `licences/phosphor.txt`) and list it on the app's licences screen.
   - Copy them as they are into the lipika repos; do not redraw.

## Milestone A7: Android corrections (after S1; in the lipika repos)

1. **Hindi row without ळ.** Hindi has no ळ, but its placement leaves slot 34 empty. In the Hindi placement only: the row ष स ह becomes ष स ह क्ष ज्ञ (क्ष takes slot 34's place, x 0.544; ज्ञ takes slot 35's, x 0.66; ः stays at the right end). The next row then holds श्र त्र नुक्ता रकार ऱ्य रफार after the symbols key: six keys of width 0.116 placed with equal free space on both sides between the symbols key (ends at 0.146) and the row's right edge (0.992), i.e. starting at x 0.221. Marathi and every other layout keep their rows. After R1 this is a change to `packs/hindi/android.toml` only (with a version bump).
2. **Emoji tray corrections** (spec §3.1f, tests 80–81):
   - The key back to text (the layout's `short_name`) uses the same text size as the other keys' labels.
   - Search moves to the **top left**, first in the category row, before recents (as in WhatsApp). Its icon is monochrome, drawn in the key text colour like ☺︎ and ↵: U+2315 ⌕ from the system font, or a drawn magnifier (circle and handle) if the font lacks it; never the colour emoji 🔍.
   - The bottom bar keeps the key back to text in the emoji key's place and backspace in its place; the space slot types a space.
   - **One continuous list:** all categories in one vertical scroll, each starting with a small category heading. Tapping a category tab scrolls to it, and the highlighted tab follows the scroll. The shell gets the whole list once from `emoji_all()` and keeps it; the core's `EmojiCategory` event goes.
   - **Search in every installed language:** the core matches all loaded names locales (test 80). Names come only from packs with an enabled layout, plus English and the UI locale (R1 moves them; Japanese and Korean names were added by Claude, CLDR 49).
3. **English symbols as in Swarachakra** (`port_english_symbols_themea.xml` there, recreated, not copied). The symbols screen now reuses the letter grid, whose second row has only 9 slots, so `)` lands on the shift slot and everything after it shifts. Give the symbols screen its own grid:
   - row 1: `1 2 3 4 5 6 7 8 9 0` (as now);
   - row 2: **ten** keys `@ # $ _ \ * - = ( )` at the same x positions as row 1;
   - row 3: the shift slot stays empty (Swarachakra showed a disabled shift there), then `! " ' : ; / ?` in the slots of z … m, then backspace;
   - row 4: as on the letter screen.
   The letter screen is unchanged; `,` stays out of it, as in Swarachakra.
4. Report all of it as **not checked on a device**.

## Milestone J1: whole-sentence Japanese conversion (after P3)

Typing a whole phrase (きょうはいいてんきです) converts to 今日はいい天気です. Planned with the user before it starts.
- Data: **NAIST-jdic** in its MeCab form (BSD-style licence; word costs, word types and the connection-cost table), fetched with the user's approval, plus SKK-JISYO.L for vocabulary. Mozc's dictionary is not used: it is IPAdic-based and IPAdic's GPL compatibility is unclear.
- A new conversion engine behind the existing interface: a lattice over the reading, best path by word and connection costs; segments can be adjusted and each segment's candidates chosen; learning promotes choices.

## Later: after the core

- Export layouts to Unicode's CLDR keyboard format (LDML Keyboard 3.0), so other systems can use them.

**Learning task, first step of milestone A1:**
- Study `niruvt/swarachakra`'s hive geometry and reproduce it **identically**: row offsets, key widths and gaps (`hex_*_themea_1..5.xml`), the five keyboard heights (`INDIC_KEY_HEIGHT_FRACTIONS`, `LATIN_KEY_HEIGHT_FRACTIONS`), portrait/landscape and phone/tablet variants, chakra size and placement. The user's ten years of muscle memory depend on it.
- With a targeted search (ask the user first), study the original IIT Bombay Swarachakra's sizes and its simpler non-hive (rectangular) layout, only to learn it, not to reuse its implementation. Then design a straight, simple, basic style for people who prefer it (name to be decided).


## Milestone 5: note

**First push of M5: two fixes to M4 behaviour** (spec §6 "Text mirror", §7.1):
1. An `after_one` screen is used up only by a key that types text; backspace and other actions leave it open. Test: shift, backspace, letter → the letter comes from the shifted screen, then the main screen returns.
2. Text mirror: the engine updates its own copy of the text before the cursor after each commit and delete; `Context` replaces the copy. Test: held backspace with no `Context` between repeats deletes successive units, never the same one twice; when the copy is empty, nothing is deleted.

## Milestone 4: note

Besides its own tasks, add message IDs for the default labels of action keys (`backspace`, `enter`, `space`, `next_layout`, `next_input_method`, `hide`) to the English catalog (spec §10).

## Milestone 1: tasks (done)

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
