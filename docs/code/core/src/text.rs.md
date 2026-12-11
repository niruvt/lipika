# core/src/text.rs

Text utilities (spec §6): NFC normalization and the backspace modes. The core decides *what* to delete before the cursor and returns it, so shells never count characters themselves. Every Unicode rule used here comes from ICU4X, which tracks the latest Unicode version.

## Imports (L1–L12)
`ComposingNormalizerBorrowed` performs NFC. `IndicSyllabicCategory`, shortened here to `Insc`, is the Unicode property that classifies characters of Indic scripts (consonant, virama, joiner, …). `CodePointMapData` looks a character's property value up. `GeneralCategory` tells whether a code point is assigned at all. The two segmenters find grapheme cluster and word boundaries. All ICU4X data is compiled into the library, so no data files are read.

## VERSION_PROBES and unicode_version (L14–L30)
The core exposes the Unicode version its behaviour follows (spec §1.7). ICU4X has no public call that reports the version of its data, so the core asks the data itself. Each probe is a code point first assigned in one Unicode version: Jurchen U+18E00 (18.0), Beria Erfe U+16EA0 (17.0), Todhri U+105C0 (16.0), an ideographic description character U+2FFC (15.1) and Kawi U+11F00 (15.0). The newest probe that ICU4X knows as an assigned character gives the version. Data older than all probes reports 14.0, meaning "14.0 or older". When a new Unicode version comes out, one line with a character from it is added to the top of the list.

## nfc (L32–L36)
Converts any text to Normalization Form C. Layout text, and later everything the keyboard commits, goes through here, so text typed in another normalization form ends up identical to its NFC form. Some characters have no composed form in NFC: for example, Devanagari क़ (U+0958) becomes क + nukta, as Unicode requires.

## delete_before (L38–L50)
The entry point. It receives the text before the cursor and the backspace mode, and returns the end piece of that text to delete. In Rust that piece is a *slice*: a view into the original text, not a copy. Empty text deletes nothing. Each mode finds the byte position where the deletion starts. `last_input` belongs to the engine, which remembers what the last keystroke typed (milestone 5). Here it falls back to the default mode, `grapheme`, which is what the spec says happens when that memory is unavailable.

## grapheme_boundaries and last_grapheme (L52–L60)
ICU4X lists every grapheme cluster boundary, including the start and end of the text. The deletion starts at the second-to-last boundary, so exactly the last user-perceived character goes. Under the latest UAX #29, that includes the conjunct rule: in स्कूल the cluster स्कू (consonant, virama, consonant, vowel sign) is one grapheme.

## last_code_point (L62–L64)
The start of the last code point, the smallest unit of Unicode text.

## last_word (L66–L83)
Walks the UAX #29 word boundaries. ICU4X labels each segment as word-like (letters or numbers) or not (spaces, punctuation). The deletion starts at the last word-like segment, so the trailing spaces after a word go with it. Text that has no word at all loses its last segment. The segmenter is the one for non-complex scripts: plain UAX #29, without the dictionaries that Thai or Khmer would need.

## last_akshara and joins_across (L85–L106)
An akshara is an orthographic syllable: consonants joined by viramas, plus their signs. The function starts from the grapheme boundaries and walks back from the end. It skips every boundary that lies inside a syllable, and the deletion starts at the first one that does not. A boundary is inside a syllable when the character before it is a virama or invisible stacker (optionally followed by a zero width joiner) and the character after it is a consonant. All of this is read from the Indic_Syllabic_Category property. For scripts the conjunct rule already covers, such as Devanagari, grapheme clusters never split there, so `akshara` behaves exactly like `grapheme`. For scripts outside it, such as Kannada, it joins what the grapheme rule leaves apart: in ಲಕ್ಷ್ಮಿ, `grapheme` deletes ಮಿ while `akshara` deletes ಕ್ಷ್ಮಿ.

## peel, is_dangling, is_stacker, insc (L108–L131)
`peel` removes one code point, then keeps removing while the remaining text would end in a virama, an invisible stacker, a zero width joiner or a zero width non-joiner. That way the text never ends in a half-built conjunct: स्क becomes स, not स्. The small helpers classify a character through its Indic_Syllabic_Category.
