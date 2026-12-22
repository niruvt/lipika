# scripts/pack-sign.sh

Signs every staged pack (spec §3.1g): `bash scripts/pack-sign.sh <private-key.pem> <staged-packs-folder>`, used by the `packs.yml` workflow between staging and zipping.

## The whole script (L1–L24)
It takes the Ed25519 private key in PEM form, derives the 32-byte public key from it with OpenSSL, and for every `pack.toml` signs the file's exact bytes (`pkeyutl -rawin`, plain Ed25519). It writes `pack.sig` as the public key followed by the 64-byte signature, the 96 bytes the core expects, and stops if the result has another length. The temporary public-key file is removed on exit. Last, it prints the public key as hex, which the workflow passes to the core's check and compares with `keys/pack-public-key.hex`.
