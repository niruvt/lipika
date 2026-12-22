# Settled decisions

One line each. The spec (`docs/core-spec.md`) has the details. New decisions are appended by the discussion session after user approval.

## Project
- Licence: GPL-3.0-or-later; all dependencies GPLv3-compatible.
- Free software first: libre Android (AOSP, GrapheneOS, LineageOS, Replicant) and Linux are the targets; proprietary platforms are optional and may never cost performance on free ones.
- Architecture: one portable Rust core + thin native shell per platform; C ABI boundary.
- The core is "ready" when it is ready for Android: milestones run Android-first (core stage 1, Android shell A1), then desktop (physical keyboard, Linux) and other platforms as separate milestones.

## Workflow
- Both sessions push directly to `main` (no branches, no pull requests), pulling with rebase first; both may edit any file, but anything beyond the current task needs the user's approval first.
- Formatting exception: the implementation session runs the installed rustfmt before each commit (`scripts/format.sh`, git hook in `.githooks/`); approved by the user.
- No local compiling, building or testing; GitHub Actions only.
- No waiting for or polling CI; the user says "proceed" or "failed"; on failure the implementation session fetches only the trimmed failure summary itself, from the run's `failure-summary` error annotation (fallback: the user pastes it).
- CI runs with read-only repository permissions; the one exception is the lock-file workflow, which may commit only `Cargo.lock`.
- The implementation session owns code and build files (incl. `Cargo.lock`) and either session marks a milestone `done` as soon as it sees CI passed on its last commit.
- The English message catalog is compiled into the library as the final fallback; shells may load a newer one over it.
- Default labels of action keys get message IDs in M4.
- One-key screens (`after_one`, e.g. shift, nukta) are used up only by a key that types text; backspace and other actions leave them open.
- The core mirrors the text before the cursor, updating it after its own commits and deletes; every `Context` from the shell replaces the mirror; with an empty mirror, nothing is deleted.
- On "pull", sessions read only the incoming diff, never whole files again.
- The licence text is in `COPYING` (GPL-3.0), added by the user.
- Rust toolchain pinned to 1.100.1; bumped only by a discussion-session decision.
- No comment blocks in code; all code and configuration is explained in `docs/code/` as a story per block (one file per source file, sections by name and line range), written at the end of each milestone.
- Anything the user can add from the internet (licences, templates, data files) is added by the user, not by Claude.

