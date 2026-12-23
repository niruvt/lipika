#!/usr/bin/env bash
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
export RUSTUP_TOOLCHAIN="${RUSTUP_TOOLCHAIN:-stable}"
export RUSTUP_AUTO_INSTALL=0
if ! cargo clippy --version >/dev/null 2>&1; then
  echo "clippy.sh: no local clippy for toolchain $RUSTUP_TOOLCHAIN; skipped" >&2
  exit 0
fi
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/tmp/lipika-clippy-target}"
saved="$(mktemp)"
cp Cargo.lock "$saved"
trap 'cp "$saved" Cargo.lock; rm -f "$saved"' EXIT
cargo clippy --workspace --all-targets --message-format=short -- -D warnings
