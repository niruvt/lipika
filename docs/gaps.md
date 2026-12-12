# Gap report (milestone 5d)

What the old project (`niruvt/swarachakra`) does that our model cannot express, or expresses awkwardly, plus linguistic doubts found while designing the real layouts. Nothing here was worked around; each item waits for a decision.

## Model gaps

1. **`drop` removes more than the old pages did.** The old nukta and eyelash-ra pages emptied only the consonant places (codes 1–39) and kept punctuation, vowel and sign keys (`MainLanguageExceptionHandler.handleNukta*`, `handleEyelashRa`). Our nukta and eyelash-ra screens are now generated with `map` and `others = "drop"`, which also leaves out punctuation, the vowel and matra keys and the signs; only the mapped letters and the function keys remain. `others = "keep"` would instead keep every unmapped consonant typeable. Neither matches the old pages exactly.
2. **Bare nukta in Bangla and Asomiya.** The old nukta page put the bare nukta mark at code 39, which is an empty place in these two scripts. A `map` can only change a key that exists on the base screen, so these nukta screens have no bare nukta mark. (Devanagari and Gujarati place it at the त्र / ત્ર place with `"@़"`.)
3. **Chakra centred on the keyboard.** The old danda and quote keys (codes 45–47) open their chakra at the keyboard's centre (`centerChakraOnKeyboard`). Our chakra moves only when it does not fit (spec §7.2). The layouts give these keys ordinary rings.
4. **Halant preview after a cursor move.** The old `handlePreview()` re-reads the text before the cursor after every key and restarts halant mode if it ends in consonant + virama. Our preview ends on any `Context` change and starts again only on the next output.
5. **Ten elements on eight physical directions** (shell stage). With `start_angle = 0`, east and west fall exactly between two elements, and two elements per array cannot be reached from a physical keyboard. Wheel angles and the compass table are now shell data (`SetWheel`); the shell's geometry file must settle them.
6. **Latin caps lock by double tap.** The old shift key locks on double tap or long-press (`EnglishKeyboardActionListener.handleSpecialInput`). Our model has the long-press `lock` only.
7. **Latin variant page.** Long-pressing a Latin letter opened a full-page grid of up to 7×10 variants (`LatinVariantPageView`, data in `assets/latin/variants.txt`, generated from Unicode). Our `long_press = { keys = […] }` page is one row. The layout has no variant pages yet; the variant data is for the user to add (see below).
8. **Space long-press.** The old long-press on space opens the system's input-method picker; our only action is `next_input_method`, which switches. The layouts use `next_input_method`.
9. **Repeating enter.** The old enter key repeats while held (`isRepeatable`); our model repeats only backspace.
10. **One label for a key on two screens.** The symbols key shows `१२३` on `main` and the same label on the symbols screen, where it leads back to the letters. The old app used a single icon, so nothing is lost yet, but a per-screen label is not expressible.
11. **Latin "more symbols".** On the old Latin symbols page, shift toggled a "more symbols" mode that has no layout of its own. Our symbols screen simply has no key there.

## Letters the old grid cannot reach

12. **Code 38 is not on the grid.** The shared hex grid comments out code 38, so these letters were unreachable in the old app and have no key in ours yet: प्र (Devanagari), પ્ર (Gujarati), ৎ khanda ta (Bangla, Asomiya), ୟ yya (Odia), ੍ਹ pairin ha (Punjabi). ৎ and ୟ are common letters; they need a place (a ring slot, a long-press, or a grid change), which is a design decision.
13. **Currency ring.** The old `$` ring lists 11 currencies on a 10-arc wheel, so ฿ was never reachable. Our ring keeps the ten reachable ones.

## Linguistic doubts

