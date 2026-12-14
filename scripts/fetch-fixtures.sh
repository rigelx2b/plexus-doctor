#!/usr/bin/env bash
# Downloads the real mod files listed in tests/fixtures.json (Modrinth CDN) into tests/cache/mods and checks their
# SHA-512. Third-party jars are never committed (tests/cache is ignored).
set -euo pipefail
cd "$(dirname "$0")/.."
out=tests/cache/mods
mkdir -p "$out"
jq -r '.mods[] | [.file, .url, .sha512] | @tsv' tests/fixtures.json | while IFS=$'\t' read -r file url sha; do
  dest="$out/$file"
  if [[ -f $dest ]] && [[ $(sha512sum "$dest" | cut -d' ' -f1) == "$sha" ]]; then continue; fi
  curl -fsSL --retry 3 -A "plexus-doctor-tests" -o "$dest.part" "$url"
  got=$(sha512sum "$dest.part" | cut -d' ' -f1)
  if [[ $got != "$sha" ]]; then echo "hash mismatch: $file" >&2; rm -f "$dest.part"; exit 1; fi
  mv "$dest.part" "$dest"
  echo "$file"
done
