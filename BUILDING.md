# Building intentumdiff-metaforge-parser

Toolchain: **Rust 1.93.0**; target `wasm32-wasip2`.

```bash
rustup toolchain install 1.93.0
rustup target add wasm32-wasip2

cargo build --release --target wasm32-wasip2   # the component
cargo test                                      # SDK compliance + Tier-B tests
```

The component lands at `target/wasm32-wasip2/release/intentumdiff_metaforge_parser.wasm`.
The SDK dependency is a git dep on
[intentumdiff-plugin-sdk](https://github.com/buchochelliq-labs/intentumdiff-plugin-sdk) pinned by
tag; for a private clone set `CARGO_NET_GIT_FETCH_WITH_CLI=true`. C-backed grammars need a
wasm32 C compiler (clang; CI has it).

## The grammar (`tree-sitter-mfl/`)

`grammar.js` is the source; `src/` is generated and committed. After changing the grammar:

```bash
cd tree-sitter-mfl
npx tree-sitter-cli@0.25 generate      # regenerate src/parser.c and src/node-types.json
npx tree-sitter-cli@0.25 test          # test/corpus
scripts/build-wasm-archive.sh          # rebuild lib/libtree_sitter_mfl.a (clang + wasi-libc)
cargo test
```

The wasm32 archive is committed so the component builds without a wasm C toolchain (the same
convention as the vendored grammar crates under `patches/`). Native builds compile
`src/parser.c` with `cc`.
