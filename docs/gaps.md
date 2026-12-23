# Gap report (milestone 5d)

What the old project (`niruvt/swarachakra`) does that our model cannot express, or expresses awkwardly, plus linguistic doubts found while designing the real layouts. Nothing here was worked around; each item waits for a decision.

## Model gaps

1. ~~`drop` removes more than the old pages did.~~ Closed by the user: the vowels and punctuation on the old nukta page were a bug; our generated screens with `drop` show only the forms they make plus the function keys, as intended.
2. ~~Bare nukta in Bangla and Asomiya.~~ Solved: generated screens can `add` keys, and every nukta screen that had a bare nukta in the old project (Devanagari, Gujarati, Bangla, Asomiya) adds it with `add = ["@…"]`.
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

12. **Code 38 is not on the grid.** Resolved (5d follow-up 3): ৎ is a main-screen key in Bangla and Asomiya, ୟ in Odia, ੍ਹ is on Punjabi's ੍ array. प्र and પ્ર are not added: the trakar screen types them.
13. **Currency ring.** The old `$` ring lists 11 currencies on a 10-arc wheel, so ฿ was never reachable. Our ring keeps the ten reachable ones.

## Linguistic doubts

14. **Repha and trakar outside Devanagari.** Trakar and rafar are generated as ra + virama + consonant and consonant + virama + ra in every script that had them (Bangla, Asomiya, Odia, Kannada, Telugu, Gujarati). The old code ported this structurally and marked it unverified; it needs native-speaker checking, especially Kannada and Telugu, where the old code shows the forms with sample labels.
15. **Trakar on ra itself.** The old pages also produced र्र and ligature + ्र (क्ष्र). Following the spec's example, our trakar and rafar screens leave ra unchanged (`$consonants + $conjuncts - $ra`).
16. **Asomiya ra in conjuncts.** The old Asomiya table writes শ্র and ত্র with Bengali র (U+09B0) but uses Assamese ৰ (U+09F0) for trakar and rafar. Our layout uses ৰ throughout.
17. **Bangla va.** The old table has ব at both the ba and the va place. Key IDs must be unique on a screen, so Bangla has one ব key; a shell may draw the same key definition twice (user decision).
18. **Gujarati ZHA.** The old nukta page maps ja to ૹ (U+0AF9, GUJARATI LETTER ZHA). ZHA is an independent letter, not ja + nukta; whether it belongs on the nukta screen needs checking.
19. **Odia ଶ୍ରୀ.** The old ଶ୍ରୀ key had the matra ring, which would append a second vowel sign. Our key has no ring.
20. **Kannada and Telugu nukta.** Both scripts have a nukta sign (U+0CBC, U+0C3C) for loanwords; the old layouts offered none. Kannada's ಼ is now element 8 of the ೆ array (5d follow-up 3); Telugu's U+0C3C is still absent.
21. **Punjabi virama.** Gurmukhi has no halant on the ring (slot 0 is addak); the bare virama is only on the rare-signs ring, as in the old layout. No halant preview is defined for Punjabi.
22. **Malayalam danda.** The old Malayalam layout replaced the danda key with the au length mark ൌ; ours keeps that.

26. **Odia ୟ and ଵ need an Odia speaker's review.** ୟ is a main-screen key; ଵ is typed through the nukta screen, which maps ୱ to ଵ (5d follow-up 3).
27. **Punjabi ੴ, ੳ, ੲ, ੍ਹ need a Punjabi speaker's review.** ੴ is element 1 of the । array; ੳ, ੲ and ੍ਹ are elements 3–5 of the ੍ array (5d follow-up 3).

28. **Hive slots for new keys.** The old grid has no place for code 38, so the hive generator put the new keys in the first free slot: Bangla ৎ in slot 29 (the second ব of the old layout), Asomiya ৎ in slot 122 (ॉ's place), Odia ୟ in slot 49 (ॅ's place). Review on a phone (A1).

29. **Dictionaries still missing.** No GPLv3-compatible word list was found for Marathi, Kannada, Odia and Punjabi (see `packs/README.md`); Devanagari uses Hindi's list.

## Shell-stage items

23. **Malayalam എ wheel angle.** The 12-element എ key puts the vowels on the right half and their signs mirrored on the left when its wheel starts at 15°. That `start_angle` is shell data now: the shell's geometry file must send it with `SetWheel` as a per-key override for `എ`.
24. **Latin shifted screen.** Resolved in 5e: the shifted screen is generated from `main` with `transform = "uppercase"`, so each capital records its lower-case source.
25. ~~Shared punctuation IDs.~~ Obsolete: key IDs never decide placement (spec §3.1), so `.`, `,` and `"` are literal IDs again on every screen.

30. **Settings screens without Material Components (A2).** Swarachakra's settings use the Material Components library (Material 3 buttons, toolbar, text fields). lipika recreates the look with Android's built-in widgets (rounded cards, pill buttons, switches, the built-in Material theme), because the library is a dependency not named in the spec. Adding it (Apache-2.0) would need the user's approval.
31. **Dictionaries on the phone (A2 item 6).** The core loads every bundled dictionary (test `the_bundled_dictionaries_load_into_their_layouts`), so the loss is in the app. The likely cause is the packaging of `.gz` assets; the app now packs them uncompressed, also looks for a file without its `.gz` ending, and logs any word source it cannot find. To be confirmed on a device.
32. **Chakra radius (A2 item 8).** Chakra already used Swarachakra's outer radius (0.35 of the smaller screen side on phones, 0.25 on tablets). It looked bigger because every chakra was moved to the keyboard centre and covered the keyboard; now it opens at the key over the app, with Swarachakra's inner circle and label proportions. To be checked on a device.

