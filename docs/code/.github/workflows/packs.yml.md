# .github/workflows/packs.yml

Checks and builds the language packs (spec §3.1g, milestones P2 and R1). Until the packs move to their own repository (milestone S1) it publishes nothing: no real signing, no release, no pack page (user decision).

## Triggers, permissions and settings (L1–L35)
Runs on pushes to `main` and on pull requests that change a pack folder, the public key, the core's pack check or its example, the pack scripts or this file, and by hand. It only reads the repository. A newer run for the same branch or pull request cancels an older one.

## Check out (L45–L61)
Fetches exactly the commit the run is for (on a pull request, GitHub's merge of the branch into its base) instead of cloning a branch, so the same steps work for pushes and pull requests. On a pull request it also fetches the base branch, for the version comparison.

## Pack sources (L63–L72)
Runs `scripts/pack-check.py` on all pack folders; on a pull request with `--base` set to the base branch, so a changed pack whose version was not raised fails here, with one line per problem.

## Rust toolchain, cache and Build (L74–L84)
Installs the Rust toolchain pinned in `rust-toolchain.toml`, caches Cargo's downloads and build output, and stages every pack with `scripts/pack-build.py stage` (which runs the checker once more).

## Sign with a throw-away key (L86–L95)
Signs the staged manifests with a key made on the spot and removed at once, so the core's check below can run in full; the real key is not used.

## Check with the core and Zip (L97–L107)
Runs `core/examples/check_pack.rs` on every staged pack with the throw-away key's public half; any refused pack (a bad layout, a placement file with the wrong version) fails the run. Then zips the packs, to prove that they can be built.

## Failure summary (L109–L121)
On failure, writes the short summary the sessions read instead of the full log (`.github/scripts/failure-summary.sh`), naming the failed steps.
