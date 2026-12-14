# Plexus Doctor 설계 (1차)

주소: **doctor.plexusmc.net**. 마인크래프트 모드 충돌 분석기와 크래시 로그 해석기를 합친 웹 도구입니다.
게임을 띄우지 않고 모드 jar와 로그만 읽어서, 게임을 켜기 전에 문제를 찾고 켠 뒤에 난 크래시의 원인을 알려 줍니다.

## 원칙

- **계산은 브라우저에서.** 분석 코어는 Rust로 짜서 WebAssembly로 빌드합니다. jar와 로그는 서버로 올라가지 않습니다.
- **규칙 기반, AI 호출 없음.** 알려진 크래시 패턴과 모드 충돌 사례는 `rules/*.json`에 두고 코어에 같이 빌드합니다. 쓸 때마다 드는 비용이 없습니다.
- **정적 사이트.** `web/`을 Cloudflare Pages에 그대로 올립니다. 서버 코드 없음.
- **확실한 것과 추정을 구분.** 결과마다 심각도(오류·경고·참고)를 붙이고, Mixin 겹침처럼 실제로 깨지는지 알 수 없는 것은 "가능성"으로만 말합니다.
- **plexusmc.net과 같은 모습.** 같은 색 토큰, Galmuri11 픽셀 글꼴, 계단 모서리 패널, 로더 태그, 낮/밤 배경. 다크·라이트, 영어·한국어 모두 지원.

## 1차 출시 범위

### A. 모드 검사 (jar 끌어다 놓기)

모드 jar 여러 개(또는 mods 폴더 통째로)를 넣으면 jar마다 읽습니다.

| 읽는 것 | 파일 |
|---|---|
| Fabric | `fabric.mod.json` (id, version, depends, recommends, breaks, conflicts, provides, environment, mixins, jars) |
| Quilt | `quilt.mod.json` (`quilt_loader` 아래 같은 정보) |
| Forge | `META-INF/mods.toml`, `META-INF/MANIFEST.MF`의 `MixinConfigs` |
| NeoForge | `META-INF/neoforge.mods.toml` (예전 1.20.x NeoForge는 `mods.toml`의 `neoforge` 의존으로 구분) |
| Plexus 모드 | `plexus.mod.json` |
| 안에 든 jar | Fabric `META-INF/jars/*.jar`, Forge·NeoForge `META-INF/jarjar/*.jar` (한 단계 더 읽어서 "제공하는 모드"에 넣음) |
| Mixin | 설정 json(`package`, `mixins`/`client`/`server`, `refmap`)과 Mixin 클래스 파일의 `@Mixin` 대상, `@Overwrite`·`@Redirect`·`@Inject` 등 대상 메서드 |
| 모드가 아닌 것 | Bukkit/Paper 플러그인(`plugin.yml`), 리소스 팩·셰이더 팩, OptiFine |

검사 항목:

1. **로더 섞임** — 로더가 둘 이상이면 일반 런처로는 못 켠다고 알리고, Plexus로 함께 켤 수 있는 조합인지 안내합니다(Fabric·Quilt + Forge, Fabric·Quilt + NeoForge는 Plexus 지원, Forge + NeoForge는 기본으로 안 됨).
2. **같은 모드 중복** — 같은 id가 두 jar에 있음.
3. **빠진 필수 의존성** — 안에 든 jar와 `provides`까지 따져서.
4. **버전 범위 불일치** — Fabric 식 범위(`>=`, `^`, `~`, `1.20.x`, 여러 개)와 Maven 식 범위(`[1.2,)`).
5. **Minecraft 버전 불일치** — 모드들이 요구하는 Minecraft 버전을 모아 가장 많은 버전을 기준으로 맞지 않는 모드를 알림(사용자가 버전을 고를 수도 있음).
6. **명시된 충돌** — `breaks`, `conflicts`, `type="incompatible"`.
7. **알려진 충돌** — `rules/known-conflicts.json` (예: Sodium과 Embeddium, OptiFine과 Sodium).
8. **Mixin 겹침** — 두 모드가 같은 클래스의 같은 메서드를 `@Overwrite`·`@Redirect` 등으로 바꾸면 충돌 가능성으로 알림. `@Inject`끼리는 참고로만.
9. **서버에 넣은 클라이언트 전용 모드** — "서버용" 선택 시.

### B. 크래시 로그 해석 (붙여 넣기 또는 파일)

`crash-reports/*.txt`, `logs/latest.log`, `debug.log`, 런처 출력.

1. 환경 읽기: Minecraft 버전, 로더와 버전, Java 버전, 로드된 모드 목록.
2. 예외 사슬 정리: 맨 아래 원인(`Caused by:`)과 메시지.
3. **범인 모드 찾기**: 스택 프레임의 jar 이름(`~[sodium.jar%23120!/:?]`), Mixin 처리기 이름(`handler$zza000$sodium$...`), Mixin 오류 문장(`from mod X`), Forge의 `Suspected Mods:`, 그리고 함께 넣은 jar가 있으면 패키지 이름으로 맞춤.
4. **규칙 일치**: `rules/crash-rules.json`의 정규식 규칙(빠진 의존성, Java 버전, 메모리 부족, Mixin 주입 실패, 그래픽 드라이버, 깨진 jar, 중복 모드, 다른 로더용 모드 등). 규칙마다 한국어·영어 설명과 고치는 방법.
5. Plexus 로그면 `PLEXUS-*` 오류 코드를 찾아 Plexus 문서로 연결.

### 결과 화면

plexusmc.net의 "Pre-launch check" 패널 모양을 그대로 씁니다. 모드마다 한 줄(로더 태그, 이름, 상태), 문제는 노란·빨간 줄에 코드와 이유. 로더가 섞였으면 Plexus 안내 카드.

## 구조

```
core/           Rust 분석 코어 (라이브러리 + wasm-bindgen 내보내기)
  src/jar.rs        zip 읽기, 메타데이터 찾기, 안에 든 jar
  src/meta/*.rs     fabric·quilt·forge·neoforge·plexus 파서
  src/version.rs    버전 비교, Fabric·Maven 범위
  src/classfile.rs  클래스 파일에서 Mixin 애노테이션 읽기
  src/mixin.rs      Mixin 설정·대상 수집
  src/analyze.rs    검사 1~9
  src/crash.rs      크래시 로그 해석
  src/wasm.rs       브라우저 진입점 (JSON 입출력)
rules/          crash-rules.json, known-conflicts.json (코어에 include)
web/            정적 사이트 (index.html, app.js, i18n.js, style.css, 그림)
scripts/        build.sh (wasm 빌드 → web/pkg), fetch-fixtures.sh (테스트용 실제 jar)
tests/          실제 jar·로그로 하는 통합 테스트
```

코어 출력은 JSON 하나이고, 화면 글자는 `web/i18n.js`가 코드(`issue.kind`)로 번역합니다. 그래서 언어를 바꿔도 다시 분석하지 않습니다.

## 1차에 넣지 않는 것

- 바이트코드 수준의 Mixin 적용 시뮬레이션(실제 대상 메서드 존재 확인은 게임 jar가 필요해서 제외).
- Modrinth API로 최신 버전·의존성 받아오기(2차 후보, 사용자 동의 버튼으로).
- 모드팩 파일(`.mrpack`, CurseForge zip) 직접 읽기(2차 후보).