33. **Marathi ending classes (I1).** `layouts/marathi.toml` has three hand-written, `applies_to_all` classes for common Marathi noun endings (ला, ने, चा/ची/चे, त, तून, वर, साठी, शी, कडे, पासून): after a consonant the oblique adds ा (घराला), a final ा becomes ्या (मुलग्याला), after ी ू े ै ो ौ nothing changes (गाडीला). Known gaps for review: feminine consonant nouns (वेळेला), ी-nouns with oblique ्या (पाण्याला), plural obliques (Hindi has its own layout since the split, so these endings no longer follow Hindi words.) The Marathi dictionary's own affix rules (Shantanu Oak's `mr-hunspell.aff`) apply alongside them.
34. **Hindi affix rules (I1).** Resolved: `words/hi-hunspell.aff` is LibreOffice's `hi_IN.aff`, from the same package as the Hindi dictionary, so its flags now give ending classes.
35. **Marathi dictionary rights (I1).** `words/mr-hunspell.dic.gz` and `mr-hunspell.aff` are Shantanu Oak's Marathi dictionary (`shantanuo/marathi_spell_check`, GPL-3.0 as published there). The user is contacting the author to confirm distribution rights; record the answer here.

36. **Japanese ligatures not in Unicode (L1).** Kashiko, sama and mairasesōrō are not encoded (they are written with hentaigana or kanji sequences), and hiragana koto and katakana yori are only proposals. The 合略 key (`ゟ`) has the encoded ones only: ゟ ヿ 〼 𪜈 𬼀 𬼂 𬻿.
37. **Japanese kanji conversion (L1).** Resolved: `words/ja-skk-jisyo-l.txt.gz` is SKK-JISYO.L (GPL-2.0-or-later), fetched with the user's approval and converted by `scripts/skk-dict.py`; the layout declares one okurigana class per SKK letter. Open: punctuation typed during a reading becomes part of the reading (、 does not end it), and the core parses the whole dictionary when the keyboard starts (about 1.4 MB compressed, 147,000 entries), which may delay the first keystrokes on slow phones; to be checked on a device.
38. **Korean typing model (L1, open).** The milestone asked for conjoining initials with `append` vowel arrays. Since a bare tap was to type the compatibility jamo (ㄱ, as in ㅋㅋ), and compatibility jamo do not compose with conjoining vowels, each initial key instead types ㄱ on a tap and a precomposed syllable from a `replace` array on a swipe (가 갸 거 …). Finals (받침 screen) are conjoining jamo that compose with the syllable before them (가 + ᆨ → 각). The user decides after trying it what a bare initial should type. The final keys show the conjoining jamo as labels, which some fonts draw poorly; a label field separate from the typed text would fix this.
39. **Returning from chained screens (L1).** A screen remembers only the screen it was opened from. After 濁点 → 拗音濁 → ぎゃ, the keyboard returns to the 濁点 screen, not to the main screen; a deeper return rule may be wanted.
40. **Japanese and Korean on Android (L1).** Both layouts are in `layouts/keyboards.toml`, placed by hand on a compact grid (the hive's first three key rows, the symbols row and the space row) with symbols screens on the hive's symbols grid, and the shell sends `share_empty` for や and the 拗音 letters. Not verified on a device: key positions, wheel slices, the candidate bar and the screen switches.

## Names for native-speaker review

Keys whose text is clear are named by that text. Screens and the keys that open them have native names only where a native speaker confirmed them (Devanagari, Asomiya, Bangla, Gujarati, Malayalam); Odia, Kannada, Telugu and Punjabi use English names (`nukta`, `trakar`, `rafar`, `symbols`) until confirmed:

| Layout | Nukta | Trakar (consonant + ्र) | Rafar (र् + consonant) | Symbols | Other |
|---|---|---|---|---|---|
| Devanagari | नुक्ता | रकार | रफार | चिन्हे | eyelash-ra screen and key: ऱ्य |
| Gujarati | નુક્તો | રકાર | રેફ | ચિહ્નો | |
| Bangla | নুক্তা | র-ফলা | রেফ | চিহ্ন | |
| Asomiya | নুক্তা | ৰ-ফলা | ৰেফ | চিহ্ন | |
| Odia | nukta | trakar | rafar | symbols | (English until confirmed) |
| Kannada | – | trakar | rafar | symbols | (English until confirmed) |
| Telugu | – | trakar | rafar | symbols | (English until confirmed) |
| Punjabi | – | – | – | symbols | (English until confirmed) |
| Malayalam | – | – | – | ചിഹ്നങ്ങൾ | chillu screen and key: ചില്ല് (from the spec) |


## Data the user adds

- **Latin word list** for swipe typing: `en-words.txt` next to `layouts/latin.toml`, format `plain` (one word per line), as named in the layout's `word_sources`. The old app used a SCOWL list (`assets/dictionaries/en_words.txt`, see its licence file).
- **Latin variants list**, if variant pages are wanted (item 7): the old `assets/latin/variants.txt` was generated from Unicode data by `planning-files/build_latin_extensions_mapping.py`.
- **Spoken names** (exception, approved by the user in 5e): `speech/und.tsv` is generated by Claude with `scripts/speech-names.py` from Unicode 17.0.0 `UnicodeData.txt` and `DerivedCoreProperties.txt`. CLDR 49 annotations for the layout languages were checked and hold no marks or invisible characters, so no per-locale file is needed under the current fallback rule.

