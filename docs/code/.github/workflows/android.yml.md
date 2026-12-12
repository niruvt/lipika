# .github/workflows/android.yml

Builds the Android app on every push to `main` and publishes it (user decision, A1).

## Trigger, permissions, concurrency (L1–L15)
Runs on pushes to `main`. It may write releases. A newer push cancels a running build.

## Setup (L17–L56)
Checks out the code, uses the pinned Rust toolchain with the three Android targets, points to the runner's newest NDK, caches Cargo's work, and installs `cargo-ndk`, Java 17 and Gradle 8.11.1.

## Core for Android (L58–L63)
`cargo ndk` builds the ffi crate for the three Android targets at API level 21 in release mode.

## APK (L65–L70)
Gradle builds the debug APK, which also builds `bridge.c` against the core, and copies it as `chakra.apk`.

## Release (L72–L83)
Replaces the release `android-latest` with one holding only `chakra.apk`, marked as a pre-release and pointing at the built commit. GitHub always adds source archives to a release; those cannot be removed.

## Failure summary (L85–L91)
On failure, the shared summary script reports the failed steps of this workflow as the `failure-summary` annotation.
