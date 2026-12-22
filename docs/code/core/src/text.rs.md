# core/src/text.rs

Text utilities (spec §6): NFC normalization and the backspace modes. The core decides *what* to delete before the cursor and returns it, so shells never count characters themselves. Every Unicode rule used here comes from ICU4X, which tracks the latest Unicode version.

## Imports (L1–L18)
`CaseMapper` and `TitlecaseOptions` (ICU4X `icu_casemap`) do Unicode full case mapping; the `langid!` macro writes the undetermined language `und` they work in, checked when the code is compiled. `ComposingNormalizerBorrowed` performs NFC and `DecomposingNormalizerBorrowed` NFD. `IndicSyllabicCategory`, shortened here to `Insc`, is the Unicode property that classifies characters of Indic scripts (consonant, virama, joiner, …). `Script` tells which script a character belongs to and `DefaultIgnorableCodePoint` whether it is invisible. `CodePointMapData` and `CodePointSetData` look property values up. `GeneralCategory` tells whether a code point is assigned and whether it is a mark. The two segmenters find grapheme cluster and word boundaries. All ICU4X data is compiled into the library, so no data files are read.

## VERSION_PROBES and unicode_version (L20–L36)
The core exposes the Unicode version its behaviour follows (spec §1.7). ICU4X has no public call that reports the version of its data, so the core asks the data itself. Each probe is a code point first assigned in one Unicode version: Jurchen U+18E00 (18.0), Beria Erfe U+16EA0 (17.0), Todhri U+105C0 (16.0), an ideographic description character U+2FFC (15.1) and Kawi U+11F00 (15.0). The newest probe that ICU4X knows as an assigned character gives the version. Data older than all probes reports 14.0, meaning "14.0 or older". When a new Unicode version comes out, one line with a character from it is added to the top of the list.

## conjuncts_cluster (L38–L63)
Answers, from Unicode alone, whether the grapheme rules keep a script's conjuncts together (spec §6.1). It collects every virama and every consonant (by Indic_Syllabic_Category) in the texts it is given, a layout's keys and rings. For each virama it picks a consonant of the same script (by the Script property) and builds consonant + virama + consonant, such as क्क. If the grapheme segmenter splits that sample, the script's conjuncts do not cluster and the answer is no. A script with no virama has nothing to split, so the answer is yes: Latin, Arabic and Devanagari all get yes, Kannada gets no. Nothing about any script is written in the code, so a future Unicode version that extends the conjunct rule changes the answer by itself.

## backspace_modes (L65–L80)
The modes a layout offers, default first. With clustering conjuncts: `grapheme` (default), `code_point`, `word`, `akshara`, `peel`, `last_input`. Without: `akshara` takes the default place and `grapheme` is missing, because it would split a conjunct.

## nfc (L82–L86)
Converts any text to Normalization Form C. Layout text, and later everything the keyboard commits, goes through here, so text typed in another normalization form ends up identical to its NFC form. Some characters have no composed form in NFC: for example, Devanagari क़ (U+0958) becomes क + nukta, as Unicode requires.

## nfd, current_word, is_wordish and words (L88–L139)
`nfd` decomposes text (NFD), used to compare what a layout can type with dictionary entries character by character. `current_word` gives the word the text ends in, or nothing if it ends in a space or punctuation, for suggestions. A segment counts as a word if it contains a letter, a mark or a number (`is_wordish`, by General_Category); the segmenter's own "word-like" flag was not reliable for Devanagari words with vowel signs. `words` lists the word segments of a text (letters or numbers, not spaces or punctuation), for counting words in a corpus. All three of `current_word`, `words` and `last_word` use ICU4X\'s word segmenter with LSTM models, which also split Thai, Lao, Khmer and Burmese, written without spaces, into words (spec §6). Chinese and Japanese are not split, because that would need the dictionary §6 keeps disabled.

## delete_before (L141–L172)
The entry point. It receives the text before the cursor and the backspace mode, and returns the end piece of that text to delete. In Rust that piece is a *slice*: a view into the original text, not a copy. Empty text deletes nothing. Each mode finds the byte position where the deletion starts. `last_input` belongs to the engine, which remembers what the last keystroke typed (milestone 5). Here it falls back to `grapheme`; the engine never asks for that, because it handles `last_input` itself and falls back to the layout's default mode.

