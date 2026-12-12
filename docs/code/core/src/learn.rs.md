# core/src/learn.rs

The learning store of spec §9.4: what the keyboard learns from the user's typing, kept only in encrypted form outside the engine.

## Constants and types (L1–L37)
The key is 32 bytes; a saved blob starts with `SCUD` and a two-byte version (1), then a 24-byte nonce and the encrypted store. `Key` wraps the key so its memory is overwritten when it is dropped (`zeroize`). Every entry keeps a count and the last day it was used. The store has words, suffix records (stem and suffix), bigrams and recent emojis.

## Learning and reading (L39–L117)
`learn_word`, `learn_suffix` and `learn_bigram` count one more use, keep the latest day and then prune. `use_recent` moves an emoji to the front of the recents (at most 32). Lookups give a word's or a stem+suffix's count, learned completions of a prefix, and learned words that followed a given word, most used first.

## export (L119–L140)
The TSV export of spec §5.4, one line per entry: `word`, `suffix` or `bigram`, the texts, the count and the day; then `recent` lines.

## encode and decode (L142–L184)
The store as bytes before encryption: variable-length numbers and texts, as in the compiled lexicon. `decode` refuses counts above the limits and trailing bytes, so damaged data can never be half-loaded. The plain bytes are wiped from memory after use.

## seal and open (L187–L234)
`seal` takes a fresh random 24-byte nonce from the operating system (`getrandom`, the one allowed exception to the core's no-I/O rule) and encrypts the store with XChaCha20-Poly1305; the header is authenticated too, so it cannot be changed unnoticed. `open` accepts an empty blob as an empty store, checks the size limit, the signature and the version (`user-data-invalid`), and decrypts; a wrong key or any changed byte fails authentication (`user-data-decrypt`).

## bump, score, prune (L236–L258)
When a table grows past its limit (50k words, 5k suffix records, 100k bigrams, spec §11), the entries with the lowest score go: the count, weighted down as the last use grows older (halved after 30 days, a third after 60, and so on). Ties go alphabetically, so pruning never depends on order of arrival.

## put, put_text, put_usage, Reader (L260–L319)
Writing and reading the numbers, texts and usage records of `encode` and `decode`.
