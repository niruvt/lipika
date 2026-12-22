#!/usr/bin/env bash
set -euo pipefail

if [ -e pack-signing-key.pem ]; then
  echo "pack-signing-key.pem already exists; not overwriting it." >&2
  exit 1
fi
umask 077
openssl genpkey -algorithm ed25519 -out pack-signing-key.pem
mkdir -p keys
openssl pkey -in pack-signing-key.pem -pubout -outform DER | tail -c 32 | od -An -tx1 -v | tr -d ' \n' > keys/pack-public-key.hex
echo >> keys/pack-public-key.hex
echo "Private key: pack-signing-key.pem (secret PACK_SIGNING_KEY)"
echo "Public key:  keys/pack-public-key.hex ($(cat keys/pack-public-key.hex))"
echo "Next: store the whole of pack-signing-key.pem as the repository secret PACK_SIGNING_KEY"
echo "(Settings > Secrets and variables > Actions), commit keys/pack-public-key.hex, then keep the"
echo ".pem file somewhere safe outside the repository or delete it. Never commit the .pem file."
