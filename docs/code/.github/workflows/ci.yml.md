# .github/workflows/ci.yml

The only place code is built and tested: GitHub Actions runs this workflow on every push that changes more than documentation. Each check writes its output to a log file in the runner's temporary directory, so that a failure summary can be cut from those logs afterwards.

## Trigger, permissions, environment (L1–L18)
It runs on every push and every pull request, except one that changes only `docs/` or Markdown files (`paths-ignore`): nothing such a change can break the build, so it costs no CI time (user decision). Pull requests let a contributor see at once whether a change builds (R1). The job's token may only read the repository. Coloured output is switched off so logs contain plain text, and Rust backtraces are off to keep test failures short.

## Job setup (L20–L26)
One job, `Check`, on the latest Ubuntu runner, with bash as the shell for every step. A step whose shell is set to bash explicitly also stops a pipeline (`cmd | tee log`) when its first command fails, so a failed check really fails its step.

## Check out (L28–L41)
The repository uses SHA-256 commit IDs (64 hex characters). The standard `actions/checkout` cannot fetch such commits, and that was the cause of the first CI failure. So the step uses plain `git`: a shallow clone without checkout, which recognizes the object format by itself, then a fetch of exactly the commit the run is for (on a pull request, GitHub's merge of the branch into its base) and a checkout of it. The job token is used only for fetching and then removed from the remote URL. The step prints which commit it got next to the one the run is for.

## Install pinned toolchain (L43–L47)
Installs the Rust version named in `rust-toolchain.toml` and shows what is active.

## Cache (L49–L50)
`Swatinem/rust-cache` saves the Cargo registry and the `target` directory between runs, keyed on the toolchain and lock data, so later runs only rebuild what changed.

## Format, Clippy, Build, Test (L52–L76)
Four checks, each run only when the toolchain step succeeded, but regardless of whether an earlier check failed, so one run reports every kind of problem at once. Format checks that the code matches `rustfmt`'s layout. Clippy, the linter, treats every warning as an error. Build compiles only the ffi crate's library, which the C header check links; Test compiles everything else itself, so building it all twice is avoided. Test runs all tests, continuing past failures (`--no-fail-fast`). `--message-format=short` prints each compiler diagnostic on one line, which keeps the failure summary compact.

## C header (L78–L84)
Runs once the build succeeded. It compiles `ffi/tests/c/smoke.c` as strict C11 (all warnings are errors) against the hand-written header `ffi/include/lipika.h`, links it with the static library the build produced, and runs it. A header that no longer matches the Rust structs or functions fails here, either when compiling or when the program checks a real tap through the ABI.

## cargo-deny (L86–L95)
Installs a prebuilt `cargo-deny` and checks licences, advisories, bans and sources as configured in `deny.toml`. It needs only the checked-out files.

## Failure summary and upload (L97–L128)
Only when something failed. Each check's outcome is handed to `.github/scripts/failure-summary.sh`, which writes a summary of at most 60 lines. If even the checkout failed, the script itself is missing, so the step falls back to the last lines of the checkout log and emits the same annotation itself. The summary appears on the run's Summary page, is uploaded as the `failure-summary` artifact, and is attached to the run as an error annotation titled `failure-summary`. Implementation sessions cannot download artifacts, so they read that annotation through GitHub's API instead of full logs.
