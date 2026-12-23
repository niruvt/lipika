# core/src/lattice.rs

The `lattice` conversion engine (spec §3.1e, milestone J1): turns a whole typed reading such as きょうはいいてんきです into 今日はいい天気です, cut into segments the user can adjust. It works like a small morphological analyser in the MeCab style, but reads the input as kana rather than as written text.

## Imports and constants (L1–L18)
The two source headers; the longest word looked up (32 characters); fixed costs for words that come from an SKK table (7000, as a common noun) and for a kana no dictionary word covers (20,000, so it is used only when nothing else fits); how much a learned choice lowers a word's cost (4000 per use, at most five uses counted); NAIST-jdic's connection id for a common noun (1358) and for the start and end of a sentence (0); and the most candidates a segment offers.

## Word, Node, Step and Lattice (L20–L50)
A dictionary word is stored compactly: where its reading and its written form sit in two long shared strings, its connection id, its cost and whether it is functional (a particle, auxiliary, suffix or dependent word, which attaches to the word before it). This keeps NAIST-jdic's 480,000 words in about 15 MB instead of several times that. A `Node` is a word placed at a span of the reading (counted in characters). `Step` is one entry of the best-path table: total cost, the entry it came from, and the node. The `Lattice` holds the words sorted by reading, the connection-cost table (rows: the id of the word on the left, columns: the id of the word on the right), and an inner SKK/`table` converter for extra words.

## with_classes, add_words, add_matrix (L52–L137)
`with_classes` passes the layout's okurigana classes to the inner table. `add_words` reads a `chakra-lattice` file: each line is reading, written form, connection id, cost and `c` or `f`; any malformed line is rejected with its line number. Afterwards all words are sorted by reading (cheapest first), so a reading's words lie together. `add_matrix` reads a `chakra-matrix` file: its size from the header, then one line of costs per row, every line exactly as long as the header says.

## lookup and connect (L139–L156)
`lookup` finds all words with exactly a given reading by two binary searches over the sorted list. `connect` gives the cost of one word following another, or nothing extra for ids outside the table (as with no table at all).

## nodes (L158–L211)
Builds the lattice: for every character position, every dictionary word whose reading starts there (up to 32 characters, never crossing a boundary the user fixed), with its cost lowered by learned use; then every SKK word for the same span that is not already there, at the SKK cost; and, where no one-character word starts, the kana itself as an unknown word, so a path always exists.

## best_path (L213–L253)
The Viterbi search: walking left to right, each node's best total is the cheapest of the nodes ending where it starts, plus their connection cost and its own cost; the sentence start and end connect with id 0. Following the back links from the cheapest end gives the best sequence of words.

## alternatives (L255–L281)
Other candidates for a segment: every dictionary word for the segment's head (its content word), cheapest first (learned ones favoured), followed by the segment's functional tail as the best path wrote it; SKK candidates for the head, with the tail; any dictionary word for the whole segment reading; and the reading itself in hiragana and in katakana.

## Converter for Lattice (L283–L384)
`add_source` recognises the source by its first line: lattice words, the cost table, or else an SKK or `table` file for the inner converter. `candidates` (used before space, to show what space will give) is the whole phrase as converted, then the inner table's candidates and the katakana form. `segmented` is true once a cost table is loaded. `segments` turns the user's fixed segment lengths into forced boundaries, finds the best path, and groups its words into segments: a new segment starts at each content word, except that inside the fixed part each fixed span stays one segment, and every forced boundary starts a new one. For each segment it lists the best text first, then the alternatives; any candidate the user chose before (by the learning store) moves to the front, most used first, and repeats are dropped.

## bonus, dedup, katakana and helpers (L386–L430)
`bonus` is the cost reduction for a learned (reading, text) pair. `dedup` drops empty and repeated candidates and cuts the list. `katakana` maps hiragana to katakana. `char_bounds` lists the byte offsets of the reading's characters; `offset` and `slice` handle the positions in the shared strings; `syntax` is the error for a malformed line.
