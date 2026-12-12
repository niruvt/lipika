# .github/workflows/android.yml

Builds the Android app on every push to `main` and publishes it (user decision, A1).

## Trigger, permissions, concurrency (L1–L15)
Runs on pushes to `main`. It may write releases. A newer push cancels a running build.

## Setup (L17–L61)
Clones the pushed branch with plain `git` (the repository uses SHA-256 object names, which `actions/checkout` cannot fetch; the CI workflow does the same), uses the pinned Rust toolchain with the three Android targets, points to the runner's newest NDK, caches Cargo's work, and installs `cargo-ndk`, Java 17 and Gradle 8.11.1.

## Core for Android (L63–L68)
`cargo ndk` builds the ffi crate for the three Android targets at API level 21 in release mode.

## APK (L70–L75)
Gradle builds the debug APK, which also builds `bridge.c` against the core, and copies it as `chakra.apk`.

## Release (L77–L88)
Replaces the release `android-latest` with one holding only `chakra.apk`, marked as a pre-release and tagged on `main` (a SHA-256 commit name cannot be passed to GitHub's release API). GitHub always adds source archives to a release; those cannot be removed.

## Failure summary (L93–L100)
On failure, the shared summary script reports the failed steps of this workflow as the `failure-summary` annotation.
