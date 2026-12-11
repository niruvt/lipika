# .github/workflows/ci.yml

The only place code is built and tested: GitHub Actions runs this workflow on every push. Each check writes its output to a log file in the runner's temporary directory, so that a failure summary can be cut from those logs afterwards.

## Trigger, permissions, environment (L1–L11)
It runs on every push. The job's token may write to the repository, which only the Cargo.lock step uses. Coloured output is switched off so logs contain plain text, and Rust backtraces are off to keep test failures short.

## Job setup (L13–L19)
One job, `Check`, on the latest Ubuntu runner, with bash as the shell for every step. A step whose shell is set to bash explicitly also stops a pipeline (`cmd | tee log`) when its first command fails, so a failed check really fails its step.

## Check out (L21–L30)
The repository uses SHA-256 commit IDs (64 hex characters). The standard `actions/checkout` cannot fetch such commits, and that was the cause of the first CI failure. So the step clones the pushed branch itself with plain `git`, which recognizes the object format by itself. The job token is used only for the clone and then removed from the remote URL. The step prints which commit it got next to the pushed one; they differ only if another push arrived in between.

## Install pinned toolchain (L32–L36)
Installs the Rust version named in `rust-toolchain.toml` and shows what is active.

## Commit Cargo.lock (L38–L54)
`Cargo.lock` records the exact version of every dependency, so all builds use the same ones. Implementation sessions may not run Cargo, so CI creates the file. On a push to `main`, if `Cargo.lock` is not yet in the repository, the step generates it, commits it as `github-actions[bot]` and pushes it back to `main`. Once the file is tracked, the step does nothing. A failure here (for example, a push that raced with another one) never fails the run. Pushes made with the job token do not start another CI run.

## Cache (L56–L57)
`Swatinem/rust-cache` saves the Cargo registry and the `target` directory between runs, keyed on the toolchain and lock data, so later runs only rebuild what changed.

## Format, Clippy, Build, Test (L59–L83)
Four checks, each run only when the toolchain step succeeded, but regardless of whether an earlier check failed, so one run reports every kind of problem at once. Format checks that the code matches `rustfmt`'s layout. Clippy, the linter, treats every warning as an error. Build compiles everything, tests included. Test runs all tests, continuing past failures (`--no-fail-fast`). `--message-format=short` prints each compiler diagnostic on one line, which keeps the failure summary compact.

## cargo-deny (L85–L94)
Installs a prebuilt `cargo-deny` and checks licences, advisories, bans and sources as configured in `deny.toml`. It needs only the checked-out files.

## Failure summary and upload (L96–L122)
Only when something failed. Each check's outcome is handed to `.github/scripts/failure-summary.sh`, which writes a summary of at most 60 lines. If even the checkout failed, the script itself is missing, so the step falls back to the last lines of the checkout log. The summary appears on the run's Summary page and is uploaded as the `failure-summary` artifact, which the implementation session downloads instead of reading full logs.
