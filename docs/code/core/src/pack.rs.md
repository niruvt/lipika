# core/src/pack.rs

Checks a language pack (spec §3.1g, milestone P1). A pack is a zip file that the shell unpacks; the core never sees the zip, only `pack.toml` (the manifest), `pack.sig` (its signature) and the unpacked files, and it decides whether the shell may install them. Like the rest of the core it does no I/O.

## Imports and constants (L1–L16)
`ed25519_dalek` checks Ed25519 signatures, a public-key signature scheme: only the holder of the private key (the project's CI) can sign, and anyone holding the 32-byte public key (built into the app) can check. `sha2` computes SHA-256, a hash that changes completely if one byte of a file changes. `PUBLIC_KEY_BYTES` and `SIGNATURE_FILE_BYTES` give the sizes: `pack.sig` is the signer's public key (32 bytes) followed by the signature (64 bytes). The two field lists are what `pack.toml` and each of its `[[file]]` tables may contain.

## PackRole (L18–L57)
What a file in a pack is for: a layout, a shell's placement data (`android.toml`, R1), a word list, Hunspell affix rules, a conversion table, Unicode's emoji list, emoji names, or a licence notice. `named` reads the role from the manifest, `name` writes it back for shells.

## PackFile and Pack (L59–L75)
A listed file: its path, role, expected SHA-256 (as hex text) and SPDX licence expression. An accepted pack: its id, native name, version, layout format, files, and the IDs of the layouts it holds (read from the layout files themselves).

## check_pack (L77–L120)
The one public entry point. It first checks the signature; if that fails, nothing else is read, since an unsigned manifest cannot be trusted to describe anything. Then it reads the manifest. After that every remaining check runs and all failures are reported together, each kind with its own message: a `format` newer than the core's `LAYOUT_FORMAT`; a listed file the shell did not pass (`pack-file-missing`); a passed file the manifest does not list (`pack-file-extra`); a file whose SHA-256 differs from the listed one (`pack-hash-mismatch`); and, for layout files whose hash matched, every validation error the layout reader reports (§3.5), tagged with the file's path; and, for placement files, a wrong or missing version (`pack-placement-invalid`). With no errors it returns the pack, including the IDs of its layouts.

## placement_fits (L122–L130)
A placement file passes if it is UTF-8 TOML with a top-level whole-number `version` equal to the pack's version; the core reads nothing else from it, since its contents are the shell's business (spec §3.1g).

## check_signature (L132–L156)
`pack.sig` must be exactly 96 bytes, else it is a bad signature. Its first 32 bytes name the signer's public key: if that key is not among the trusted keys the shell passed in, the error is `pack-untrusted-key`. Otherwise the remaining 64 bytes must be that key's signature of the exact bytes of `pack.toml`, checked with `verify_strict` (which also refuses the unusual signature forms Ed25519 would otherwise tolerate); if not, the error is `pack-bad-signature`.

## read_manifest (L158–L235)
Reads `pack.toml` with the usual TOML checks (size up to 64 KiB, UTF-8, syntax) but without `format_version`, since a pack has its own `format`. Unknown fields are refused. `id` is required and limited to lowercase ASCII letters, digits, `_` and `-` (it names the pack's file, `<id>.lipika`). `name`, a non-negative `version` and a positive `format` are required. `file` must be a list of at most 256 tables, each with a safe `path` used only once, a known `role`, a 64-digit hexadecimal `sha256` and a non-empty `licence`. A pack must hold at least one layout or emoji list. Any error returns all of them.

## safe_path and hex (L237–L248)
A path is a plain file name of letters, digits, `.`, `_` and `-`, not starting with a dot and at most 255 bytes, so a pack can never write outside its own folder. `hex` writes a hash as lowercase hexadecimal.
