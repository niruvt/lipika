# .github/workflows/android.yml

Builds the Android app on pushes to `main` that can change it, and publishes it (user decision, A1).

## Trigger, permissions, concurrency (L1–L30)
Runs on pushes to `main` that touch something the APK is built from: the app, the core and ffi crates, the data folders packed into the app (`layouts`, `words`, `i18n`, `emoji`, `speech`), the Cargo files, the toolchain pin, or this workflow and its failure script. A documentation-only push skips it. `workflow_dispatch` adds a "Run workflow" button on the Actions tab for a manual build. It may write releases. A newer push cancels a running build.

## Setup (L32–L76)
Clones the pushed branch with plain `git` (the repository uses SHA-256 object names, which `actions/checkout` cannot fetch; the CI workflow does the same), uses the pinned Rust toolchain with the 64-bit ARM Android target, points to the runner's newest NDK, caches Cargo's work, and installs `cargo-ndk`, Java 17 and Gradle 8.11.1.

## Core for Android (L78–L83)
`cargo ndk` builds the ffi crate for 64-bit ARM (`arm64-v8a`, nearly every phone in use) at API level 21 in release mode. Only one target is built to keep CI short (user decision); 32-bit ARM and x86_64 for emulators can be added back here, in the toolchain step and in the app's `abiFilters`.

## APK (L85–L88)
Gradle builds the release APK (A5; signed with the repository's debug key so it installs over earlier builds), which also builds `bridge.c` against the core, and copies it as `chakra.apk`.

## Release (L92–L103)
Replaces the release `android-latest` with one holding only `chakra.apk` (its notes say it is a release build), marked as a pre-release and tagged on `main` (a SHA-256 commit name cannot be passed to GitHub's release API). GitHub always adds source archives to a release; those cannot be removed.

## Failure summary (L108–L115)
On failure, the shared summary script reports the failed steps of this workflow as the `failure-summary` annotation.