## Core design
- No I/O, threads, clock or global state in the core; deterministic; never crashes the host.
- No visuals in the core; the shell owns geometry and reports it (`SetGeometry`).
- Latest Unicode standard and its defaults always; deviations only as user overrides (mechanism decided at UI stage); nothing legacy.
- Every user-facing string is translatable (Fluent catalogs); code stays English.
- Layout format: TOML; IPA optional per output text, never required.
- All Unicode behaviour (segmentation, properties, normalization) comes from ICU4X.
- Layout rules settled in M1: every `@id` has its own `[key.id]` table; `[layout]` requires `id`, `name`, `script` (`direction` defaults to `ltr`); every arrangement has a `main` screen; `opens` targets must exist in every arrangement using the key; lone `@` is text, `""` is rejected; `chakra` is a template name or `false`; `swipeable` defaults to true, `width` to 1.0; (the row-width warning was later removed with the visual fields).
- No visual elements in layout files (widths, shades, shapes, styles); they belong to shell TOML files. `label` stays. Keys per row are free.
- Rings: the layout sets a global slot count (2–12) and `start_angle`; slots always spread evenly (no bulging). Rings for the script's letters keep the global count and use empty slots (type nothing) so directions match muscle memory; other rings (e.g. quotes) override count and/or angle. `start_angle` only turns the wheel; a tap always types the key's own text. Consecutive empty slots are reported as one merged blank.
- Ring `mode`: `replace` (default) or `append`, set on a template or a key (key wins); the shared consonant matra ring is `append`.
- Rings can be shared templates or inline on one key.
- Vowels come from the अ key's chakra (tap अ = अ), no vowel row; whole vowels sit in the same slots as the matras.
- Halant is a ring slot; a tap without a swipe gives the consonant with its inherent "a".
- Rafar, trakar and nukta are screens of combined forms (र्क, क्र, क़ …), acting forwards only; generated screens may come later.
- Hive or rectangle is purely a shell setting; no per-language symbol (a globe key comes later).
- `"@gap"` row entries keep grid positions empty so all scripts can share one grid shape.
- Named key groups with `+`/`-` expressions; optional generated screens (copy a base screen, transform a group in place with prefix/suffix, keep or blank the rest). Hand-written screens remain the norm.
- Preview: one `[preview]` table per layout (triggers + key group), no named modes; it shows the accumulated prefix on the key group until another output, action or context change; preview only. Redundant triggers (one equal to, or the ending of, another) are rejected so the author resolves them. No file-order dependency, no `indexmap`.
- Long-press: one per key, as an action, a `lock` of the key's screen (shift, nukta), or a one-key page of keys; never while a chakra is open; Indic long-press use still to be designed (remind the user once the rest of the core is settled).
- A master file lists the layout files; user settings `layout_order` and `enabled` (edited by front ends) override its order; the engine holds all layouts and switches itself.
- Backspace `grapheme` is offered only for scripts whose virama clusters are kept together by Unicode (decided from Unicode data, not hard-coded); elsewhere the default is `akshara`, and asking for `grapheme` is rejected.
- Settings ranges: `dead_zone` 0–0.9, `hysteresis` 0–0.5; `ui_locales` defaults to empty (English).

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
- No global backspace setting: each layout declares its own mode (`[layout] backspace`), defaulting from Unicode data; the validator rejects `grapheme` for scripts Unicode does not cluster. Users may still override per layout. (User decision, M5c.)
- A long-press `keys` page is a generated screen `long_press.<key id>` (one row of those keys) opened for one key. A `next_layout` key switches the engine's layout and returns `StateChanged`; `Action::NextLayout` is not used. In generated screens, group membership uses a key's own text; key tables change their label. (User decisions, M5c.)

## Suggestions and learning
- Learning and suggestions are both opt-in and independent. (Auto-space was opt-in; now removed, see below.)
- Suggestions: completions, suffix attachments (inflections), next-word predictions after a space.
- Word sources in many formats with roles `words`, `suffixes`, `ngrams`.
- Learning store encrypted in the core; the key always comes from the shell.
- No IndoWordNet data bundled until its licence is checked.

