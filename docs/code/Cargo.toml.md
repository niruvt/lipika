# Cargo.toml (workspace root)

## [workspace] (L1–L3)
Cargo is Rust's build tool and package manager, and a *crate* is one Rust library or program. This file turns the repository into a *workspace*, a group of crates that build together and share one `target/` output directory. There are two members: `core`, the keyboard logic, and `ffi`, which will later hold the C interface. Resolver "2" is the modern rule Cargo uses to pick dependency features.

## [workspace.package] (L5–L9)
Settings that every member crate inherits so they stay in step: version 0.1.0, Rust edition 2021 (the language revision the code is written against), the licence GPL-3.0-or-later, and `publish = false` so the crates are never uploaded to crates.io by accident.

## [workspace.dependencies] (L11–L16)
One place to name each external crate and its version. Member crates refer back here with `.workspace = true`, so a version change happens once. `toml` reads TOML text. `fluent-bundle` renders Project Fluent translation catalogs, and `unic-langid` parses locale tags such as `mr-IN` for it. `unicode-normalization` provides NFC (milestone 3 replaces it with ICU4X), the normalized Unicode form that all layout text is stored in. The core crate is listed too, by path, so that `ffi` can depend on it.
