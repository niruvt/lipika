#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "usage: pack-sign.sh <private-key.pem> <staged-packs-folder>" >&2
  exit 2
fi
key="$1"
staged="$2"
public="$(mktemp)"
trap 'rm -f "$public"' EXIT
openssl pkey -in "$key" -pubout -outform DER | tail -c 32 > "$public"
for manifest in "$staged"/*/pack.toml; do
  folder="$(dirname "$manifest")"
  openssl pkeyutl -sign -inkey "$key" -rawin -in "$manifest" -out "$folder/pack.sig.raw"
  cat "$public" "$folder/pack.sig.raw" > "$folder/pack.sig"
  rm "$folder/pack.sig.raw"
  if [ "$(wc -c < "$folder/pack.sig")" -ne 96 ]; then
    echo "pack-sign: $folder/pack.sig is not 96 bytes" >&2
    exit 1
  fi
done
od -An -tx1 -v "$public" | tr -d ' \n'
echo
