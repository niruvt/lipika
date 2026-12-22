# android/app/build.gradle.kts

The app module: a Kotlin input method with a small native library.

## Paths (L1–L9)
`repoRoot` is the repository above `android/`; generated assets go to a build folder.

## android (L11–L69)
Debug builds, and since A5 release builds too, are signed with the committed `debug.keystore` (a debug key with the public password "android"), so every CI build has the same signature and installs over the previous one; Android refuses an update signed with a different key. The package name, the Android versions (runs on Android 5.0, API 21, and later), one processor type, 64-bit ARM (the only one CI builds the core for), and Java 17. The NDK version comes from the environment CI sets, with a fixed fallback. The native part is built with CMake from `src/main/cpp/CMakeLists.txt`, which is told where Cargo put the core (`target/` at the repository root). The generated asset folder is added to the app's assets. The `.gz` data files are packed as they are, without a second compression. The release build (what CI ships) shrinks and optimizes the Kotlin code with R8, using Android's optimizing rules plus `proguard-rules.pro`; it is not debuggable, so it runs faster than the debug build. Lint's release check is off, so a lint finding cannot stop the build.

## kotlin (L71–L75)
Kotlin compiles for Java 17.

## packsDir and copyCoreAssets (L77–L100)
Before every build, the repository's `layouts/`, `i18n/`, `speech/` and `words/` folders are copied into the app's assets, and so are the pack folders under `packs/` (P2): each pack's layout file goes to `layouts/`, its other files (word lists, affix rules, conversion tables, notices) to `words/`, and the emoji pack to `emoji/`, leaving out each pack's `version` and `licences.toml` and the `packs/README.md` beside the folders; empty folders are skipped. Until P3 the app keeps carrying every pack this way, so the app always ships exactly the files the core is tested with, without keeping copies in `android/`.
