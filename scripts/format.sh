#!/usr/bin/env bash
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
export RUSTUP_TOOLCHAIN="${RUSTUP_TOOLCHAIN:-stable}"
export RUSTUP_AUTO_INSTALL=0
if ! rustfmt --version >/dev/null 2>&1; then
  echo "format.sh: no local rustfmt for toolchain $RUSTUP_TOOLCHAIN; skipped" >&2
  exit 0
fi
mapfile -t files < <(git ls-files '*.rs')
[ "${#files[@]}" -eq 0 ] && exit 0
rustfmt --edition 2021 "$@" "${files[@]}"
