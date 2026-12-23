# Third-party notices

Plexus Doctor's own code is under the MIT License (`LICENSE`). This file lists what comes from other projects.

## Files in this repository

| What | Where | License |
| --- | --- | --- |
| Galmuri11 Bold font, Copyright 2019-2025 Lee Minseo (<https://github.com/quiple/galmuri>) | `web/fonts/Galmuri11-Bold.woff2` | SIL Open Font License 1.1, full text in `web/fonts/Galmuri-OFL.md` |

The Plexus logo, icons and pixel-art backgrounds in `web/assets/` were made for the Plexus project. They are copies of
the plexusmc.net artwork and contain no Minecraft textures.

## Rust crates compiled into the WebAssembly module

Versions are in `Cargo.lock`. Where a crate offers a choice, it is used under the MIT License.

| Crates | License |
| --- | --- |
| bumpalo, cfg-if, crc32fast, equivalent, flate2, hashbrown, indexmap, itoa, log, once_cell, regex-lite, serde, serde_core, serde_json, serde_spanned, toml, toml_datetime, toml_edit, wasm-bindgen | MIT OR Apache-2.0 |
| memchr | Unlicense OR MIT |
| miniz_oxide | MIT OR Zlib OR Apache-2.0 |
| adler2 | 0BSD OR MIT OR Apache-2.0 |
| simd-adler32, winnow, zip, zmij | MIT |
| zopfli | Apache-2.0 |

Other entries in `Cargo.lock` are build tools or optional dependencies, under MIT, Apache-2.0 or both; `unicode-ident`
also carries Unicode-3.0. `binaryen` (npm, Apache-2.0) shrinks the module at build time and is not shipped.

## Loaded from a CDN by the page

IBM Plex Sans KR and IBM Plex Mono (SIL Open Font License 1.1), from jsDelivr (`@fontsource` packages). They are not in
this repository.

## Mods used in tests

`tests/fixtures.json` lists download addresses and hashes only. The mod files belong to their authors and are not in
this repository.

## License texts

- Apache License 2.0: <https://www.apache.org/licenses/LICENSE-2.0>
- MIT: <https://opensource.org/license/mit>

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
