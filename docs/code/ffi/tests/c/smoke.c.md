# ffi/tests/c/smoke.c

A tiny C program that CI compiles against the header and the static library and then runs (`.github/workflows/ci.yml`, "C header"). It proves that the hand-written header matches the Rust code: wrong struct layouts or signatures show up as compile errors or as wrong results.

## str, fail, tap (L6–L26)
Helpers: wrap a C string as an `LpStr`; print what failed and return 1; send a touch event at the first key.

## main (L28–L99)
Checks the Unicode version; checks that bad settings give an error handle with readable error text that refuses other calls; creates a real engine with keys `a` and backspace, sends geometry with a key list, taps `a` and looks for a commit of "a"; reads the state as JSON; compiles the (empty) lexicon cache and frees the buffer; frees the engine and prints "smoke: ok".