## Open
- Long-press behaviour.
- Real layouts are designed fresh in our model, using the old Swarachakra only as inspiration; nothing is copied or converted mechanically. IIT Bombay IDC is credited in the README. Gaps found go to `docs/gaps.md`, never worked around.
- The hive grid must match `niruvt/swarachakra` exactly (positions in layouts; sizes, heights and widths in the Android/iOS shells). A simpler straight style, inspired by the original IIT Bombay rectangular layout, is designed at the shell stage.
- Inclusive Unicode features (all ICU4X/CLDR data, Unicode-3.0, GPLv3-compatible): case-transformed generated screens, script and CLDR coverage checks (warnings), combining-mark flags for ◌ display, Hangul via NFC (5e); word segmentation for Thai, Lao, Khmer, Burmese (7); bidi and mirroring in shells; LDML Keyboard 3.0 export later. Chinese/Japanese segmentation dictionary disabled until its third-party licences (IPADIC) are confirmed.
- Transliteration input is rejected for every script.
- Conversion engines (Chinese, Japanese, …) are supported through one core interface declared per layout (`conversion = { engine, sources }`); built-in `table` engine now (8b); Rime, Mozc or others later behind the same interface.
- Emoji screen (8c): switched on/off in the master file, overridable by the user setting; categories, variants, recents (encrypted, learning only) and search; data from Unicode/CLDR added by the user.
- Spoken names for screen readers for every key, ring slot and action: the output itself by default (कि), `[speech]` overrides, CLDR annotations / Unicode names only for unpronounceable outputs (5e).
- Scripts with their own digits include them as keys in their layouts (5d); no digit conversion and no warning for scripts without native digits.
- Compose sequences per layout (`[compose]`), mainly for physical keyboards (6).
- Generated screens with `others = "blank"` keep every key with an `action` or `opens`; only plain text keys become gaps. Function keys need no separate marker.
- A `lock` key must appear on the screen it opens.
- Real layouts keep the original ring orientation: `start_angle = 0` (slot 0 up, slot 5 down), as the old `findArc` code and wheel comment show; the spec's earlier "original = −18" was wrong. Test 37 keeps −18 as a plain example. (User decision, M5d.)
- Layouts hold no positions: no rows, no order, no `@gap`. Every key has an ID (its text, or its `[key.id]` name); the same ID on two screens is the same place. Placement lives in the shell's geometry file keyed by ID (hive grid reproduced there). Generated screens gain `map` and `others = "keep" | "drop"` (dropped places are true blanks). `opens` defaults to `after_one`. Malayalam: one 12-slot എ key (vowels right, signs mirrored left), chillu key opens a mapped chillu screen with all nine chillus.
- Key IDs and screen names are in the layout's own language (`ചില്ല്`, `नुक्ता`); only `main` and shared action keys stay neutral. Dropped keys disappear completely (no outline, no touch area); other keys keep their places.
- Rings are now **arrays**: an ordered list of 2–12 elements (`[array.name]`, `elements`, `mode`), used alike by wheel (chakra) shells and list shells. Wheel angles (`start_angle`, compass ties) are shell data sent with `SetWheel`; list shells use `PickElement`. No `directions` field (length is the count) and no consistency warning between arrays.
- Generated screens: screen-level attributes apply to the changed keys only (chillu screen `array = false`); a `map` value `"@id"` places that key table at the base key's ID (bare nukta sign at the त्र place). Bangla's duplicate ব is dropped (one key; a shell may draw the same definition twice). Keys whose text is clear are named by their text (`[key."।"]`); native words only for screens and the remaining keys, all listed in `docs/gaps.md` for review. (User decisions, 5d follow-up.)
- Generated screens may `add` keys the base lacks (bare nukta). `drop` stays as is: vowels and punctuation on the old nukta page were a bug. Native key/screen names only where a native speaker confirmed them (Devanagari, Asomiya, Bangla, Gujarati, Malayalam); English for Odia, Kannada, Telugu, Punjabi until confirmed.
- Key IDs never decide placement; the same ID may sit at different places on different screens. Same place is only by explicit mapping: each generated key records its source base key (e.g. ൻ from `map` ന), and the shell places it there. Geometry is per screen.
- Spoken-name fallback data reaches the core as one TSV per locale through `add_speech_source(locale, bytes)` (CLDR annotations per locale, Unicode names under `und`), converted once by the user. Only text made of combining marks and invisible (Default_Ignorable) characters falls back; symbols are spoken as themselves. Case mapping uses `icu_casemap`, coverage uses CLDR main exemplars from `icu_locale` (both Unicode-3.0). (User decisions, M5e.)
- Exception to "things the user adds": Claude fetches the Unicode and CLDR data for spoken names and processes it (`scripts/speech-names.py` → `speech/und.tsv`, Unicode 17.0.0 names of marks and Default_Ignorable characters only). CLDR 49 annotations have no entries for marks or invisibles, so they add nothing under the marks-and-invisibles fallback and are not shipped. (User decision, M5e.)
- The script check of §3.1d (warning for characters outside the layout's script) is removed: layouts legitimately need such characters in many places (currency signs, ॐ, shared punctuation). Test 51 is dropped. (User decision, M5e.)
- Word sources belong to a layout: `add_word_source(layout_id, format, role, bytes)`, one lexicon per layout. (User decision, M7.)
- Gzip word sources are decompressed with `flate2` (pure-Rust `miniz_oxide` backend; MIT/Apache-2.0/Zlib). (User decision, M7.)
- Count-less formats: `plain` by rank, `hunspell`/`wordnet` 1; merged sources sum; the 500k limit drops the least frequent. (User decision, M7.)
- Word segmentation uses `WordSegmenter::new_lstm`: LSTM for Thai, Lao, Khmer and Burmese, and no Chinese/Japanese dictionary, which stays disabled (§6). (User-approved search, M7.)
- Compiled lexicon: `SCLX` signature, format version 1, variable-length numbers; another version or damaged data is refused and the shell rebuilds it. Lexicons of unknown layouts in a cache are ignored. (M7 implementation choice.)
- A1 comes right after 11 (C ABI); 8, 8b, 8c, 9, 10 and 12 follow it, each adding its Android part. The ABI exposes the full §5 API from the start (later features return empty), so nothing in A1 is reworked.
- C ABI data: events and actions as `#[repr(C)]` structs; state, layout, warnings, errors, modes and completions as JSON written with `serde_json` (ffi crate only). (User decision, M11.)
- The C header is hand-written; CI compiles and runs a C smoke program against it and the static library. (User decision, M11.)
- The ABI also exposes `sc_warnings`, `sc_backspace_modes`, `sc_lexicon_complete`, `sc_add_speech_source`, `sc_spoken_name`, `sc_spoken_key_name`; the core has stub user-data calls until M9. (User decision, M11.)
- Missing letters placed (5d follow-up 3): ऍ on a ॅ key array (element 6); Bangla ৗ on ৃ (element 7); ৎ a main key in Bangla and Asomiya; Odia ୟ a main key and ଵ via the nukta map ୱ → ଵ; Punjabi ੴ on । (element 1), ੳ ੲ ੍ਹ on ੍ (elements 3–5); Kannada and Telugu vowel signs only on the ೆ/ె key, the ೃ/ృ key removed. प्र and પ્ર are not added (the trakar screen types them). The coverage check accepts exemplars typed as a sequence of outputs. (User decisions.)
- Android shell (A1): Kotlin with a small C JNI file (`bridge.c`) over the C ABI; shell configuration stays TOML and is read through the new `sc_toml_to_json`; a separate `android.yml` workflow builds the core with `cargo ndk` and a debug APK, and replaces the release `android-latest` with that single APK. (User decisions, A1.)
- The hive geometry is generated once from the old app by `scripts/android-hive.py` into `android/app/src/main/assets/shell/hive.toml`; placement is slot → key ID per layout, generated keys take their source key's slot. (A1 implementation choice.)
- Suggestions (M8): completions and suffix attachments alternate by rank (best completion, best suffix, …), duplicates shown once; next-word predictions use the longest matching n-gram context first (up to four words), then back off to shorter ones. A completion equal to the typed word is not shown. No suggestions in password fields. (User decisions, M8.)
- Android: dictionaries are read from a repository folder `words/` (copied into the app); the settings screen has switches for suggestions and `auto_space`, applied to every layout. (M8 implementation choice.)
- Conversion (M8b): tables load through `add_conversion_source(layout_id, bytes)`; candidates are exact readings first, then longer readings starting with the typed one, each by frequency, at most 3 (the suggestion limit). Space with a reading commits the first candidate and enter the reading, neither typing its own character. A `Context` ending in the reading is treated as the shell's echo of its composing text; any other text ends composing. On Android, tables are read from `words/`, and the suggestion bar is shown on layouts with a conversion engine. (M8b implementation choices.)
- Suggestion limit by width (user decision): the core offers up to 16 suggestions and 64 conversion candidates, ranked; shells show as many as fit their width. Spec §5.3 and §9.2 changed.
- Dictionaries (user decision, exception to "Things the user adds"): Claude fetched GPLv3-compatible word lists into `words/` (sources and licences in `words/README.md`): FrequencyWords (CC BY-SA 4.0) for English, Bengali, Malayalam; LibreOffice Hunspell lists for Hindi, Assamese, Gujarati, Telugu (GPL). Marathi and Bengali Hunspell lists (GPL-2.0 without "or later"), and Kannada, Odia, Punjabi (no licence found) were left out.
- Android signing: a debug keystore is committed so every CI build installs over the last one.
- Emoji screen (M8c): the Android emoji key is cut from the left end of the space bar, as wide as the globe key, on every main and symbols screen (user decision). Claude fetched Unicode's `emoji-test.txt` and converted CLDR emoji annotations to `emoji/names-<locale>.tsv.gz` (Unicode-3.0, user decision; `scripts/emoji-names.py`). Until the encrypted store exists (M9), recents live only in memory, and only when learning is on. The panel's ⌫ is sent as a physical backspace. (M8c.)
- Learning store (M9): crates chacha20poly1305, zeroize, getrandom (user decision); the day comes from a new `SetDay` event (user decision); saving after 20 changes, on hide or input-method switch, and after a wipe (user decision, chosen over saving after every word because rewriting a store of up to a few megabytes per word costs flash writes and battery, while losing at most 19 changes is minor). Android keeps the key wrapped by the Android Keystore (Android 6+; older versions learn in memory only) and has a learning switch and a delete button.

- New milestone A2 after 12: corrections to the Android shell from on-device testing.
- Swipe decoding (M10): template matching per spec §9.3 with 32 resampled points; score = location distance (in key sizes) + 0.5 × shape distance − 0.08 × ln(1 + frequency); candidates are words starting with a key within 1.5 key sizes of the path start and ending within 2 key sizes of its end. The time cap is a candidate cap (4000 words), since the core has no clock. A path counts as a swipe when it crosses ≥ 2 swipeable plain keys and travels further than the dead zone, so border jitter during a tap stays a tap. Up to three alternatives fill the suggestion bar until the text before the cursor no longer ends with the swiped word; picking one replaces the swiped word. Android adds a swipe-typing switch and a finger trail. (M10.)
- Fuzzing and benchmarks (M12): no fuzzing crate; fixed-seed generated and damaged inputs run as ordinary tests, so CI checks the same cases every run. The §11 targets are for an old 32-bit phone and cannot be measured on CI (unoptimised tests on fast machines), so the tests use loose bounds that catch gross slowdowns: `handle_event` p99 < 25 ms, swipe decode with 100k words < 1000 ms (raised from 500 ms after a CI run at 518 ms), compiled-lexicon load < 3 s. (M12.)
- Moved chakras: a movement gate (nothing selected until the finger moves beyond the dead zone from its touch-down point), so a chakra drawn under the finger never selects at touch-down. A2 lists the shell corrections; A3 is a Swarachakra comparison report.
- Backspace with selected text: `Context.has_selection` and a `DeleteSelection` action; backspace deletes the selection in every mode (A2).
- A2 recreates Swarachakra's look and behaviour fresh; nothing is copied (README promise kept).
- A2 shell: the chakra is drawn in a popup over the app, as in Swarachakra; the area sent as `keyboard_rect` reaches the top of the screen and may spill past the left, right and bottom edges by `overflow` = 0.5 radius (`shell/hive.toml`), so only chakras that would lose more than that move. Colour themes, key text sizes (24/21 sp; 21/18 sp on upright tablets), square keys with outlines, the chakra's inner and label proportions and the 70 ms show delay (a setting) are recreated from Swarachakra, with no code or resource copied. Space long-press opens the system keyboard list. Settings use Android's built-in widgets; Material Components would need approval (gaps 30). (A2.)
- No `auto_space` setting: a picked suggestion or decoded swipe word is always followed by a space; suggestions are ranked by statistics only.
- Backspace in grapheme mode (§6.3): a single tap on a conjunct cluster opens a `DeleteChoice` list of partial deletions after `backspace_quick_ms` (300 ms); standard conjuncts (typed by hand-written keys) count as one unit or are deleted whole; quick taps delete code points (the whole series); holding deletes whole clusters; leaving the list changes nothing. Generic vocabulary: suggestion kind `DeleteChoice`, event `Dismiss`, existing `DeleteBefore`.
- A2 items 11–12 (implementation readings): a choice option is shown as the current word as it would remain (text from the last space); an option that would show nothing (a word made only of the cluster) is left out, which is how क्ष्म offers only क्ष, क्ष्. A tap put off while the key is held past the window opens the list only after the key is let go (the shell is asked for the timer again), never while held. Tests 64 and 65 read their spec examples as full sequences: the quick series on उष्ट्यामधून deletes न, ू, ध, म, ा, य, ्, ट and a hold deletes न, धू, म, ष्ट्या, उ (the spec lists skip म). Android shows the list as its own screen of three options per row, with a backspace key and a "Keep" key. (A2.)
- Test 62 reading: picking the option उष् leaves उष् and so deletes `ट्या`; the spec's "deletes `्ट्या`" would leave उष, contradicting the option's text and the preview it says starts. The test follows the option; the spec wording awaits the user's correction. (A2.)
- Android: no globe key; long-press on space lists the enabled layouts plus "Other keyboards…" (system picker); the freed key is the emoji key (A4).
- Generated screens gain `elements`, `compose`, function-key `map` and chained bases; wheels gain shared empty slices; the core composes new output with the text before the cursor under NFC (L1, Korean and Japanese prototypes). ん is its own key; the わ and や rows include the archaic kana Unicode encodes; only encoded kana ligatures are offered.
- Inflection (I1): one model, stem + ending class (Hunspell strip/add/condition rules, or `starts` classes for open endings like okurigana); data-driven, language-agnostic; replaces suffix attachments. Picks add a provisional space, removed when an ending is picked, a combining mark is typed or attaching punctuation follows (Marathi घराला and Hindi घर में without a language switch).
- Japanese: whole-sentence conversion (J1) on NAIST-jdic (BSD-style) + SKK; Mozc's IPAdic-based dictionary not used (GPL compatibility unclear).
- `SelectLayout { id }` event (spec §5, user decision for A4): the shell's space-bar popup switches straight to a layout; it resets screen, preview and touches like the globe key's `NextLayout`; an id that is not an enabled layout, or the active one, changes nothing. (A4.)
- I1 (user decisions): Hunspell `.aff` files reach the core as word-source role `affixes`; a `suffixes` source becomes an attached class `suffixes` applying to every word; a class may say `applies_to_all = true` (the Marathi set does); the core reads SKK conversion sources directly, recognised by their form, okurigana letter = class name.
- I1 (implementation readings): endings are shown as `+ending` (e.g. +ला); picking one replaces only the part of the word that changes (मुलगा + ला: delete ा, commit ्याला). Completions include inflected forms only of classes named by entries (not `applies_to_all` or `suffixes` classes, which would add every form of every word); forms of the typed word itself are offered as endings, not completions. Forms rank by their stem's learned use, then the stem's frequency; endings by learned use, then their order in the class (first listed first). A recognised form also teaches its stem. Compiled lexicon cache version 2 (classes and entry classes stored). The Marathi classes live in `marathi.toml` (gaps 33). (I1.)
- Marathi and Hindi are separate layouts (user decision, like Bangla and Asomiya): `marathi.toml` (Shantanu Oak's Marathi Hunspell dictionary and affix rules, the Marathi ending classes) and `hindi.toml` (LibreOffice Hindi dictionary and its `hi_IN.aff`, no ळ, so no ऴ either). Both keep the old Devanagari key arrangement (the hive generator places both from Swarachakra's MainLanguage). The Marathi dictionary is used on the user's instruction; it is published as GPL-3.0 and the user is confirming rights with the author (gaps 35). (I1.)
- Space long-press: the core alone owns the timer (`layouts` action → `ShowLayouts`); the shell's own timer is removed (it raced with `next_input_method`). Device-only behaviour is reported as unverified unless a test covers it.
- CI time: documentation-only pushes skip CI; the Android workflow runs only when the APK's inputs change; Android builds arm64-v8a only; Gradle build and configuration caches on; dev profile keeps line tables only.
- L1 (implementation readings): with `elements = true`, a `map` entry may name an element of a `replace` array (い on the small-kana screen), not only a key. On a generated screen with `elements` or `compose` and `others = "drop"`, an unchanged own text and unchanged elements become empty, so the small-kana screen keeps only small kana; a key with nothing left is dropped. A cycle of generated screens is reported as an undefined base screen. Composing with the text before the cursor applies to ordinary typing only (not picks, search or conversion input). Korean keys type precomposed syllables from `replace` arrays instead of conjoining jamo with `append` arrays (see gaps 38). The Japanese and Korean layouts are not yet in `keyboards.toml` (no shell geometry yet).
- Keyboard start (A5): enabled layouts only, data loaded into a second engine on a background thread and swapped in; per-file lexicon caches keyed by content; emoji data on demand; `layout_info()`; release APK.
- Emoji tray (A6): ~44 dp cells, the way back in the emoji key's place, labelled with the layout's new `short_name` (default: first akshara of `name`; Latin `En`); bigger, bolder emoji and enter icons; layout menu at the keyboard's optical centre.
- Layout arrows (A6): `previous_layout` / `next_layout` keys on both sides of space, hidden by the core when fewer than two layouts are enabled.
