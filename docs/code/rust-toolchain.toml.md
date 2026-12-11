# rust-toolchain.toml

## [toolchain] (L1–L4)
Pins the exact Rust compiler version (1.100.1, a project decision; only the discussion session changes it) so that every CI run uses the same compiler. `rustup`, the tool that installs Rust, reads this file and installs that version on its own. The minimal profile keeps the download small, and the two components add the formatter (`rustfmt`) and the linter (`clippy`) that CI runs.
