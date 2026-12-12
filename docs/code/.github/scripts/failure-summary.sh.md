# .github/scripts/failure-summary.sh

Builds the trimmed failure summary (at most 60 lines) from the step logs that the CI workflow saved. Full logs are never copied, only the lines needed to fix the problem.

## Settings (L1–L7)
Strict bash: an unset variable is an error, and a pipeline fails if any part fails. The script does not stop on the first failing command, because an empty `grep` result is normal here. It names the log directory, the output file, the 60-line cap, and the steps it knows, each as an ID (the log name) and a display name. A workflow can pass its own `STEPS` list; without one, the CI workflow's steps are used.

## compiler_errors (L9–L11)
Picks the error lines from short-form compiler output (`file:line:col: error[E0308]: …`) and drops repeats, which appear when clippy and build hit the same error.

## failed_tests (L13–L20)
Test output prints a block per failed test, starting `---- name stdout ----`. For each block the script prints the test name and up to five non-empty lines (the panic location and message), skipping the note about backtraces. It then adds the final "test result: FAILED" lines.

## extract (L22–L41)
Chooses what to keep from one step's log. Format keeps the diff, which shows the expected layout. Clippy and build keep the error lines. Test keeps compile errors plus failed tests. The C header step keeps compiler errors and warnings and the smoke program's own messages. For the Android workflow, which passes its own `STEPS`, the Rust step keeps compiler errors and the Gradle step Kotlin errors, `error:` lines and Gradle's "What went wrong" with a few lines after each. cargo-deny keeps each error with three lines of context. If nothing matched (for example, a setup step), the last 15 lines are used instead.

## Collect failed steps (L43–L50)
Reads the `OUTCOME_*` variables the workflow passed in and keeps the steps whose outcome is `failure`.

## Write the summary (L52–L63)
Shares the 60 lines evenly between the failed steps. Each section starts with `== Failed step: … ==`, followed by its extract with the runner's workspace path removed so paths read like `core/src/lib.rs`. The whole output is cut at 60 lines once more and written to `failure-summary.txt`.

## Publish (L65–L77)
Appends the summary as a text block to the job's Summary page. It then emits the same text as one error annotation titled `failure-summary`, using a GitHub *workflow command*: a line starting `::error` that the runner turns into an annotation. The command must fit on one line, so `%`, carriage returns and newlines are encoded as `%25`, `%0D` and `%0A`, and GitHub decodes them back. The script always ends successfully, so the summary step itself never adds a failure.
