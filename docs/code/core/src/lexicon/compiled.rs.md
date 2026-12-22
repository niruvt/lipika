# core/src/lexicon/compiled.rs

The compiled lexicon cache: all lexicons in one compact binary file, so the shell need not read the word lists again at every start.

## MAGIC and VERSION (L8–L9)
The file starts with `SCLX` and the format version, now 2 (I1 added the ending classes).

## compile (L11–L51)
Writes the number of lexicons, then for each: its layout ID, its words with frequencies, the classes each word names, the raw Hunspell flags of each word, the flag mode, every class (name, attached and open as two bits, its rules) and the n-grams. Numbers are written as variable-length integers.

## load (L53–L73)
Checks the magic and the version (a different version is reported, so the shell rebuilds the cache), reads the lexicons and rejects the file if anything is left over or malformed.

## put_number, put_text, flag_code, put_list, put_rule, put_entries (L75–L141)
Writers: a number seven bits per byte, a text as its length and bytes, the flag mode as 0–2, a list of texts, a rule (strip, add, condition kind and data, tail kind and data, weight, prefix flag), and a map of entries with frequencies.

## Reader (L143–L282)
Reads the same structure back with bounds checks: every count is limited by the entry limit, every text must be UTF-8, unknown kinds fail. `rule` rebuilds a rule, `list` a list of texts, `lexicons` a whole file.
