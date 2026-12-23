# scripts/naist-dict.py

Turns the MeCab edition of NAIST-jdic into the two `lattice` sources of the Japanese pack (milestone J1): `python3 -I scripts/naist-dict.py <mecab-naist-jdic folder> packs/japanese/imported`. It prints how many words and how large a cost table it wrote.

## Constants and hiragana (L1–L19)
The parts of speech that count as functional words: particles and auxiliaries, and any word whose sub-type is a suffix or a dependent word. `hiragana` turns a katakana reading into hiragana (keeping ー), or gives nothing if the reading holds anything else, such as Latin letters or symbols.

## write (L22–L24)
Writes gzip-compressed UTF-8 with a fixed time stamp, so the same input always gives the same file.

## main (L27–L52)
Reads `naist-jdic.csv` in its EUC-JP encoding. For every entry it keeps the reading (field 12, made hiragana), the written form, the connection id (NAIST-jdic uses one id for both sides), the word cost and whether it is functional, dropping entries without a usable reading and exact repeats. The words are written sorted by reading and cost after a `# lipika-lattice 1` header. Then it reads `matrix.def` (its size, then one `left right cost` line per pair) and writes the full table, one line of costs per left id, after a `# lipika-matrix <rows> <cols>` header.

## Entry point (L55–L58)
Checks for exactly two arguments.
