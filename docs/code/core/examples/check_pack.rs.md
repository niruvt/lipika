# core/examples/check_pack.rs

A small program, built only by the `packs.yml` workflow, that checks the signed, staged packs with the core's own `check_pack`, exactly as the app will (`cargo run -p swarachakra-core --example check_pack -- <staged-folder> <public-key-hex>`). So a pack that the core would refuse never gets published.

## key (L7–L17)
Turns the 64 hex digits of a public key into its 32 bytes, or nothing if the text is not exactly that.

## check (L19–L36)
Reads one staged pack folder: `pack.toml`, `pack.sig`, and every other file in the folder as the pack's files (so an extra file is noticed too). It passes them to `check_pack` with the one trusted key, and returns a line with the accepted pack's id, version, number of files and layouts, or the error IDs with their arguments.

## main (L38–L67)
Reads the arguments (a usage message and exit code 2 if they are wrong), checks every pack folder in name order, prints one line per pack, and exits with failure if any pack was refused.
