# core/src/lib.rs

## Crate root (L1–L28)
This is where the library starts. Its first line forbids `unsafe` code in the whole crate. Rust normally guarantees memory safety, and `unsafe` is the escape hatch that switches those guarantees off; forbidding it means the compiler refuses any such block (spec §1).

Then it declares the modules, Rust's units of code organisation (each one is a file or folder). `config`, `conversion` holds the shared TOML reading helpers. It is private: other crates cannot see it. The public modules are `emoji`, `engine`, `i18n`, `lattice` (whole-phrase conversion, J1), `pack` (language packs, P1), `layout`, `learn`, `lexicon`, `limits`, `master`, `message`, `settings`, `shell`, `speech`, `state` and `text`.

Finally it *re-exports* the most used items, `Engine` with its `Event` and `Action` types, `Translations`, `parse_layout`, `parse_settings`, `unicode_version`, `Message` and `Parsed`, so callers can write `swarachakra_core::parse_layout` instead of the longer path through the module.
