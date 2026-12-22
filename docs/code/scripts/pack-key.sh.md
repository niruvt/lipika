# scripts/pack-key.sh

Makes the pack signing key pair, once, on the user's own computer (a thing the user adds, P2): `bash scripts/pack-key.sh`.

## The whole script (L1–L17)
It refuses to overwrite an existing key. With file permissions limited to the owner (`umask 077`), it makes an Ed25519 private key, `pack-signing-key.pem` (ignored by git), and writes the matching 32-byte public key as hex to `keys/pack-public-key.hex`. It then says what to do next: store the whole `.pem` file as the repository secret `PACK_SIGNING_KEY`, commit the public key file (the app will build it in, P3), and keep the private key safe outside the repository or delete it.
