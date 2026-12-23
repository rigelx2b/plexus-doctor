# Plexus Doctor

**English** · [한국어](#한국어)

Plexus Doctor checks a Minecraft `mods` folder for conflicts and reads crash reports, right in the browser.
Nothing is uploaded: the checker is Rust compiled to WebAssembly and runs on the player's computer.
It lives at **doctor.plexusmc.net**, next to [Plexus Mod Loader](https://www.plexusmc.net).

## What it checks

- **Mods folder:** reads `fabric.mod.json`, `quilt.mod.json`, `META-INF/mods.toml`, `neoforge.mods.toml` and `plexus.mod.json`,
  then reports the Minecraft version the set fits, which loader it needs (including mixed sets that need Plexus),
  missing or wrong-version dependencies, duplicates, declared and known conflicts, client-only mods on a server,
  Mixin `@Overwrite`/`@Redirect` clashes, broken jars and files that do not belong in `mods`.
- **Crash reports and logs:** finds the environment, the root cause of the exception chain, known error patterns
  (45 rules in `rules/crash-rules.json`, English and Korean) and ranks the mods most likely to blame.

## Layout

| Path | What it holds |
| --- | --- |
| `core/` | `doctor-core`, the Rust checker (native and `wasm` feature) |
| `rules/` | Crash rules, known conflicts and the Plexus support table, as JSON |
| `web/` | The static site: HTML, CSS, the UI script, a Web Worker and translations |
| `scripts/` | `build.sh` (WebAssembly + site into `dist/`), `prerender.mjs` (Korean page), `fetch-fixtures.sh` |
| `tests/fixtures.json` | Real mod jars from Maven Central, by URL and SHA-512 (the jars themselves are not committed) |
| `docs/DESIGN.md` | Design notes |

## Build and test

Needs Rust with the `wasm32-unknown-unknown` target, `wasm-bindgen-cli 0.2.100` and Node 20+.

```bash
npm install
npm test                 # cargo tests + web translation tests
bash scripts/fetch-fixtures.sh && cargo test -p doctor-core --test real_mods
npm run build            # writes dist/ (npm run build:local skips the toolchain check)
cargo run --example check -- path/to/mods       # check a folder from the command line
cargo run --example check -- --crash crash.txt  # read a crash report
```

`dist/` is a plain static site. Cloudflare Workers Builds runs `npm run build` (`scripts/cf-build.sh`, which installs Rust and
`wasm-bindgen` first) and `npx wrangler deploy`, which serves `dist/` as static assets (`wrangler.jsonc`).

## License

MIT, see [LICENSE](LICENSE). The Plexus name and logo are not covered by the MIT License.
The Galmuri11 font is under the SIL Open Font License (`web/fonts/Galmuri-OFL.md`). Other third-party parts are listed in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.

---

## 한국어

Plexus Doctor는 마인크래프트 `mods` 폴더의 충돌을 검사하고 크래시 리포트를 읽어 주는 웹 도구입니다.
파일은 어디에도 올라가지 않습니다. 검사기는 Rust를 WebAssembly로 컴파일한 것이고, 플레이어의 컴퓨터에서 실행됩니다.
주소는 **doctor.plexusmc.net**이고, [Plexus 모드 로더](https://www.plexusmc.net/ko/)와 같은 디자인을 씁니다.

- **모드 폴더 검사:** 모드 정보 파일을 읽고, 맞는 마인크래프트 버전, 필요한 로더(로더가 섞이면 Plexus), 빠진 의존 모드와 버전 문제,
  중복, 충돌 선언과 알려진 충돌, 서버에 넣은 클라이언트 전용 모드, Mixin 충돌, 깨진 jar, `mods`에 있으면 안 되는 파일을 알려 줍니다.
- **크래시 로그 해석:** 실행 환경과 예외의 근본 원인을 찾고, 알려진 오류 규칙 45개(`rules/crash-rules.json`, 영어·한국어)로 설명한 뒤,
  원인일 가능성이 큰 모드 순서를 매깁니다.

빌드와 테스트 방법은 위 영어 절과 같습니다.
