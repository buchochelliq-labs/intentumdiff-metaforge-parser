# intentumdiff-metaforge-parser

IntentumDiff parser plugin for MFL, the Metaforge modelling language (`.mfl`). It is a
full-parse WebAssembly component (`wasm32-wasip2`) built on the plugin SDK, with the MFL
tree-sitter grammar in `grammar/tree-sitter-mfl`.

## What it emits

- Every `block` (`schema`, `entity`, `attribute`, `index`, …) is labelled with its dot-qualified
  name (`kernel.users.email`) and has the enclosing block as `parent_type`.
- Assignments (`type = text`) are labelled by their key, carry the value as a child, and have the
  enclosing block as `parent_type`.
- Comments are trivia.

## Build

```bash
cargo build --release --target wasm32-wasip2
cargo test
```

## Use it with the IntentumDiff CLI

Stage the component as `mfl_parser.wasm` next to this manifest, then pass the directory with
`--wasm-dir`:

```json
{"schema_version":1,"parsers":{"mfl":{"extensions":[".mfl"],"plugin_id":"mfl","wasm":"mfl_parser.wasm"}},"extension_index":{".mfl":"mfl"},"components":[]}
```

```bash
cp target/wasm32-wasip2/release/intentumdiff_metaforge_parser.wasm <dir>/mfl_parser.wasm
intentumdiff git <repo> --json --wasm-dir <dir>
```

## Provenance

Moved from buchochelliq-labs/metaforge (`integrations/intentumdiff-mfl-parser` and
`grammars/tree-sitter-mfl`, branch `claude/dazzling-bell-xxczvq` at `c8791e4`). The moved
plugin emits byte-identical trees to the original on every fixture model.
