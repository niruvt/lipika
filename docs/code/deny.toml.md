# deny.toml

Configuration for `cargo-deny`, which CI runs to check every dependency, direct or indirect, against the project's rules.

## [graph] (L1–L2)
Checks the dependency graph with all optional features switched on, so that nothing hidden behind a feature can slip past.

## [advisories] (L4–L6)
Compares every dependency against the RustSec database of known security problems. A version its author has withdrawn ("yanked") also fails the check.

## [licenses] (L8–L24)
The project is GPL-3.0-or-later, so every dependency must carry a licence compatible with GPLv3 (spec §1.5). The list allows exactly those licences, and anything else fails CI. The confidence threshold controls how sure cargo-deny must be when it recognizes a licence from its text. GPL-3.0-or-later itself is on the list because the project's own crates are checked too.

## [bans] (L26–L27)
Two versions of the same crate in the build only produce a warning: it costs size but breaks nothing.

## [sources] (L29–L31)
Crates may only come from the official registry. Unknown registries and git repositories are refused.
