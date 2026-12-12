# core/src/conversion.rs

Conversion engines (spec §3.1e): what turns a typed reading (such as pinyin) into candidates (such as Chinese characters). The engine module decides when a reading is being typed; this file only answers "which candidates for this reading?".

## Converter and converter (L1–L19)
The one interface every engine sits behind: add a source, and list candidates for a reading. A trait is Rust's word for such an interface; `Box<dyn Converter>` holds any engine that implements it, so engines such as Rime could be added later without changing the engine module. `converter` makes the engine a layout names; today that is always the built-in table.

## Table (L21–L24)
Reading → candidate → frequency, all sorted, so readings that start alike sit next to each other.

## add_source (L27–L67)
Reads a TSV source: up to 64 MiB, UTF-8, an optional byte-order mark skipped, `#` comments and blank lines ignored. Every other line needs exactly a reading, a candidate and a whole-number frequency, else the whole source is rejected with `conversion-source-syntax` and its line number. Texts are normalized to NFC; a candidate listed twice gets the sum of its frequencies.

## candidates (L69–L96)
First the candidates of exactly this reading, most frequent first; then candidates of longer readings that start with it (typing ni also offers 你好 from nihao), again by frequency. A candidate is listed once, and the list stops at the limit.
