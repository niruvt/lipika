# android/app/src/main/cpp/CMakeLists.txt

## Build the bridge (L1–L22)
Maps Android's processor name to the matching Rust target name, imports the core's static library that `cargo ndk` built for it, and builds `libchakra_bridge.so` from `bridge.c` against the C header in `ffi/include`. Linking statically puts the core inside the one library the app loads, so no second shared library has to be found at run time.
