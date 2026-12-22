# android/app/src/main/kotlin/io/github/niruvt/chakra/Native.kt

## Native (L1–L59)
Loads `libchakra_bridge.so` the first time it is used and declares the functions of `bridge.c`. `external` marks a function whose body is native code; `@JvmStatic` makes it a plain static method, which is the form the C names expect. Nothing else in the app calls these directly; `Engine` wraps them. `checkPack` (P3) passes a pack's manifest, signature, files (as parallel lists of names and contents) and the trusted keys to the core's pack check, and returns its status with the JSON answer.
