# .github/workflows/lockfile.yml

Keeps `Cargo.lock` in step with the manifests. `Cargo.lock` records the exact version of every dependency, so all builds use the same ones. Implementation sessions may not run Cargo, so this workflow regenerates the file instead. It is the only workflow allowed to write to the repository; the main CI stays read-only.

## Trigger and permissions (L1–L11)
It runs on pushes to `main` that change any `Cargo.toml`, the only files that can change which dependencies are needed. It can also be started by hand from the Actions tab (`workflow_dispatch`). The job token may write repository contents, and the last step uses it to push.

## Job setup and Check out (L13–L26)
One job on the latest Ubuntu runner, with bash as the shell. The repository uses SHA-256 commit IDs, which `actions/checkout` cannot fetch, so the pushed branch is cloned with plain `git`, the same as in the main CI. The token stays in the remote URL here, because the job pushes back.

## Install pinned toolchain (L28–L31)
Installs the Rust version named in `rust-toolchain.toml`.

## Generate Cargo.lock (L33–L34)
`cargo generate-lockfile` resolves the dependencies and writes the lock file. It downloads only the registry index, not crate sources, and builds nothing.

## Commit Cargo.lock if it changed (L36–L46)
If the new file matches the committed one, the job ends. Otherwise it commits only `Cargo.lock` as `github-actions[bot]` and pushes it to the same branch. A push made with the job token does not start another workflow run, so this cannot loop. The new lock file is first built by CI on the next push.
