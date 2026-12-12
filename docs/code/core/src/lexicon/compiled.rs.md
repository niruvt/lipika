# core/src/lexicon/compiled.rs

The compiled lexicon (spec §5.4): all layouts' lexicons in one compact byte string, so a slow device can start without reading the word sources again.

## MAGIC and VERSION (L7–L8)
Every cache starts with the four bytes `SCLX` and a format version (1, written as four little-endian bytes). A cache of another version is refused, and the shell rebuilds it from the word sources.

## compile (L10–L28)
Writes the header, the number of lexicons, then for each layout its ID, its words, its suffixes and its n-grams. Maps are written in their sorted order, so the same lexicons always give the same bytes.

## load (L30–L50)
Checks the signature and the version (`lexicon-cache-version` names both versions), reads everything, and refuses trailing bytes. Any short, malformed or oversized part gives `lexicon-cache-invalid`; nothing is half-loaded.

## put_number, put_text, put_entries (L52–L75)
Numbers are written in a variable-length form: seven bits per byte, the high bit saying whether more bytes follow, so small numbers take one byte. A text is its byte length followed by its UTF-8 bytes; an entry list is its count followed by text-and-frequency pairs.

## Reader (L77–L149)
Reads the same forms back from a byte slice, keeping its position. Every step can fail and then gives nothing (Rust's `Option` and the `?` operator end the read at once). `take` never reads past the end, `number` refuses numbers longer than 64 bits, `count` refuses counts above the 500k-entry limit (so damaged data cannot ask for huge memory), and `text` requires valid UTF-8. `lexicons` puts the parts back together into `Lexicon` values.
