# Agent instructions — intentumdiff-metaforge-parser

The MFL (Metaforge modelling language) parser plugin: a Wasm component emitting deterministic
SemanticNode trees, plus the tree-sitter grammar it is built on (`grammar/tree-sitter-mfl`).

## Hard invariants
- Determinism: same input, byte-identical tree; 0-based positions; stable labels/hashes.
- No source text in facts; parse failures return the in-band error envelope, never a panic.
- Diff logic belongs in the engine (buchochelliq-labs/intentumdiff-core), never here. If a review
  is wrong for a well-formed tree, fix or report it in the core.
- The grammar and the plugin change together: a grammar change lands with the plugin update and
  a fixture under `tests/fixtures/models` that exercises it.
- `.claude/skills/` here are STAMPED from the SDK master — never edit them in this repo.
- CI is a thin caller of the SDK's reusable parser-ci.yml — CI fixes belong in the SDK.

## Build + test (Rust 1.93.0)
```bash
cargo build --release --target wasm32-wasip2   # -> target/wasm32-wasip2/release/intentumdiff_metaforge_parser.wasm
cargo test                                     # plugin + grammar (both are default workspace members)
cargo run --release --example semantic_tree -- model.mfl   # print the tree the plugin emits
```
After editing `grammar/tree-sitter-mfl/grammar.js`, regenerate `src/parser.c` with the tree-sitter
CLI and the wasm archive with `grammar/tree-sitter-mfl/scripts/build-wasm-archive.sh`.

Guide: https://github.com/buchochelliq-labs/intentumdiff-plugin-sdk/blob/main/docs/PLUGIN_GUIDE.md
