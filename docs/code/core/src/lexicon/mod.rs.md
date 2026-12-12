# core/src/lexicon/mod.rs

The lexicon of one layout (spec §9.1): the words, suffixes and n-grams that suggestions and swipe decoding (later milestones) will search. Each comes with a frequency. The engine keeps one lexicon per layout.

## Modules, exports and MAX_CONTEXT (L1–L15)
`read` turns the bytes of a word source into `(entry, frequency)` pairs (its unpacking is shared with the emoji data), and `compiled` writes and reads the startup cache. Both are re-exported so shells and tests can use them directly. `MAX_CONTEXT` is the most words of context a next-word lookup uses.

## Lexicon (L17–L22)
Three sorted maps: word → frequency, suffix → frequency, and word sequence → frequency for n-grams. A sorted map (Rust's `BTreeMap`) keeps entries in alphabetical order, so all words starting with a prefix sit next to each other.

## add (L25–L49)
Adds one word source. The bytes are read first, so a source with an error changes nothing. Then the layout's typable characters are worked out, and each entry is kept only if the layout can type every character in it (§9.1). Words and suffixes go into their maps. For n-grams, each entry is split at spaces into its words; it is kept only if it has at least two words and each of them can be typed. An entry already present gets the new frequency added on (user decision: sources are summed). The frequency stops at the largest number instead of overflowing.

## len, is_empty, frequency, suffix_frequency, ngram_frequency (L51–L70)
Lookups. The text asked for is normalized to NFC first, as the stored entries are, so a decomposed query finds a composed entry.

## complete (L72–L84)
Prefix search: every word starting with the prefix, most frequent first, alphabetical among equal frequencies, cut to `limit`. Because the map is sorted, the search starts at the prefix and stops at the first word that no longer starts with it, so it never walks the whole lexicon.

## starting_with (L86–L94)
Lists the words that begin with a prefix, with their frequencies, in alphabetical order. The words are kept sorted, so this jumps to the first word not smaller than the prefix and reads on while the words still start with it. The swipe decoder uses it to find candidates for each key near the start of a path.

## top_suffixes and next_words (L96–L123)
`top_suffixes` lists the most frequent suffixes. `next_words` predicts what follows the given words (user decision, M8): it first looks for n-grams that continue the last four words, then the last three, down to the last word alone, and fills the list in that order, so a longer, more specific match always comes before a shorter one. Within one length the most frequent come first, and a word already found is not repeated. The sorted n-gram map lets each lookup start right at the matching words.

## words, suffixes, ngrams (L125–L136)
Read-only walks over the three maps in alphabetical order, for inspection and tests.

## merge and prune (L138–L156)
`merge` adds kept pairs into a map, summing frequencies. `prune` enforces the 500k-entry limit (§11): if a map grew past it, entries are ranked by frequency and only the most frequent are kept; ties go alphabetically, so the result never depends on reading order.

## fits and typable (L158–L180)
`typable` collects every character a layout can produce: the text of every key on every screen (and the swipe screens), every array element, and the physical-keyboard map. Everything is decomposed (NFD) first, so a composed letter such as ৌ counts as typable when its parts are. `fits` says whether a decomposed entry uses only those characters.
