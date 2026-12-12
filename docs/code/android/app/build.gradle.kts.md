# android/app/build.gradle.kts

The app module: a Kotlin input method with a small native library.

## Paths (L1–L11)
`repoRoot` is the repository above `android/`; generated assets go to a build folder.

## android (L13–L57)
Debug builds are signed with the committed `debug.keystore` (a debug key with the public password "android"), so every CI build has the same signature and installs over the previous one; Android refuses an update signed with a different key. The package name, the Android versions (runs on Android 5.0, API 21, and later), the three processor types (64-bit and 32-bit ARM, 64-bit x86 for emulators), and Java 17. The NDK version comes from the environment CI sets, with a fixed fallback. The native part is built with CMake from `src/main/cpp/CMakeLists.txt`, which is told where Cargo put the core (`target/` at the repository root). The generated asset folder is added to the app's assets. The `.gz` data files are packed as they are, without a second compression.

## kotlin (L59–L63)
Kotlin compiles for Java 17.

## copyCoreAssets (L65–L76)
Before every build, the repository's `layouts/`, `i18n/`, `speech/`, `words/` and `emoji/` folders are copied (a folder that does not exist yet, such as `words/` before you add dictionaries, is skipped) into the app's assets, so the app always ships exactly the files the core is tested with, without keeping copies in `android/`.
