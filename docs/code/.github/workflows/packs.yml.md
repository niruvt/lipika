# .github/workflows/packs.yml

Builds, signs, checks and publishes the language packs (spec §3.1g, milestone P2).

## Triggers, permissions and settings (L1–L28)
Runs on pushes to `main` that change a pack folder, the public key, the core's pack check or its example, the pack scripts or this file, and by hand. It may write releases and publish GitHub Pages. A newer run cancels an older one. `PACKS_REPO` is the repository that hosts the `packs` release: the repository variable of that name if set (the user's choice, still open), else this repository.

## Job packs: check out, toolchain, cache, build (L30–L60)
Clones the pushed branch (as the other workflows do), installs the Rust toolchain pinned in `rust-toolchain.toml`, caches Cargo's downloads and build output, and stages every pack with `scripts/pack-build.py stage`. The job reports whether the packs were signed with the real key (`signed`).

## Sign (L61–L87)
With the secret `PACK_SIGNING_KEY` set, the packs are signed with it; without it (before the user has made the key), with a throw-away key made on the spot, so everything else is still checked but nothing is published. The key file is removed right after signing. If the real key's public half differs from the committed `keys/pack-public-key.hex`, the run fails, since the app would refuse those packs.

## Check with the core, Zip and page (L88–L101)
Runs `core/examples/check_pack.rs` on every staged pack with the signing key's public half; any refused pack fails the run. Then zips the packs and writes the page and `packs.json`, with download links into the `packs` release of `PACKS_REPO`.

## Release (L102–L125)
Only with the real key. Creates the `packs` release if it does not exist, removes its old files, uploads each `.lipika` file through GitHub's upload API with the type `application/vnd.lipika.pack` (so a phone hands it to lipika), and adds `packs.json` and `index.html`. A token in the secret `PACKS_TOKEN` is used if set, for a hosting repository other than this one.

## Page files, Upload page (L126–L137)
Only with the real key and the repository variable `PACKS_PAGES` set to `true`: collects the page and `packs.json` and hands them to GitHub Pages.

## Failure summary (L138–L150)
On failure, writes the short summary the sessions read instead of the full log (`.github/scripts/failure-summary.sh`), naming the failed steps.

## Job page (L152–L163)
After the packs job, under the same conditions, publishes the uploaded page with GitHub Pages.