## attaches_to_previous, last_cluster, is_conjunct, is_standard, is_invisible, choice_units, last_unit (L174–L240)
Helpers for the choice on backspace (spec §6.3). `last_cluster` is where the last grapheme cluster starts. `is_conjunct` looks for a consonant, a virama (or invisible stacker), optional joiners and another consonant: two consonants joined into one cluster. `is_standard` says whether a cluster is one of the layout's standard conjuncts, possibly followed by signs but by no further consonant. `is_invisible` names the characters that never end a unit: ZWNJ, ZWJ, the combining grapheme joiner and the variation selectors. `choice_units` cuts a cluster into the steps of the choice list: at each place the longest standard conjunct that starts there is one unit, otherwise one code point; invisible characters that follow join the unit. `last_unit` is where the last code point starts, moved back over invisible characters so they leave together with the character before them. `attaches_to_previous` says whether a text begins with a combining mark or with closing punctuation (line-break CL, CP, EX, IS, or QU with final-punctuation category), which must join the previous word.

## first_cluster and cluster_count (L242–L249)
`first_cluster` is the text's first grapheme cluster, the default short name of a layout: Unicode's segmentation keeps a consonant with its signs, and an Indic conjunct together, so हिन्दी gives हि and മലയാളം gives മ. `cluster_count` counts the clusters, for the short name's limit.

## grapheme_boundaries and last_grapheme (L251–L259)
ICU4X lists every grapheme cluster boundary, including the start and end of the text. The deletion starts at the second-to-last boundary, so exactly the last user-perceived character goes. Under the latest UAX #29, that includes the conjunct rule: in स्कूल the cluster स्कू (consonant, virama, consonant, vowel sign) is one grapheme.

## last_code_point (L261–L263)
The start of the last code point, the smallest unit of Unicode text.

## last_word (L265–L281)
Walks the UAX #29 word boundaries. ICU4X labels each segment as word-like (letters or numbers) or not (spaces, punctuation). The deletion starts at the last word-like segment, so the trailing spaces after a word go with it. Text that has no word at all loses its last segment. The segmenter is the LSTM one described under `words`, so a Thai sentence loses only its last word.

## last_akshara and joins_across (L283–L304)
An akshara is an orthographic syllable: consonants joined by viramas, plus their signs. The function starts from the grapheme boundaries and walks back from the end. It skips every boundary that lies inside a syllable, and the deletion starts at the first one that does not. A boundary is inside a syllable when the character before it is a virama or invisible stacker (optionally followed by a zero width joiner) and the character after it is a consonant. All of this is read from the Indic_Syllabic_Category property. For scripts the conjunct rule already covers, such as Devanagari, grapheme clusters never split there, so `akshara` behaves exactly like `grapheme`. For scripts outside it, such as Kannada, it joins what the grapheme rule leaves apart: in ಲಕ್ಷ್ಮಿ, `grapheme` deletes ಮಿ while `akshara` deletes ಕ್ಷ್ಮಿ.

## peel, is_dangling, is_stacker, insc (L306–L329)
`peel` removes one code point, then keeps removing while the remaining text would end in a virama, an invisible stacker, a zero width joiner or a zero width non-joiner. That way the text never ends in a half-built conjunct: स्क becomes स, not स्. The small helpers classify a character through its Indic_Syllabic_Category.

## CaseTransform and case_transform (L331–L361)
The case transform of generated screens (spec §3.1d): upper case, lower case or title case, with Unicode full case mapping, so ß becomes SS and ﬁ becomes FI, and title case gives ǅ for ǆ. The mapping uses the undetermined language, Unicode's default, and the result is normalized to NFC. Text without case, such as digits and Indic letters, comes back unchanged.

## is_mark and starts_with_mark (L363–L374)
A mark is a character of General_Category Mn, Mc or Me (non-spacing, spacing or enclosing). A label that starts with one is flagged, so shells draw it on a dotted circle ◌, as in ◌ि.

## unpronounceable (L376–L379)
Text a screen reader's voice cannot say by itself: non-empty and made only of marks and invisible characters (Default_Ignorable_Code_Point, such as ZWJ and ZWNJ). Only such text falls back to annotations and character names (spec §3.1d).
