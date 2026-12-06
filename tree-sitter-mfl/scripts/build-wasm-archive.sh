#!/usr/bin/env bash
# Rebuild lib/libtree_sitter_mfl.a (wasm32) after `tree-sitter generate`.
# Needs clang with the wasm32 target and a WASI libc sysroot
# (Debian/Ubuntu: apt-get install clang lld llvm wasi-libc).
set -euo pipefail
cd "$(dirname "$0")/.."
SYSROOT="${WASI_SYSROOT:-/usr}"
OUT="$(mktemp -d)"
clang --target=wasm32-wasi --sysroot="$SYSROOT" -O2 -std=c11 -fvisibility=hidden \
  -I src -c src/parser.c -o "$OUT/parser.o"
mkdir -p lib
rm -f lib/libtree_sitter_mfl.a
llvm-ar rcs lib/libtree_sitter_mfl.a "$OUT/parser.o"
rm -rf "$OUT"
echo "wrote lib/libtree_sitter_mfl.a"
