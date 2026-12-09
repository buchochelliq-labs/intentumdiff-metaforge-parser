# intentumdiff-metaforge-parser

[![CI](https://github.com/buchochelliq-labs/intentumdiff-metaforge-parser/actions/workflows/ci.yml/badge.svg)](https://github.com/buchochelliq-labs/intentumdiff-metaforge-parser/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Rust 1.95](https://img.shields.io/badge/rust-1.95-orange.svg)](https://www.rust-lang.org/)

The **Metaforge (MFL) parser plugin** for IntentumDiff: a Wasm component (WASI p2, Component
Model) implementing the `intentdiff:plugin` parser interface. It emits a deterministic
`SemanticNode` tree for `.mfl` sources, the modelling language of
[Metaforge](https://github.com/buchochelliq-labs/metaforge) data models, so a model change
reviews as model changes:

```
ADDITION     block('kernel.tenants.region')
REFACTORING  RENAME_SYMBOL block('kernel.tenants.display_name') -> ('kernel.tenants.name')
MODIFICATION assignment('type')  text -> varchar(512)   (in kernel.external_identities.subject)
```

Plugin id and language id: **`mfl`** (extension `.mfl`). Verlato opts MFL into its
declarative semver rules with `{"semver_rules": {"mfl": "declarative"}}`.

## Review model

- Every `block` (`entity "Customer" { … }`, `column "id" { … }`) is class-like and labelled
  with its dot-qualified name (`kernel.tenants.region`); nested blocks carry their enclosing
  block as `parent_type`. A rename changes the block's label; a move changes its parent.
- An `assignment` (`type = decimal(10, 2)`) is labelled by its key and keeps its value as a
  child, so a value edit is an edit of that property. Assignments and values carry the block
  they sit in as `parent_type`.
- `metatype` / `property` definitions are labelled `metatype <name> extends <parent>` and
  `property <name>`.
- Comments are trivia: a comment-only edit is style-only.

## Layout

| Path | What |
|---|---|
| `src/lib.rs` | the plugin: CST → `SemanticNode` mapping, labels, exports |
| `tree-sitter-mfl/` | the MFL tree-sitter grammar (`grammar.js`, generated `src/`, a prebuilt wasm32 archive in `lib/`) |
| `tests/fixtures/` | models every test parses without errors |
| `wit/plugin.wit` | the pinned plugin contract (from the SDK) |
| `patches/` | vendored build-chain crates, as in every parser repo |

## Build

```bash
cargo build --release --target wasm32-wasip2
```

The component lands at `target/wasm32-wasip2/release/intentumdiff_metaforge_parser.wasm`.
Tests: `cargo test` (plugin) and `cd tree-sitter-mfl && cargo test` (grammar). See
[BUILDING.md](BUILDING.md).

CI is a thin caller of the reusable `parser-ci.yml` owned by
[intentumdiff-plugin-sdk](https://github.com/buchochelliq-labs/intentumdiff-plugin-sdk):
parser-CI fixes happen once there, not per parser repo. The `.claude/skills/` copies are
stamped from the SDK master; edits belong there.

## The grammar and Metaforge

Metaforge's pest grammar (`packages/core/src/parser/grammar.pest` in Metaforge) is the
reference parser for MFL. `tree-sitter-mfl` mirrors it: every model Metaforge accepts must
parse here without an `ERROR` node. Metaforge checks that in its own test suite against this
repository's grammar, so a language change lands here first.

## Provenance

Moved files-only (no history) from Metaforge (`integrations/intentumdiff-mfl-parser` and
`grammars/tree-sitter-mfl`), where it was written while dogfooding IntentumDiff and Verlato on
Metaforge models. `provenance.json` pins the SHA-256 of the built component and its sources.

License: MIT.
