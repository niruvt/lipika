# core/src/lexicon/mod.rs

The lexicon of one layout (spec §9.1): the words, suffixes and n-grams that suggestions and swipe decoding (later milestones) will search. Each comes with a frequency. The engine keeps one lexicon per layout.

## Modules and exports (L1–L13)
`read` turns the bytes of a word source into `(entry, frequency)` pairs, and `compiled` writes and reads the startup cache. Both are re-exported so shells and tests can use them directly.

## Lexicon (L15–L20)
Three sorted maps: word → frequency, suffix → frequency, and word sequence → frequency for n-grams. A sorted map (Rust's `BTreeMap`) keeps entries in alphabetical order, so all words starting with a prefix sit next to each other.

## add (L23–L47)
Adds one word source. The bytes are read first, so a source with an error changes nothing. Then the layout's typable characters are worked out, and each entry is kept only if the layout can type every character in it (§9.1). Words and suffixes go into their maps. For n-grams, each entry is split at spaces into its words; it is kept only if it has at least two words and each of them can be typed. An entry already present gets the new frequency added on (user decision: sources are summed). The frequency stops at the largest number instead of overflowing.

## len, is_empty, frequency, suffix_frequency, ngram_frequency (L49–L68)
Lookups. The text asked for is normalized to NFC first, as the stored entries are, so a decomposed query finds a composed entry.

## complete (L70–L82)
Prefix search: every word starting with the prefix, most frequent first, alphabetical among equal frequencies, cut to `limit`. Because the map is sorted, the search starts at the prefix and stops at the first word that no longer starts with it, so it never walks the whole lexicon.

## words, suffixes, ngrams (L84–L94)
Read-only walks over the three maps in alphabetical order, for inspection and tests.

## merge and prune (L97–L115)
`merge` adds kept pairs into a map, summing frequencies. `prune` enforces the 500k-entry limit (§11): if a map grew past it, entries are ranked by frequency and only the most frequent are kept; ties go alphabetically, so the result never depends on reading order.

## fits and typable (L117–L139)
`typable` collects every character a layout can produce: the text of every key on every screen (and the swipe screens), every array element, and the physical-keyboard map. Everything is decomposed (NFD) first, so a composed letter such as ৌ counts as typable when its parts are. `fits` says whether a decomposed entry uses only those characters.
