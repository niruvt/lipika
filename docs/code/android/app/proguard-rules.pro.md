# android/app/proguard-rules.pro

Extra rules for R8, which shrinks and renames the Kotlin code in release builds.

## Rules (L1–L4)
The C bridge finds the Kotlin side by fixed names (`Java_io_github_niruvt_chakra_Native_…`), which R8 must not change: the `Native` object is kept whole, and every class with native methods keeps its name and those methods' names.
