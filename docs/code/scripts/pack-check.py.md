# scripts/pack-check.py

Checks the pack source folders under `packs/` against the rules of spec §3.1g ("Pack sources", milestone R1), so that a contributor's pull request shows at once whether a pack is acceptable. It prints one line per problem and fails if there is any. It runs on its own (`pack-check.py packs`, or with `--base <git-ref>` on a pull request) and from the builder, which refuses to build when it finds a problem.

## Imports and constants (L1–L11)
Python's own regular expressions, TOML reader and paths, plus `git` through `subprocess` for the version comparison. `NAME` is the naming rule for hand-written files: lowercase letters and hyphens, one extension. `STANDARD` lets the usual source-file names through (`README`, `COPYING`, `LICENSE`, `MANIFEST`, `AUTHORS`, `NOTICE`, `CHANGELOG`, with any ending; user decision): they need no version and are not packed. `SOURCE` is the source manifest's name, `IMPORTED` the one allowed folder, and `FIRST_LINE` the version line of a non-TOML hand-written file (`# version = N`).

## standard (L14–L15)
Says whether a name is one of those standard names.

## file_version (L18–L34)
Finds the version a hand-written file carries. A TOML file must have a top-level whole number `version`; any other file must be text whose first line is `# version = N`. It returns the number, or a short reason why there is none (not TOML, not text, no version line), which becomes the problem's wording.

## read_source (L37–L57)
Reads `pack.toml`: it must exist and parse, its `id` must equal the folder name, and it needs a `name`, a whole-number `version` of at least 1 and a `licence` for the hand-written files. Without a usable version the folder's other checks are skipped, since they all compare against it.

## check_folder (L60–L107)
The rules for one folder, in order. Every top-level entry other than `pack.toml` and the standard names is looked at: a folder other than `imported/` is refused; a file must follow the naming rule and carry the same version as `pack.toml`, and a mismatch names the file and both numbers. Then the `[[imported]]` list: each entry needs a path (listed once), a licence and a source. Then the files under `imported/` (no subfolders) are compared with the list in both directions, and a name that is both hand-written and imported is refused, since the built pack has no folders and both would land on the same path.

## base_version and check_raised (L110–L127)
For pull requests. `git diff --quiet` tells whether anything in the pack's folder differs from the base branch; if so, the base branch's `pack.toml` is read with `git show`, and the pack's version must be higher than that one. A pack that is new on the branch has no base version and passes.

## folders and check (L130–L142)
`folders` lists the pack folders in name order. `check` runs the folder rules on each, and the version comparison only on folders that passed them, and returns all problems together.

## main (L145–L154)
Checks the arguments, prints each problem with the prefix `pack-check:`, and exits with a failure if there was any; otherwise it says that all packs pass.