14. **Repha and trakar outside Devanagari.** Trakar and rafar are generated as ra + virama + consonant and consonant + virama + ra in every script that had them (Bangla, Asomiya, Odia, Kannada, Telugu, Gujarati). The old code ported this structurally and marked it unverified; it needs native-speaker checking, especially Kannada and Telugu, where the old code shows the forms with sample labels.
15. **Trakar on ra itself.** The old pages also produced र्र and ligature + ्र (क्ष्र). Following the spec's example, our trakar and rafar screens leave ra unchanged (`$consonants + $conjuncts - $ra`).
16. **Asomiya ra in conjuncts.** The old Asomiya table writes শ্র and ত্র with Bengali র (U+09B0) but uses Assamese ৰ (U+09F0) for trakar and rafar. Our layout uses ৰ throughout.
17. **Bangla va.** The old table has ব at both the ba and the va place. Key IDs must be unique on a screen, so Bangla has one ব key; a shell may draw the same key definition twice (user decision).
18. **Gujarati ZHA.** The old nukta page maps ja to ૹ (U+0AF9, GUJARATI LETTER ZHA). ZHA is an independent letter, not ja + nukta; whether it belongs on the nukta screen needs checking.
19. **Odia ଶ୍ରୀ.** The old ଶ୍ରୀ key had the matra ring, which would append a second vowel sign. Our key has no ring.
20. **Kannada and Telugu nukta.** Both scripts have a nukta sign (U+0CBC, U+0C3C) for loanwords; the old layouts offered none, and neither do ours.
21. **Punjabi virama.** Gurmukhi has no halant on the ring (slot 0 is addak); the bare virama is only on the rare-signs ring, as in the old layout. No halant preview is defined for Punjabi.
22. **Malayalam danda.** The old Malayalam layout replaced the danda key with the au length mark ൌ; ours keeps that.

## Shell-stage items

23. **Malayalam എ wheel angle.** The 12-element എ key puts the vowels on the right half and their signs mirrored on the left when its wheel starts at 15°. That `start_angle` is shell data now: the shell's geometry file must send it with `SetWheel` as a per-key override for `എ`.
24. **Latin shifted IDs.** The shifted Latin screen is still written by hand, so its capitals have their own IDs (`Q`, not `q`) and need their own places in the geometry file. The case transform of milestone 5e will generate it from `main`, keeping the base IDs.
25. **Shared punctuation IDs.** On the Indic main screens, `.`, `,` and `"` are key tables named `stop`, `comma` and `dquote`, because the symbols screens have literal `.`, `,` and `"` keys at other places; two keys with the same ID would be drawn at one place.

## Names for native-speaker review

Keys whose text is clear are named by that text. These names were chosen for screens and the keys that open them (spec §3.1); each needs checking:

| Layout | Nukta | Trakar (consonant + ्र) | Rafar (र् + consonant) | Symbols | Other |
|---|---|---|---|---|---|
| Devanagari | नुक्ता | रकार | रफार | चिन्हे | eyelash-ra screen and key: ऱ्य |
| Gujarati | નુક્તો | રકાર | રેફ | ચિહ્નો | |
| Bangla | নুক্তা | র-ফলা | রেফ | চিহ্ন | |
| Asomiya | নুক্তা | ৰ-ফলা | ৰেফ | চিহ্ন | |
| Odia | ନୁକ୍ତା | ର-ଫଳା | ରେଫ | ଚିହ୍ନ | |
| Kannada | – | ರ-ಒತ್ತು | ರೇಫ | ಚಿಹ್ನೆಗಳು | |
| Telugu | – | ర-వత్తు | రేఫ | గుర్తులు | |
| Punjabi | – | – | – | ਚਿੰਨ੍ਹ | |
| Malayalam | – | – | – | ചിഹ്നങ്ങൾ | chillu screen and key: ചില്ല് (from the spec) |


## Data the user adds

- **Latin word list** for swipe typing: `en-words.txt` next to `layouts/latin.toml`, format `plain` (one word per line), as named in the layout's `word_sources`. The old app used a SCOWL list (`assets/dictionaries/en_words.txt`, see its licence file).
- **Latin variants list**, if variant pages are wanted (item 7): the old `assets/latin/variants.txt` was generated from Unicode data by `planning-files/build_latin_extensions_mapping.py`.
