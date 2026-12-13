#!/bin/sh
# Cargo hashes klint's version into its build file names, so every release left a full stale copy in target/.
version() { git show "$1:crates/klint-rs/Cargo.toml" 2>/dev/null | grep -m1 '^version'; }

[ "$(version "$1")" = "$(version "$2")" ] && exit 0
command -v cargo >/dev/null || exit 0
cargo clean -p klint-rs || echo "klint: cargo clean failed; target/ keeps a stale build" >&2
