# android/gradle.properties

## Properties (L1–L6)
Gives Gradle enough memory, uses the current AndroidX conventions and per-module resource classes, and the official Kotlin code style. The build cache reuses task outputs from earlier builds, and the configuration cache skips re-reading the build scripts when they have not changed; both shorten CI, where `setup-gradle` keeps them between runs.
