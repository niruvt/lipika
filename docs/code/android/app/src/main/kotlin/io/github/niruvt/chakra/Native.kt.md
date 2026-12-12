# android/app/src/main/kotlin/io/github/niruvt/chakra/Native.kt

## Native (L1–L50)
Loads `libchakra_bridge.so` the first time it is used and declares the functions of `bridge.c`. `external` marks a function whose body is native code; `@JvmStatic` makes it a plain static method, which is the form the C names expect. Nothing else in the app calls these directly; `Engine` wraps them.
