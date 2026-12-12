# ffi/Cargo.toml

## [package], [lib] and [dependencies] (L1–L15)
Defines the crate `swarachakra-ffi`, which will expose the core to other languages through a C interface (milestone 11). It is built in three forms: `cdylib`, a shared library that Android or Linux programs load at run time; `staticlib`, an archive that is linked in at build time (iOS); and `rlib`, the normal Rust form, used for tests. It depends on the core crate and on `serde_json` (MIT or Apache-2.0), which writes the JSON for state, layout and errors. `toml` (MIT or Apache-2.0) lets it turn shell configuration into JSON.
