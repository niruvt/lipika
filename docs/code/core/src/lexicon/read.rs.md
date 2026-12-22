# core/src/lexicon/read.rs

The v1 word-source readers of spec §9.1. Each turns the bytes of one source into `(entry, frequency)` pairs; the format is always given by the caller.

## Constants (L1–L15)
The two bytes that start every gzip file, the separators a frequency list may use (tab, comma, space, tried in that order), and `Pairs`, a short name for a list of pairs.

## unpack, read_source, read_entries (L18–L67)
`unpack` checks the 64 MiB limit, unpacks gzip if the bytes start with the gzip signature (so any format may be compressed without saying so), requires UTF-8 and skips a byte-order mark; the emoji data uses it too. `read_source` then runs the format's reader, and every entry is normalized to NFC; empty entries are dropped. `Cow` lets uncompressed bytes be used in place, without a copy. `read_entries` returns each entry with its class text: the Hunspell flags of a `.dic` line or the third column of a `freq` line, empty otherwise; `read_source` drops that text.

## too_large, gunzip, syntax (L69–L95)
`gunzip` decompresses with `flate2` (pure Rust). It reads at most one byte past the limit, so a small file that unpacks to gigabytes is stopped early. Several gzip members one after another are read as one. Damaged data gives `word-source-gzip`. `syntax` builds `word-source-syntax` with the format and the line number; readers stop at the first bad line.

## plain (L97–L109)
One entry per line, blank lines skipped. The list has no counts, so its order is used: the first of n entries gets frequency n, the last gets 1 (user decision).

## freq (L112–L139)
An entry and a count per line, split at the last tab, comma or space, trying them in that order and taking the first split whose last part is a number, so multi-word entries keep their spaces and an entry may contain a comma ("১,০০০ 19"). Lines starting with `#` are comments. If the first line has no number at its end it is taken as a header (`word<TAB>count`) and skipped; a later line like that is an error. A line with exactly three tab-separated fields whose middle one is a number is word, frequency and class names.

## hunspell and stem (L142–L170)
A Hunspell `.dic` file: the first line, the entry count, is skipped; each line's first field is the stem, cut at its first `/` (affix flags follow), with `\/` standing for a literal slash. Morphological fields after whitespace are ignored. Every stem gets frequency 1; affix expansion is v2. The flags after an unescaped `/` are kept, not thrown away.

## aosp (L172–L189)
The AOSP/LatinIME combined text format: lines starting `word=` hold comma-separated `key=value` fields, of which `word` and `f` (frequency) are used. The header line and indented `shortcut=` lines are skipped. A word line without a usable `f` is an error.

## wordnet and is_offset (L191–L221)
Princeton-style WordNet files. Lines starting with a space are the licence header. A line starting with an eight-digit offset is a `data.*` line: its fourth field is the word count in hexadecimal, followed by word/lex-id pairs. Any other line is an `index.*` line whose first field is the lemma. An adjective marker such as `(a)` is cut off, multi-word lemmas (`ice_cream`) are split into their words, and every word gets frequency 1, so a word listed several times counts several times.

## corpus (L223–L229)
Raw text: split into words with the Unicode word segmenter (with ICU4X's LSTM models, so Thai, Lao, Khmer and Burmese split although they have no spaces), and each word counted. Punctuation and spaces are not words.

## ngram (L231–L248)
`w1 w2<TAB>count` per line, at least two words; the words are joined with single spaces. Anything else is an error.
