# core/Cargo.toml

## [package] and [dependencies] (L1–L22)
Defines the crate `swarachakra-core`, the portable keyboard logic. Version, edition, licence and publishing come from the workspace. Its dependencies are `toml`, for reading layout and settings files, `fluent-bundle` and `unic-langid`, for translated messages, and the ICU4X crates `icu_normalizer`, `icu_properties` and `icu_segmenter`, for all Unicode behaviour. The three newer ICU4X crates (case mapping, exemplar characters, locale tags) come from the workspace too. `flate2` comes from the workspace for gzip word sources. The encryption crates come from the workspace for the learning store.
