# Cargo.toml (workspace root)

## [workspace] (L1–L3)
Cargo is Rust's build tool and package manager, and a *crate* is one Rust library or program. This file turns the repository into a *workspace*, a group of crates that build together and share one `target/` output directory. There are two members: `core`, the keyboard logic, and `ffi`, which will later hold the C interface. Resolver "2" is the modern rule Cargo uses to pick dependency features.

## [workspace.package] (L5–L9)
Settings that every member crate inherits so they stay in step: version 0.1.0, Rust edition 2021 (the language revision the code is written against), the licence GPL-3.0-or-later, and `publish = false` so the crates are never uploaded to crates.io by accident.

## [workspace.dependencies] (L11–L28)
One place to name each external crate and its version. Member crates refer back here with `.workspace = true`, so a version change happens once. `toml` reads TOML text. `fluent-bundle` renders Project Fluent translation catalogs, and `unic-langid` parses locale tags such as `mr-IN` for it. The three `icu_*` crates are ICU4X, the Unicode Consortium's own libraries: `icu_normalizer` provides NFC, `icu_segmenter` finds grapheme and word boundaries, and `icu_properties` answers character property questions such as Indic_Syllabic_Category. Using ICU4X for all of this means one source and one Unicode version for every Unicode behaviour. The core crate is listed too, by path, so that `ffi` can depend on it. `icu_casemap` maps case for the `transform` of generated screens, `icu_locale` supplies CLDR exemplar characters for the coverage check, and `icu_locale_core` parses language tags; like the other ICU4X crates they are under the Unicode-3.0 licence, compatible with GPLv3. `flate2` (MIT or Apache-2.0, with its pure-Rust `miniz_oxide` backend) decompresses gzip word sources. `serde_json` is used by the ffi crate only, for the JSON parts of the C interface. `chacha20poly1305` (XChaCha20-Poly1305), `zeroize` and `getrandom` (all MIT or Apache-2.0) encrypt the learning store, wipe its key from memory and supply the random nonce (user decision, M9). `ed25519-dalek` checks Ed25519 signatures and `sha2` computes SHA-256 hashes, for language packs (P1; BSD-3-Clause and MIT/Apache-2.0).

## [profile.dev] (L30–L31)
The development profile, used by CI's builds and tests, keeps only line-number tables as debug information instead of full debug data. Panics and backtraces still name file and line, but compiling and linking are faster and the build cache is smaller.
