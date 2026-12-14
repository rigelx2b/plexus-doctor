#!/usr/bin/env bash
# Builds the analysis core to WebAssembly into web/pkg and the site into dist/.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build -p doctor-core --release --target wasm32-unknown-unknown --features wasm
wasm-bindgen --target web --no-typescript --out-dir web/pkg target/wasm32-unknown-unknown/release/doctor_core.wasm
# Shrink the module (binaryen from npm; about half the size).
node node_modules/binaryen/bin/wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
  --enable-mutable-globals web/pkg/doctor_core_bg.wasm -o web/pkg/doctor_core_bg.wasm
rm -rf dist
mkdir -p dist
cp -R web/. dist/
rm -rf dist/tests
# Cache-busting: stamp asset URLs with the build id.
id=$(date -u +%Y%m%d%H%M%S)
find dist \( -name '*.html' -o -name '*.js' \) -print0 | xargs -0 sed -i "s/__BUILD__/$id/g"
node scripts/prerender.mjs dist
# Allow the one inline script (theme before first paint) by its hash.
hash=$(python3 - <<'PY'
import re, hashlib, base64
html = open('dist/index.html', encoding='utf-8').read()
body = re.search(r'<script>(.*?)</script>', html, re.S).group(1)
print(base64.b64encode(hashlib.sha256(body.encode()).digest()).decode())
PY
)
sed -i "s|__THEME_HASH__|$hash|" dist/_headers
echo "built $id: $(du -sh dist | cut -f1), wasm $(du -h dist/pkg/doctor_core_bg.wasm | cut -f1)"
