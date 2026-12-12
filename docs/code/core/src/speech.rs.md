# core/src/speech.rs

Spoken-name data for screen readers (spec §3.1d, §5.4). The core never reads files: the shell passes the data in as bytes, one TSV per locale, which the user converts once from CLDR annotations and Unicode's character names.

## Imports and UNICODE_NAMES_LOCALE (L1–L9)
The locale parser, the size limit, the message types and NFC. Unicode character names are loaded under the locale `und` (undetermined), so they are looked up after every real locale.

## parse_speech_source (L11–L52)
Reads one source. The locale must parse as a language tag, the bytes may be at most 8 MiB and must be UTF-8 (a leading byte-order mark is skipped). Each line is an output, a tab and its name; empty lines and lines starting with `#` are skipped. The output is normalized to NFC and the name trimmed. Every malformed line is reported with its number; any error rejects the whole source.

## locale_chain (L54–L65)
The locales to look names up in, from the user's UI locales: each tag, then its language alone (`mr-IN`, then `mr`), each once.
