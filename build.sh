#!/usr/bin/env bash
# Builds the plugin of this repository for wasm32-unknown-unknown into ./version-control.wasm
# (committed: a Schemify package is a prebuilt module at the repository root, config spec §5;
# Schemify pins it by commit and sha256). Fails if the module reaches 400 KB.
#
# Reproducible: CI rebuilds the modules and fails when a committed one differs. The bytes
# depend only on the sources, Cargo.lock and the toolchain: build in `nix develop` (its
# rust-overlay input pins rustc and rust-lld). Host paths are remapped out of the modules.
#
# Without a rust-lld on the toolchain it links with wasm-ld, re-running itself under
# `nix shell nixpkgs#lld` when wasm-ld is not on PATH either.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
host="$(rustc -vV | sed -n 's/^host: //p')"
pinned="$(sed -n 's/^rust-version = "\(.*\)"/\1/p' "$here/Cargo.toml")"
if ! rustc -V | grep -q "^rustc $pinned\(\.0\)\? "; then
  echo "warning: $(rustc -V) is not the pinned rustc $pinned (nix develop): the modules will" \
    "not match the committed ones byte for byte" >&2
fi
# Unit separator between flags: paths may contain spaces.
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$here=/Version-Control"$'\x1f'"--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"

if [[ ! -x "$(rustc --print sysroot)/lib/rustlib/$host/bin/rust-lld" ]] \
   && [[ -z "${CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER:-}" ]]; then
  if command -v wasm-ld >/dev/null; then
    export CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER=wasm-ld
  else
    exec nix shell nixpkgs#lld -c env CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER=wasm-ld "$0" "$@"
  fi
fi

cargo build --manifest-path "$here/Cargo.toml" --release --target wasm32-unknown-unknown --lib

target="${CARGO_TARGET_DIR:-$here/target}"
wasm="$target/wasm32-unknown-unknown/release/version_control.wasm"
size=$(wc -c <"$wasm")
if (( size >= 400 * 1024 )); then
  echo "error: version-control.wasm is $size bytes (limit 400 KB)" >&2
  exit 1
fi
cp "$wasm" "$here/version-control.wasm"
echo "version-control.wasm $size bytes"
