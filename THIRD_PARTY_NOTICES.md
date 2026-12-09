# Third-party notices

This repository vendors patched third-party crates under `patches/` (build-script
stabilization; see each directory's own license file): the base build chain
(`quote`, `serde_core`, `serde_json`, `zmij`, `wit-bindgen-rust-macro`, `tree-sitter`).

The MFL grammar in `tree-sitter-mfl/` is this repository's own (MIT). Its generated
`src/parser.c` and `src/tree_sitter/*.h` are produced by tree-sitter-cli (MIT).

All other dependencies are consumed unmodified from crates.io under their declared licenses.
