# core/src/limits.rs

## Size limits (L1–L5)
Three constants from spec §11: a layout file may be at most 1 MiB, a settings file at most 64 KiB, and a translation catalog at most 1 MiB per locale. The core cannot trust its input, so it checks these sizes first, before reading the bytes at all. That puts a fixed cap on how much memory and time one file can cost.
