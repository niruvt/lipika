# .githooks/pre-commit

## Whole file (L1–L6)
A git hook that runs before every commit once a clone is set up with `git config core.hooksPath .githooks`. It runs `scripts/format.sh --check`; if rustfmt would change any Rust file, the commit is refused with the command that fixes it. That stops formatting differences from reaching CI. Where no local rustfmt exists, the script skips and the hook lets the commit through.
