#!/usr/bin/env bash
# Build command for Cloudflare Workers Builds (`npm run build`).
# The build image has no Rust toolchain, so install a minimal one and the
# wasm-bindgen CLI that matches Cargo.lock, then run the normal site build.
set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --profile minimal --default-toolchain stable --target wasm32-unknown-unknown
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
else
  rustup target add wasm32-unknown-unknown
fi

WB=0.2.100
if ! wasm-bindgen --version 2>/dev/null | grep -q " $WB"; then
  dir=$(mktemp -d)
  name="wasm-bindgen-$WB-x86_64-unknown-linux-musl"
  curl -sSfL "https://github.com/rustwasm/wasm-bindgen/releases/download/$WB/$name.tar.gz" | tar -xz -C "$dir"
  export PATH="$dir/$name:$PATH"
fi

[ -d node_modules/binaryen ] || npm ci
bash scripts/build.sh
