# Swarachakra and lipika for Android: a comparison

Milestone A3. This report compares `niruvt/swarachakra` (the modernised fork of IIT Bombay's Swarachakra, one Java app for ten scripts) with the lipika Android app (a Kotlin shell over the Rust core of this repository), as of December 2026. It is based on the two code bases and on the first tests on a phone. Each section covers the same three points: where lipika is ahead, where it is not there yet, and what would close the gap. Proposals are collected at the end for the user to decide on. Nothing here changes code.

## 1. Typing: chakra, screens, preview, backspace

**lipika is ahead**
- **One model for every script.** In Swarachakra, each script is a Java class of about 900 lines with 135 hand-written key entries, and its special keys (rafar, trakar, eyelash-ra, nukta) are code paths in a 1,050-line exception handler. In lipika, a layout is a TOML file. Arrays, groups, generated screens (rafar and nukta forms, spec §3.1b) and long presses are data, so a script can be added or corrected without code.
- **lipika placement follows a rule.** Swarachakra opens the chakra at the key and centres it on the keyboard only for keys marked by hand (`centerChakraOnKeyboard`). lipika moves a chakra only when it would leave the allowed area (spec §7.2). Since A2 it is drawn over the app as in Swarachakra, so edge and bottom keys are handled without per-key marks.
- **Gesture details are specified and tested.** These include the dead zone, hysteresis, the movement gate for a moved chakra, multi-touch (several fingers at once) and long presses with their timers, in acceptance tests 4–9.
- **The preview after a virama.** Typing a consonant with virama opens a screen of combined forms (spec §3.5), configured per layout (`starts_after`). Swarachakra has a fixed halant mode in its listener.
- **Backspace.** Swarachakra deletes a whole grapheme using character tables, and Punjabi falls back to the Devanagari tables (noted as likely wrong in its own README). lipika offers five modes (grapheme, peel, code point, akshara, word), optional escalation while held, selection deletion, and the choice on backspace: one unhurried tap on a conjunct offers how much to keep, and quick taps delete one character each (spec §6.3, tests 61–66).
- **Physical keyboards.** The core already accepts physical backspace with repeats. The full physical-keyboard chakra is milestone 6.

**Not there yet**
- **Muscle memory is still being checked.** The hive geometry was reproduced from Swarachakra's files (A1), but the A2 corrections (label sizes, chakra drawing, placement) are fresh and have been confirmed on one phone only. The first device test reported a misplaced Devanagari chakra; the fix (positions measured from the real windows) awaits a test.
- **Latin long-press variants.** Swarachakra's long press on a Latin letter opens a full-page grid of up to 70 Unicode variants, generated from a mapping file. lipika's Latin layout has only a few long presses.
- **Wheel text sizes.** Swarachakra shrinks wide labels per arc. lipika does the same, but Malayalam and Tamil-width labels have not been reviewed on a device.

**What would close the gap**
- A side-by-side device session with both apps, key by key, against a short checklist: chakra size, position, label sizes, timing.
- A Latin variants array per letter, generated from Unicode data into the layout file, shown as a long-press screen (the core's arrays and screens already allow it).

## 2. Layouts and scripts

**lipika is ahead**
- **The same ten scripts, as data:** Asomiya, Odia, Kannada, Gujarati, Telugu, Devanagari, Punjabi, Bangla, Malayalam and Latin. Each layout is checked when loaded: coverage of the script's letters, references, locks and IPA (spec §3, tests 1–3). Swarachakra's per-script ports are "structural, linguistically unverified" by its own account.
- **Unicode-current text handling.** NFC normalisation and grapheme rules come from ICU4X (the latest Unicode version, shown on the settings page), so the deletion units are the standard's, not tables kept by hand.
- **Conversion engines.** A layout can declare a conversion table (for example, a reading turned into characters), so Chinese and Japanese style input is possible. Swarachakra has none.
- **IPA data per key** (spec §3.1c) and spoken names for every key and character (`speech/`).

**Not there yet**
- **Native-speaker review.** Odia and Punjabi need it (gaps 26–27), as do the hive slots for ৎ and ୟ (gap 28).
- **No new scripts yet.** Tamil, Perso-Arabic and the other Brahmic scripts were researched for Swarachakra and are not implemented in either app.
- **No rectangular (non-hive) style.** The simpler style for people who prefer it is planned (A1 learning task) but not designed.

**What would close the gap**
- Review sessions per script with native speakers, recorded as decisions.
- A Tamil layout as the first new script, since the layout format already carries everything it needs.
- A design note for the rectangular style.

## 3. Suggestions and dictionaries

**lipika is ahead**
- **Suggestions for Indic scripts.** Swarachakra suggests only for Latin (one SCOWL word list of 576 KB). lipika completes words and suffixes and predicts the next word from n-grams (longest match, then back-off) in every layout that has word sources. That is up to 16 suggestions, shown as many as fit the width, and up to 64 conversion candidates.
- **Bundled dictionaries with recorded licences:** FrequencyWords for English, Bangla and Malayalam (CC BY-SA 4.0), and LibreOffice Hunspell for Hindi, Asomiya, Gujarati and Telugu (GPL), with notices in `words/`. The lexicon is compiled once and cached.
- **Many formats:** plain, frequency, Hunspell, AOSP, WordNet, corpus and n-gram, gzip included.

**Not there yet**
- **Dictionaries didn't reach the phone in A2.** Suggestions came only from learned words. The likely packaging cause is fixed (gap 31) but unconfirmed.
- **Some languages have no dictionary.** Marathi, Kannada, Odia and Punjabi lack one, because no source with a clear GPL-compatible licence was found (gap 29). Marathi is the user's own language.
- **No ranking against what is on screen.** Suggestions are not corrected for mistyped neighbours (no proximity model). Swarachakra has none either.

**What would close the gap**
- Confirm the dictionary fix on the phone. If it still fails, add an on-screen count of loaded words to the settings page.
- Search, with the user's permission, for licensable Marathi, Kannada, Odia and Punjabi word lists (for example, frequency lists built from openly licensed corpora such as Wikipedia dumps, whose CC BY-SA licence is compatible).

## 4. Swipe

**lipika is ahead**
- **Swipe is a property of the layout** (`swipe_allowed`), with a user switch. Decoding uses the layout's own lexicon and learned words, with deterministic ranking and bounded work (spec §9.3, tests 17–19). Up to three alternatives fill the suggestion bar and replace the swiped word when picked.
- **Benchmarked on 100,000 words** (test in M12).

**Not there yet**
- **Swarachakra's decoder is tuned on a phone; lipika's is tuned only on synthetic tests.** Both use the same kind of algorithm (comparing the drawn path with each word's ideal path, pruned by first and last letter).
- **Swipe is allowed only in the Latin layout.**
- **A failed swipe gives no feedback in the app** (the core reports `SwipeFailed`).

**What would close the gap**
- A device session tuning the three weights (location, shape, frequency).
- Haptic or visual feedback for `SwipeFailed`.
- Decide whether swipe makes sense for Indic layouts.

## 5. Learning and privacy

**lipika is ahead**
- **Learning is encrypted.** Swarachakra's personal dictionary is a plain file in app storage. lipika's learning store is encrypted (XChaCha20-Poly1305, key kept apart and zeroed after use) and size-limited. It is pruned by count and age, wiped by forgetting the key, and saved every 20 changes, on hide and on keyboard switch.
- **Learning respects the app's wishes.** It is off in password fields and when the app asks for no personalised learning, and it is off by default (spec §4).
- **Learning covers every layout.** It learns words, suffixes and word pairs. Swarachakra learns Latin words only.
- **No network in either app.**

**Not there yet**
- **No export or import of learned data for the user** (the core has the calls).

**What would close the gap**
- An export and import button pair in the settings, using the core's user-data calls, so learning survives a phone change.

## 6. Themes and settings

**On a par since A2**
- The same ten colour themes and derived colours, chosen as tiles without names.
- Five keyboard heights.
- Drag-to-reorder layouts with enable boxes.
- Long press on the space bar opens the system's keyboard list.

**lipika is ahead**
- **Settings Swarachakra lacks:** the chakra delay, the quick-backspace window, and switches for suggestions, swipe and learning.
- **Every core message is translatable** (spec §10).

**Not there yet**
- **Material 3 look.** Swarachakra uses the Material Components library. lipika imitates the look with Android's built-in widgets (gap 30).
- **UI language.** Swarachakra has its own UI language picker with Marathi strings. lipika follows the system language, and only English messages exist (`i18n/en`).
- **Onboarding.** Swarachakra has a short screen-by-screen guide for enabling the keyboard. lipika has two buttons.

**What would close the gap**
- Approve the Material Components library (Apache-2.0), or accept the imitation.
- Marathi and Hindi message catalogs, plus a UI language choice that overrides the system language.
- A short onboarding page.

## 7. Accessibility

**lipika is ahead (in the core)**
- **Spoken names.** The core gives a spoken name for every key and character, per locale, with a fallback for marks and invisible characters (`speech/`). Swarachakra has no accessibility support.

**Not there yet**
- **The Android shell does not use the spoken names yet.** Keys are drawn on a canvas without an accessibility node tree, so TalkBack cannot read them.

**What would close the gap**
- An accessibility node provider in the keyboard view that announces keys, chakra elements while a finger moves, and suggestions, using the core's spoken names. This would make lipika the first accessible Swarachakra-style keyboard.

## 8. Size and speed

**lipika is ahead**
- **A tested core.** The core has property and fuzz-style tests, determinism checks and performance bounds (M12), and runs the same code on every platform (Android now, desktop later).
- **Bounded work everywhere:** suggestion and swipe candidate caps, input-size limits and storage limits.

**Not there yet**
- **Size.** lipika ships a native library (Rust core with ICU4X data) and about 4.7 MB of data (3.6 MB of dictionaries and 1.1 MB of emoji data), against Swarachakra's Java-only app with one 576 KB word list. The APK sizes have not been compared.
- **Speed on a device has not been measured.** The CI bounds are loose by design (spec §11 targets an old 32-bit phone).

**What would close the gap**
- Record both APK sizes in CI.
- Build per-architecture APKs if the size matters.
- Measure key-to-screen latency and chakra opening time on the reference phone with a small timing log in a debug build.

## Proposals for the user

1. Device session with both apps side by side: hive, chakra size, position and label checklist (§1).
2. Latin long-press variant screens generated from Unicode data (§1).
3. Native-speaker reviews for Odia and Punjabi, then a Tamil layout (§2).
4. Design the rectangular style (§2).
5. Confirm dictionaries on the phone, and search for Marathi, Kannada, Odia and Punjabi word lists (§3).
6. Swipe tuning on a device, plus feedback for failed swipes (§4).
7. Export and import of learned data (§5).
8. Material Components, Marathi and Hindi UI catalogs with a UI language choice, and onboarding (§6).
9. TalkBack support from the core's spoken names (§7).
10. APK size tracking in CI, plus a device latency measurement (§8).
