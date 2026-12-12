# core/src/limits.rs

## Size limits (L1–L17)
Nine constants from spec §11: a layout file may be at most 1 MiB, a settings file at most 64 KiB, the master file at most 64 KiB (it only lists file names, so this is generous), a translation catalog at most 1 MiB per locale, a spoken-name source at most 8 MiB (Unicode's character names for every assigned character fit), one word source at most 64 MiB (also after gzip decompression), a merged lexicon at most 500k entries per kind, a shell configuration file at most 1 MiB, and the text before the cursor that the shell reports is used up to its last 256 characters. The core cannot trust its input, so it checks these sizes first, before reading the bytes at all. That puts a fixed cap on how much memory and time one file can cost.
