# scripts/format.sh

## Whole file (L1–L12)
Formats every Rust file in the repository with rustfmt, so committed code already matches what CI's format check expects. It is meant for implementation sessions, which may not build or test code locally but may format it: rustfmt only rewrites layout and compiles nothing.

The script starts at the repository root. `RUSTUP_TOOLCHAIN` selects the toolchain already installed in the session (`stable` unless the caller sets another), and `RUSTUP_AUTO_INSTALL=0` forbids rustup to download the toolchain pinned in `rust-toolchain.toml`. If no local rustfmt is available, the script says so and does nothing, leaving the check to CI. Otherwise it formats all `.rs` files in the repository, tracked or new (ignored files excluded), with the project's edition. Extra arguments go to rustfmt, so `bash scripts/format.sh --check` reports differences without changing files.
