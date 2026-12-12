# scripts/clippy.sh

Runs Clippy, Rust's linter, before a push, so lint errors are caught in the session instead of costing a CI run (`CLAUDE.md`, build policy). CI, with its pinned toolchain, stays authoritative.

## Script (L1–L14)
Moves to the repository root. Uses the session's installed toolchain (`stable` unless `RUSTUP_TOOLCHAIN` says otherwise) and forbids rustup from downloading another one, so the pinned CI version in `rust-toolchain.toml` is not fetched; if no Clippy is installed it says so and does nothing. Build output goes to a folder outside the repository. `Cargo.lock` belongs to the lock-file workflow, so it is copied aside first and put back when the script ends, whatever happens; that way a new dependency can still be checked without the session changing the lock file. Clippy then checks the whole workspace, tests included, with every warning treated as an error, exactly as CI does.
