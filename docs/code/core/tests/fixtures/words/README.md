# core/tests/fixtures/words/

Tiny word sources, one per v1 format, read by `core/tests/m7.rs`. They are written for the tests and contain no third-party data; the WordNet files only imitate the layout of Princeton WordNet lines.

- `plain.txt`: four words, one with `ï` that the test layout cannot type.
- `freq.tsv`, `freq.csv`, `freq.txt`: frequency lists separated by tab (with a header line and a multi-word entry), comma and space.
- `hunspell.dic`: a count line, stems with affix flags, and an escaped slash.
- `aosp.combined`: a header, two word lines and a shortcut line.
- `index.noun`, `data.noun`: a licence-style header line, index lines with a multi-word lemma, and a data line listing two words.
- `corpus.txt`: a sentence with a repeated word and punctuation.
- `ngram.tsv`: two bigrams with counts.
