// Words on the page, in English and Korean. The checker (Rust/WebAssembly) reports what it found as a kind and
// parameters; the sentences are built here so both languages stay in one place.

export const LANGS = ['en', 'ko'];

export const UI = {
  en: {
    'meta.title': 'Plexus Doctor: Minecraft mod conflict checker and crash log reader',
    'meta.description':
      'Drop your mods folder or a crash log. Plexus Doctor finds missing dependencies, duplicate mods, wrong versions, Mixin clashes and the mod behind a crash, right in your browser. Your files never leave your computer.',
    'nav.skip': 'Skip to the checker',
    'nav.plexus': 'Plexus Mod Loader',
    'nav.codes': 'Error codes',
    'nav.discord': 'Discord',
    'nav.language': 'Language',
    'nav.theme': 'Switch light or dark mode',
    'hero.eyebrow': 'Free · runs in your browser',
    'hero.title1': "Why won't my",
    'hero.title2': 'modpack start?',
    'hero.lead':
      'Drop your mods folder or paste a crash log. Plexus Doctor finds missing dependencies, duplicate mods, wrong Minecraft versions, mods that patch the same code, and the mod behind a crash.',
    'hero.chip1': 'Files never leave your computer',
    'hero.chip2': 'Fabric, Quilt, Forge, NeoForge',
    'hero.chip3': 'No account, no AI, no upload',
    'tool.label': 'What to check',
    'tool.tabMods': 'Check mods',
    'tool.tabCrash': 'Read a crash log',
    'tool.dropModsAria': 'Drop your mods folder or jar files here, or press Enter to choose files',
    'tool.dropMods': 'Drop your mods folder here',
    'tool.dropModsSub': 'or .jar and .zip files from it',
    'tool.pickFolder': 'Choose folder',
    'tool.pickFiles': 'Choose files',
    'tool.minecraft': 'Minecraft',
    'tool.auto': 'Work it out',
    'tool.side': 'Where it runs',
    'tool.client': 'My game',
    'tool.server': 'A server',
    'tool.whereMods': 'Where is it?',
    'tool.whereModsPath': '.minecraft/mods',
    'tool.whereModsTail': ", or your launcher's instance folder → mods.",
    'tool.pasteLabel': 'Crash log or crash report',
    'tool.pastePlaceholder': 'Paste a crash report (crash-reports/crash-….txt) or logs/latest.log here, or drop the file.',
    'tool.readCrash': 'Read the log',
    'tool.pickLog': 'Open a log file',
    'tool.crashWithMods': 'Also use the mods I checked',
    'tool.whereLogs': 'Where is it?',
    'tool.or': 'or',
    'tool.privacy': 'Your files are read by this page on your computer. Nothing is uploaded.',
    'about.title': 'What it checks',
    'about.c1t': 'Before you launch',
    'about.c1':
      "Missing or wrong-version dependencies, the same mod twice, mods for another Minecraft version, mods for another loader, mods that say they don't work together, and known bad pairs like Sodium with Embeddium.",
    'about.c2t': 'Inside the mods',
    'about.c2':
      'Plexus Doctor reads each mod’s Mixins, the patches mods make to the game, and points out two mods that overwrite or redirect the same code.',
    'about.c3t': 'After a crash',
    'about.c3': 'Paste a crash report or latest.log. You get the likely cause in plain words, the mods most likely behind it, and what to try first.',
    'about.c4t': 'Private by design',
    'about.c4': 'The checker is WebAssembly that runs in this tab. There is no server to upload to, no account and no tracking of your files.',
    'promo.title': 'Fabric and Forge mods in one game',
    'promo.body':
      'Plexus Mod Loader runs Fabric, Quilt, Forge and NeoForge mods together, and tells you in plain words which mods it left out and why. Plexus Doctor is made by the same team.',
    'promo.cta': 'Get Plexus',
    'footer.made': 'Plexus Doctor is part of',
    'footer.report': 'Report a wrong result on Discord',
    'footer.support': 'Support the project',

    // Results
    'r.reading': 'Reading {n} files…',
    'r.reading1': 'Reading {done} of {n} files…',
    'r.readingLog': 'Reading the log…',
    'r.loading': 'Starting the checker…',
    'r.noFiles': 'No .jar or .zip files were found there. Drop the mods folder itself, or the files inside it.',
    'r.skipped': '{n} files were skipped because they are turned off (.disabled) or are not mods.',
    'r.failed': 'The checker stopped: {detail}',
    'r.noWasm': 'This browser can’t run the checker (it needs WebAssembly). Try a current Chrome, Edge, Firefox or Safari.',
    'r.emptyLog': 'Paste a crash report or log first.',
    'r.verdict.fabric': 'A Fabric modpack',
    'r.verdict.quilt': 'A Quilt modpack',
    'r.verdict.forge': 'A Forge modpack',
    'r.verdict.neoforge': 'A NeoForge modpack',
    'r.verdict.plexus': 'Mixed loaders: this set needs Plexus',
    'r.verdict.none': 'No loader can run this set',
    'r.verdict.plexusLater': 'Mixed loaders: no loader runs this set on Minecraft {minecraft} yet',
    'r.verdict.empty': 'No mods found',
    'r.verdict.plexusOnly': 'Plexus mods',
    'r.sub.clean': 'No problems found. If the game still crashes, read the crash log in the other tab.',
    'r.sub.counts': '{errors} to fix, {warnings} to check.',
    'r.sub.errors': '{errors} to fix.',
    'r.sub.warnings': '{warnings} to check.',
    'r.meta.mc': 'Minecraft',
    'r.meta.mcAuto': 'worked out',
    'r.meta.mcUnknown': 'not known',
    'r.meta.files': 'files',
    'r.meta.mods': 'mods',
    'r.meta.bundled': 'inside other mods',
    'r.meta.mixins': 'Mixin classes',
    'r.meta.time': 'read in',
    'r.issues': 'What to fix',
    'r.files': 'Files',
    'r.filter': 'Find a file or mod',
    'r.onlyProblems': 'Only problems',
    'r.allFiles': 'All files',
    'r.notes': 'Notes ({n})',
    'r.moreIssues': 'Show {n} more',
    'r.noIssues': 'Nothing to fix.',
    'r.copy': 'Copy summary',
    'r.copied': 'Copied',
    'r.again': 'Check other files',
    'r.mcWrong': 'Plexus Doctor worked out Minecraft {minecraft} from your other mods. If that’s wrong, choose your version above and check again.',
    'r.sev.error': 'Fix',
    'r.sev.warning': 'Check',
    'r.sev.info': 'Note',
    'r.state.ok': 'OK',
    'r.state.warning': 'Check',
    'r.state.error': 'Problem',
    'r.kind.library': 'Library',
    'r.kind.plugin': 'Plugin',
    'r.kind.resource-pack': 'Resource pack',
    'r.kind.shader-pack': 'Shaders',
    'r.kind.data-pack': 'Data pack',
    'r.kind.optifine': 'OptiFine',
    'r.kind.no-metadata': 'Unknown',
    'r.kind.broken': 'Damaged',
    'r.bundledN': '+{n} inside',
    'r.mixinN': '{n} Mixins',
    'r.plexus.title': 'Plexus Mod Loader runs these together',
    'r.plexus.body': 'Fabric, Quilt, Forge and NeoForge mods in one game on Minecraft {minecraft}. Mods it can’t run are left out with a reason, instead of a crash.',
    'r.plexus.bodyAny': 'Fabric, Quilt, Forge and NeoForge mods in one game. Mods it can’t run are left out with a reason, instead of a crash.',
    'r.plexus.cta': 'Get Plexus',
    'r.plexus.check': 'See what Plexus runs',

    // Crash results
    'c.title.none': 'No known cause found in this log',
    'c.sub.none':
      'Plexus Doctor didn’t recognise the error. The suspects and the error below are still the best place to start. If you pasted latest.log, try the crash report from crash-reports, or the other way round.',
    'c.found': 'Likely cause',
    'c.more': 'Other things in the log',
    'c.suspects': 'Mods most likely involved',
    'c.suspectsNone': 'No mod stands out in this log.',
    'c.error': 'The error',
    'c.noError': 'No Java error was found in this text.',
    'c.moreFrames': '{n} more lines',
    'c.mods': 'Mods in the log ({n})',
    'c.env.kind.crash-report': 'Crash report',
    'c.env.kind.log': 'Game log',
    'c.env.kind.jvm-crash': 'Java crash (hs_err)',
    'c.env.kind.unknown': 'Text',
    'c.env.java': 'Java',
    'c.env.client': 'Game',
    'c.env.server': 'Server',
    'c.env.lines': '{n} lines',
    'c.env.cut': 'only the last part was read',
    'c.codes': 'Plexus error codes in this log',
    'c.codesBody': 'Plexus explains each code on its error code page:',
    'c.reason.rule': 'named in the error',
    'c.reason.named-by-loader': 'named by the loader',
    'c.reason.suspected-by-forge': 'Forge suspects it',
    'c.reason.mixin-handler': 'its Mixin is in the error',
    'c.reason.mixin-in-stack': 'its Mixin is in the stack',
    'c.reason.top-frame': 'its code is at the top of the error',
    'c.reason.stack-frame': 'its code is in the error',
    'c.withMods': 'Matched against the {n} mods you checked.',
    'c.plexus.title': 'Mixing Fabric and Forge mods?',
    'c.plexus.body': 'This log shows mods for one loader failing on another. Plexus Mod Loader runs Fabric, Quilt, Forge and NeoForge mods together.',

    'fam.fabric': 'Fabric/Quilt',
    'fam.forge': 'Forge',
    'fam.neoforge': 'NeoForge',
    'loader.fabric': 'Fabric',
    'loader.quilt': 'Quilt',
    'loader.forge': 'Forge',
    'loader.neoforge': 'NeoForge',
    'loader.plexus': 'Plexus',
  },

  ko: {
    'meta.title': 'Plexus Doctor: 마인크래프트 모드 충돌 검사와 크래시 로그 해석',
    'meta.description':
      'mods 폴더나 크래시 로그를 넣으면 빠진 선행 모드, 중복 모드, 버전 문제, Mixin 충돌, 튕긴 원인 모드를 브라우저 안에서 찾아 줘요. 파일은 내 컴퓨터 밖으로 나가지 않아요.',
    'nav.skip': '검사기로 바로 가기',
    'nav.plexus': 'Plexus 모드 로더',
    'nav.codes': '오류 코드',
    'nav.discord': '디스코드',
    'nav.language': '언어',
    'nav.theme': '밝은 화면/어두운 화면 바꾸기',
    'hero.eyebrow': '무료 · 브라우저에서 실행',
    'hero.title1': '모드팩이 왜',
    'hero.title2': '안 켜질까요?',
    'hero.lead':
      'mods 폴더를 넣거나 크래시 로그를 붙여 넣으세요. 빠진 선행 모드, 중복 모드, 맞지 않는 마인크래프트 버전, 같은 코드를 고치는 모드, 게임을 튕기게 한 모드를 찾아 드려요.',
    'hero.chip1': '파일이 밖으로 나가지 않아요',
    'hero.chip2': 'Fabric, Quilt, Forge, NeoForge',
    'hero.chip3': '가입·AI·업로드 없음',
    'tool.label': '검사할 것',
    'tool.tabMods': '모드 검사',
    'tool.tabCrash': '크래시 로그 읽기',
    'tool.dropModsAria': 'mods 폴더나 jar 파일을 여기에 놓거나, Enter를 눌러 파일을 고르세요',
    'tool.dropMods': 'mods 폴더를 여기에 놓으세요',
    'tool.dropModsSub': '폴더 안의 .jar, .zip 파일도 돼요',
    'tool.pickFolder': '폴더 고르기',
    'tool.pickFiles': '파일 고르기',
    'tool.minecraft': '마인크래프트',
    'tool.auto': '자동으로 알아내기',
    'tool.side': '실행할 곳',
    'tool.client': '내 게임',
    'tool.server': '서버',
    'tool.whereMods': '어디 있나요?',
    'tool.whereModsPath': '.minecraft/mods',
    'tool.whereModsTail': ' 폴더예요. 런처를 쓰면 인스턴스 폴더 → mods예요.',
    'tool.pasteLabel': '크래시 로그나 크래시 리포트',
    'tool.pastePlaceholder': '크래시 리포트(crash-reports/crash-….txt)나 logs/latest.log 내용을 붙여 넣거나, 파일을 여기에 놓으세요.',
    'tool.readCrash': '로그 읽기',
    'tool.pickLog': '로그 파일 열기',
    'tool.crashWithMods': '검사한 모드 목록도 함께 쓰기',
    'tool.whereLogs': '어디 있나요?',
    'tool.or': '또는',
    'tool.privacy': '파일은 내 컴퓨터에서 이 페이지가 읽어요. 아무것도 업로드하지 않아요.',
    'about.title': '이런 걸 검사해요',
    'about.c1t': '실행하기 전에',
    'about.c1':
      '빠졌거나 버전이 맞지 않는 선행 모드, 두 번 들어간 모드, 다른 마인크래프트 버전용 모드, 다른 로더용 모드, 서로 같이 쓰면 안 된다고 적힌 모드, Sodium과 Embeddium처럼 잘 알려진 충돌 조합을 찾아요.',
    'about.c2t': '모드 속까지',
    'about.c2': '모드가 게임 코드를 고치는 방식인 Mixin을 하나하나 읽어서, 같은 코드를 덮어쓰거나 가로채는 두 모드를 짚어 드려요.',
    'about.c3t': '튕긴 뒤에',
    'about.c3': '크래시 리포트나 latest.log를 붙여 넣으면 원인을 쉬운 말로 설명하고, 가장 의심되는 모드와 먼저 해 볼 일을 알려 드려요.',
    'about.c4t': '처음부터 비공개',
    'about.c4': '검사기는 이 탭 안에서 돌아가는 WebAssembly예요. 업로드할 서버도, 계정도 없고, 파일을 추적하지도 않아요.',
    'promo.title': 'Fabric 모드와 Forge 모드를 한 게임에서',
    'promo.body':
      'Plexus 모드 로더는 Fabric, Quilt, Forge, NeoForge 모드를 함께 실행하고, 실행하지 못한 모드와 그 이유를 쉬운 말로 알려 줘요. Plexus Doctor도 같은 팀이 만들어요.',
    'promo.cta': 'Plexus 받기',
    'footer.made': '만든 팀:',
    'footer.report': '결과가 틀렸다면 디스코드로 알려 주세요',
    'footer.support': '프로젝트 후원하기',

    'r.reading': '파일 {n}개를 읽는 중…',
    'r.reading1': '파일 {n}개 중 {done}개 읽음…',
    'r.readingLog': '로그를 읽는 중…',
    'r.loading': '검사기를 준비하는 중…',
    'r.noFiles': '.jar나 .zip 파일을 찾지 못했어요. mods 폴더 자체나 그 안의 파일을 넣어 주세요.',
    'r.skipped': '꺼 둔 모드(.disabled)나 모드가 아닌 파일 {n}개는 건너뛰었어요.',
    'r.failed': '검사기가 멈췄어요: {detail}',
    'r.noWasm': '이 브라우저에서는 검사기를 실행할 수 없어요(WebAssembly 필요). 최신 Chrome, Edge, Firefox, Safari에서 열어 주세요.',
    'r.emptyLog': '크래시 리포트나 로그를 먼저 붙여 넣어 주세요.',
    'r.verdict.fabric': 'Fabric 모드팩이에요',
    'r.verdict.quilt': 'Quilt 모드팩이에요',
    'r.verdict.forge': 'Forge 모드팩이에요',
    'r.verdict.neoforge': 'NeoForge 모드팩이에요',
    'r.verdict.plexus': '로더가 섞여 있어서 Plexus가 필요해요',
    'r.verdict.none': '이 조합을 실행할 로더가 없어요',
    'r.verdict.plexusLater': '로더가 섞여 있는데, 마인크래프트 {minecraft}에서 이 조합을 실행할 로더는 아직 없어요',
    'r.verdict.empty': '모드를 찾지 못했어요',
    'r.verdict.plexusOnly': 'Plexus 모드',
    'r.sub.clean': '문제를 찾지 못했어요. 그래도 게임이 튕긴다면 옆 탭에서 크래시 로그를 읽어 보세요.',
    'r.sub.counts': '고칠 것 {errors}개, 확인할 것 {warnings}개.',
    'r.sub.errors': '고칠 것 {errors}개.',
    'r.sub.warnings': '확인할 것 {warnings}개.',
    'r.meta.mc': '마인크래프트',
    'r.meta.mcAuto': '자동',
    'r.meta.mcUnknown': '알 수 없음',
    'r.meta.files': '파일',
    'r.meta.mods': '모드',
    'r.meta.bundled': '다른 모드 안에 포함',
    'r.meta.mixins': 'Mixin 클래스',
    'r.meta.time': '읽은 시간',
    'r.issues': '고칠 것',
    'r.files': '파일',
    'r.filter': '파일이나 모드 찾기',
    'r.onlyProblems': '문제만',
    'r.allFiles': '전체',
    'r.notes': '참고 ({n})',
    'r.moreIssues': '{n}개 더 보기',
    'r.noIssues': '고칠 게 없어요.',
    'r.copy': '요약 복사',
    'r.copied': '복사했어요',
    'r.again': '다른 파일 검사',
    'r.mcWrong': '다른 모드들을 보고 마인크래프트 {minecraft}로 판단했어요. 틀렸다면 위에서 버전을 고르고 다시 검사하세요.',
    'r.sev.error': '고치기',
    'r.sev.warning': '확인',
    'r.sev.info': '참고',
    'r.state.ok': '정상',
    'r.state.warning': '확인',
    'r.state.error': '문제',
    'r.kind.library': '라이브러리',
    'r.kind.plugin': '플러그인',
    'r.kind.resource-pack': '리소스팩',
    'r.kind.shader-pack': '셰이더',
    'r.kind.data-pack': '데이터팩',
    'r.kind.optifine': 'OptiFine',
    'r.kind.no-metadata': '알 수 없음',
    'r.kind.broken': '손상됨',
    'r.bundledN': '+포함 {n}개',
    'r.mixinN': 'Mixin {n}개',
    'r.plexus.title': 'Plexus 모드 로더는 이 모드들을 함께 실행해요',
    'r.plexus.body': '마인크래프트 {minecraft}에서 Fabric, Quilt, Forge, NeoForge 모드를 한 게임에서 실행해요. 실행할 수 없는 모드는 튕기는 대신 이유와 함께 빼 줘요.',
    'r.plexus.bodyAny': 'Fabric, Quilt, Forge, NeoForge 모드를 한 게임에서 실행해요. 실행할 수 없는 모드는 튕기는 대신 이유와 함께 빼 줘요.',
    'r.plexus.cta': 'Plexus 받기',
    'r.plexus.check': 'Plexus 지원 범위 보기',

    'c.title.none': '이 로그에서 알려진 원인을 찾지 못했어요',
    'c.sub.none':
      '처음 보는 오류예요. 아래 의심 모드와 오류 내용부터 살펴보세요. latest.log를 넣었다면 crash-reports의 크래시 리포트를, 반대라면 latest.log를 넣어 보세요.',
    'c.found': '가장 유력한 원인',
    'c.more': '로그에서 함께 찾은 것',
    'c.suspects': '관련 있을 가능성이 큰 모드',
    'c.suspectsNone': '이 로그에서 눈에 띄는 모드가 없어요.',
    'c.error': '오류 내용',
    'c.noError': '이 글에서 Java 오류를 찾지 못했어요.',
    'c.moreFrames': '{n}줄 더 있음',
    'c.mods': '로그에 나온 모드 ({n})',
    'c.env.kind.crash-report': '크래시 리포트',
    'c.env.kind.log': '게임 로그',
    'c.env.kind.jvm-crash': 'Java 크래시(hs_err)',
    'c.env.kind.unknown': '텍스트',
    'c.env.java': 'Java',
    'c.env.client': '게임',
    'c.env.server': '서버',
    'c.env.lines': '{n}줄',
    'c.env.cut': '마지막 부분만 읽음',
    'c.codes': '로그에 나온 Plexus 오류 코드',
    'c.codesBody': '코드마다 뜻은 Plexus 오류 코드 페이지에 있어요:',
    'c.reason.rule': '오류에 이름이 나옴',
    'c.reason.named-by-loader': '로더가 이름을 적음',
    'c.reason.suspected-by-forge': 'Forge가 의심함',
    'c.reason.mixin-handler': '오류 속에 이 모드의 Mixin이 있음',
    'c.reason.mixin-in-stack': '스택에 이 모드의 Mixin이 있음',
    'c.reason.top-frame': '오류 맨 위에 이 모드 코드가 있음',
    'c.reason.stack-frame': '오류 속에 이 모드 코드가 있음',
    'c.withMods': '검사한 모드 {n}개와 맞춰 봤어요.',
    'c.plexus.title': 'Fabric 모드와 Forge 모드를 섞어 쓰고 있나요?',
    'c.plexus.body': '이 로그에는 한 로더용 모드가 다른 로더에서 실패한 흔적이 있어요. Plexus 모드 로더는 Fabric, Quilt, Forge, NeoForge 모드를 함께 실행해요.',

    'fam.fabric': 'Fabric/Quilt',
    'fam.forge': 'Forge',
    'fam.neoforge': 'NeoForge',
    'loader.fabric': 'Fabric',
    'loader.quilt': 'Quilt',
    'loader.forge': 'Forge',
    'loader.neoforge': 'NeoForge',
    'loader.plexus': 'Plexus',
  },
};

export function esc(s) {
  return String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]);
}

/** Plain-text string with {name} filled in (values are not escaped: use for text nodes and attributes only). */
export function t(lang, key, vars) {
  let s = UI[lang]?.[key] ?? UI.en[key] ?? key;
  if (vars) s = s.replace(/\{(\w+)\}/g, (m, k) => (k in vars ? String(vars[k]) : m));
  return s;
}

/** The same with every value escaped and wrapped, for building HTML. */
export function th(lang, key, vars) {
  const safe = {};
  for (const k in vars || {}) safe[k] = vars[k] && vars[k].__html ? vars[k].__html : esc(vars[k]);
  return t(lang, key, safe);
}

const html = (s) => ({ __html: s });
const b = (s) => `<b>${esc(s)}</b>`;
const c = (s) => `<code>${esc(s)}</code>`;

function list(lang, items, wrap = b) {
  const xs = items.filter((x) => x !== undefined && x !== null && x !== '').map(wrap);
  if (xs.length <= 1) return xs.join('');
  if (lang === 'ko') return xs.join(', ');
  return xs.slice(0, -1).join(', ') + ' and ' + xs[xs.length - 1];
}

const LOADER_NAMES = { fabric: 'Fabric', quilt: 'Quilt', forge: 'Forge', neoforge: 'NeoForge', plexus: 'Plexus' };
const loaderName = (l) => LOADER_NAMES[l] || l;
const famName = (lang, f) => t(lang, 'fam.' + f);

/** "net.minecraft.client.renderer.LevelRenderer" + "renderLevel(...)V" → "LevelRenderer.renderLevel". */
export function shortPlace(p) {
  const cls = String(p.class || '').split(/[./]/).pop();
  const method = String(p.method || '').split('(')[0];
  return method ? `${cls}.${method}` : cls;
}

function places(issue) {
  const ps = issue.params.places || [];
  if (!ps.length) return '';
  return '<ul>' + ps.map((p) => `<li><code title="${esc(p.class + ' ' + p.method)}">${esc(shortPlace(p))}</code></li>`).join('') + '</ul>';
}

/**
 * Builds the sentences for one issue from the checker. Returns { title, body, fix, extra } as HTML.
 * ctx: { inferred: bool } from the report.
 */
export function describeIssue(lang, issue, ctx = {}) {
  const p = issue.params || {};
  const ko = lang === 'ko';
  const r = (s) => (s ? ' ' + c(s) : '');
  switch (issue.kind) {
    case 'wrong-minecraft':
      return {
        title: ko ? `다른 마인크래프트 버전용 모드예요: ${b(p.mod)}` : `${b(p.mod)} is made for another Minecraft version`,
        body: ko
          ? `이 모드는 마인크래프트 ${c(p.range)}를 요구하는데, 지금 모드들은 ${b(p.minecraft)}용이에요.`
          : `It asks for Minecraft ${c(p.range)}, and this set of mods is for ${b(p.minecraft)}.`,
        fix: ko ? `${b(p.mod)}의 ${esc(p.minecraft)}용 버전을 받거나 빼 주세요.` : `Download the ${esc(p.minecraft)} version of ${b(p.mod)}, or take it out.`,
        extra: ctx.inferred ? `<p>${th(lang, 'r.mcWrong', { minecraft: p.minecraft })}</p>` : '',
      };
    case 'forge-and-neoforge':
      return {
        title: ko ? 'Forge 모드와 NeoForge 모드는 같이 실행할 수 없어요' : "Forge and NeoForge mods can't run together",
        body: ko
          ? `Forge 모드 ${esc(p.forge)}개와 NeoForge 모드 ${esc(p.neoforge)}개가 있어요. 둘을 한 게임에서 실행하는 로더는 없어요. Plexus도 마찬가지예요.`
          : `There are ${esc(p.forge)} Forge mods and ${esc(p.neoforge)} NeoForge mods. No loader runs both in one game, Plexus included.`,
        fix: ko
          ? '한쪽만 남기세요. 많은 모드가 Forge판과 NeoForge판을 둘 다 내니, 남길 쪽 버전으로 바꿔 받으세요.'
          : 'Keep one side. Many mods ship both a Forge and a NeoForge build, so swap the rest for the side you keep.',
      };
    case 'mixed-loaders': {
      const fams = list(lang, (p.families || []).map((f) => famName(lang, f)));
      let body;
      if (p.plexusSupports) {
        body = ko
          ? `Fabric, Forge, NeoForge는 각자 자기 모드만 실행해요. Plexus 모드 로더는 마인크래프트 ${b(p.minecraft)}에서 이 모드들을 함께 실행해요.`
          : `Fabric Loader, Forge and NeoForge each run only their own mods. Plexus Mod Loader runs these together on Minecraft ${b(p.minecraft)}.`;
      } else if (p.minecraft) {
        body = ko
          ? `Fabric, Forge, NeoForge는 각자 자기 모드만 실행해요. Plexus 모드 로더는 아직 마인크래프트 ${b(p.minecraft)}를 지원하지 않아요.`
          : `Fabric Loader, Forge and NeoForge each run only their own mods, and Plexus Mod Loader doesn't support Minecraft ${b(p.minecraft)} yet.`;
      } else {
        body = ko
          ? 'Fabric, Forge, NeoForge는 각자 자기 모드만 실행해요. Plexus 모드 로더는 이 모드들을 함께 실행할 수 있어요.'
          : 'Fabric Loader, Forge and NeoForge each run only their own mods. Plexus Mod Loader can run them together.';
      }
      if (p.neoforgeMissing)
        body += ko ? ' 다만 1.20.1에는 NeoForge가 없어서 NeoForge 모드는 실행할 수 없어요.' : ' NeoForge has no release for 1.20.1, though, so the NeoForge mods can’t run there.';
      if (p.quiltLimited)
        body += ko ? ` Quilt 모드는 ${esc(p.minecraft)}에서 일부 제한이 있어요.` : ` Quilt mods run with some limits on ${esc(p.minecraft)}.`;
      return {
        title: ko ? `${fams} 모드가 섞여 있어요` : `Mods for ${fams} are mixed`,
        body,
        fix:
          p.plexusSupports || !p.minecraft
            ? ko
              ? 'Plexus 모드 로더로 실행하거나, 한 로더용 모드만 남기세요.'
              : 'Run them with Plexus Mod Loader, or keep only one loader’s mods.'
            : ko
              ? '한 로더용 모드만 남기세요.'
              : 'Keep only one loader’s mods.',
      };
    }
    case 'duplicate-mod': {
      const n = (p.versions || []).length;
      return {
        title: ko ? `같은 모드가 ${n}번 들어 있어요: ${b(p.mod)}` : `${b(p.mod)} is in the folder ${n} times`,
        body: ko
          ? `버전: ${list(lang, p.versions || [], c)}. 같은 모드가 두 번 있으면 로더가 시작을 멈춰요.`
          : `Versions: ${list(lang, p.versions || [], c)}. The loader stops when the same mod is there twice.`,
        fix: ko ? '가장 새 파일만 남기고 나머지는 지우세요.' : 'Keep the newest file and delete the others.',
      };
    }
    case 'same-mod-two-loaders':
      return {
        title: ko ? `두 로더용 파일이 같이 있어요: ${b(p.mod)}` : `${b(p.mod)} is here for two loaders`,
        body: ko
          ? `${list(lang, (p.loaders || []).map(loaderName))}용 파일이 모두 있어요(${list(lang, p.versions || [], c)}). 하나만 있으면 돼요.`
          : `You have its ${list(lang, (p.loaders || []).map(loaderName))} builds (${list(lang, p.versions || [], c)}). Only one is needed.`,
        fix: ko ? '실행할 로더에 맞는 파일 하나만 남기세요.' : 'Keep the build for the loader you play with.',
      };
    case 'missing-dep': {
      const owners = p.owners && p.owners.length > 1 ? p.owners : [p.mod];
      const who = list(lang, owners);
      if (p.fabricApi) {
        return {
          title: ko ? 'Fabric API가 없어요' : 'Fabric API is missing',
          body: ko ? `${who}에 Fabric API가 필요해요.` : `${who} ${owners.length > 1 ? 'need' : 'needs'} Fabric API.`,
          fix: ko
            ? '마인크래프트 버전에 맞는 Fabric API를 Modrinth나 CurseForge에서 받아 mods 폴더에 넣으세요. Fabric API는 파일 하나에 모든 모듈이 들어 있어요.'
            : 'Download Fabric API for your Minecraft version from Modrinth or CurseForge and put it in the mods folder. It’s one file with every module in it.',
          extra: p.modules && p.modules.length ? `<p class="small">${ko ? '요구한 모듈' : 'Modules asked for'}: ${list(lang, p.modules.slice(0, 12), c)}</p>` : '',
        };
      }
      return {
        title: ko ? `필요한 모드가 없어요: ${b(p.dep)}` : `${b(p.dep)} is missing`,
        body: ko
          ? `${who}에 ${b(p.dep)}${r(p.range)}가 필요한데 폴더에 없어요.`
          : `${who} ${owners.length > 1 ? 'need' : 'needs'} ${b(p.dep)}${r(p.range)}, and no file in the folder provides it.`,
        fix: ko
          ? `${loaderName(p.loader)}용 ${esc(p.dep)}를 Modrinth나 CurseForge에서 받아 mods 폴더에 넣으세요. 이름은 모드 ID라서 페이지 이름과 조금 다를 수 있어요.`
          : `Download the ${loaderName(p.loader)} build of ${esc(p.dep)} from Modrinth or CurseForge and put it in the mods folder. This is the mod’s ID, so its page may use a slightly different name.`,
      };
    }
    case 'dep-other-loader':
      return {
        title: ko ? `${b(p.mod)}에 ${loaderName(p.loader)}용 ${b(p.dep)}가 필요해요` : `${b(p.mod)} needs the ${loaderName(p.loader)} build of ${b(p.dep)}`,
        body: ko
          ? `${esc(p.dep)} 파일은 있지만 ${loaderName(p.otherLoader)}용이에요(${c(p.otherFile)}).`
          : `There is a ${esc(p.dep)} file, but it’s the ${loaderName(p.otherLoader)} build (${c(p.otherFile)}).`,
        fix: ko ? `${loaderName(p.loader)}용 ${esc(p.dep)}도 받아 넣으세요.` : `Add the ${loaderName(p.loader)} build of ${esc(p.dep)} as well.`,
      };
    case 'dep-version':
      return {
        title: ko ? `${b(p.mod)}에 맞지 않는 버전이에요: ${b(p.depName)}` : `${b(p.mod)} needs another version of ${b(p.depName)}`,
        body: ko ? `필요한 버전은 ${c(p.range)}인데, 지금 있는 건 ${c(p.found)}예요.` : `It asks for ${c(p.range)}, and you have ${c(p.found)}.`,
        fix: ko ? `${esc(p.depName)}를 그 범위의 버전으로 바꾸세요.` : `Swap ${esc(p.depName)} for a version in that range.`,
      };
    case 'optional-dep-version':
      return {
        title: ko ? `${b(p.mod)}와 버전이 맞지 않아요: ${b(p.depName)}` : `${b(p.mod)} works with another version of ${b(p.depName)}`,
        body: ko
          ? `${esc(p.mod)}는 ${esc(p.depName)} ${c(p.range)}와 함께 동작하는데, 지금은 ${c(p.found)}예요. 없어도 되는 모드지만, 버전이 다르면 둘을 잇는 기능이 깨질 수 있어요.`
          : `It works with ${esc(p.depName)} ${c(p.range)}, and you have ${c(p.found)}. It’s optional, but the wrong version can break the features that use both.`,
        fix: ko ? '둘 중 하나를 맞는 버전으로 바꾸세요.' : 'Update one of the two so the versions match.',
      };
    case 'declared-conflict':
      return {
        title: ko ? `같이 쓰면 안 되는 모드예요: ${b(p.mod)}, ${b(p.other)}` : `${b(p.mod)} says it doesn't work with ${b(p.other)}`,
        body: p.hard
          ? ko
            ? `${esc(p.mod)}는 ${esc(p.other)}${r(p.range)}와 호환되지 않는다고 적어 뒀어요. 그래서 로더가 시작을 거부해요.`
            : `${esc(p.mod)} marks ${esc(p.other)}${r(p.range)} as incompatible, so the loader won’t start with both.`
          : ko
            ? `${esc(p.mod)}는 ${esc(p.other)}${r(p.range)}와 같이 쓰면 문제가 생긴다고 경고해요.`
            : `${esc(p.mod)} warns that ${esc(p.other)}${r(p.range)} causes problems with it.`,
        fix: ko ? '둘 중 하나를 빼세요.' : 'Take one of the two out.',
      };
    case 'known-conflict': {
      const reason = p.reason ? p.reason[lang] || p.reason.en : '';
      return {
        title: ko ? `같이 쓰면 튕기는 조합이에요: ${b(p.a)}, ${b(p.b)}` : `${b(p.a)} and ${b(p.b)} don't work together`,
        body: esc(reason),
        fix: '',
      };
    }
    case 'client-only-on-server':
      return {
        title: ko ? `클라이언트 전용 모드예요: ${b(p.mod)}` : `${b(p.mod)} only runs in the game, not on a server`,
        body: ko
          ? '게임 화면이나 조작을 바꾸는 모드라 서버에서는 아무 일도 하지 않거나 서버 시작을 막아요.'
          : 'It changes the screen or controls, so on a server it does nothing or stops the server from starting.',
        fix: ko ? '서버의 mods 폴더에서 빼세요. 플레이어는 자기 게임에 그대로 두면 돼요.' : 'Take it out of the server’s mods folder. Players keep it in their own game.',
      };
    case 'mixin-overwrite-clash':
      return {
        title: ko ? `같은 게임 코드를 둘 다 덮어써요: ${b(p.a)}, ${b(p.b)}` : `${b(p.a)} and ${b(p.b)} overwrite the same game code`,
        body:
          (ko
            ? '두 모드가 아래 메서드를 통째로 바꿔요. 하나만 적용될 수 있어서 한쪽 기능이 깨지거나 게임이 켜지지 않아요.'
            : 'Both replace the methods below outright. Only one replacement can win, so one mod breaks or the game doesn’t start.') + places(issue),
        fix: ko
          ? '두 모드 페이지에서 호환성 안내를 확인하고 둘 다 최신으로 바꿔 보세요. 그래도 안 되면 하나를 빼세요.'
          : 'Check both mods’ pages for a compatibility note and update both. If it still fails, take one out.',
      };
    case 'mixin-overwrite-other':
      return {
        title: ko ? `한 모드가 다른 모드의 수정을 지울 수 있어요: ${b(p.a)}, ${b(p.b)}` : `${b(p.a)} and ${b(p.b)}: one overwrites code the other changes`,
        body:
          (ko
            ? '한 모드가 아래 메서드를 통째로 바꾸고, 다른 모드는 같은 메서드에 코드를 끼워 넣어요. 순서에 따라 끼워 넣은 쪽 기능이 빠지거나 게임이 튕겨요.'
            : 'One of them replaces the methods below outright, and the other adds code to the same methods. Depending on the order, the added code is lost or the game crashes.') +
          places(issue),
        fix: ko ? '게임이 정상이면 그대로 둬도 돼요. 이상하면 둘 다 최신으로 바꾸거나 하나를 빼 보세요.' : 'If the game works, you can leave it. If something is off, update both or try without one.',
      };
    case 'mixin-redirect-clash':
      return {
        title: ko ? `같은 호출을 둘 다 가로채요: ${b(p.a)}, ${b(p.b)}` : `${b(p.a)} and ${b(p.b)} redirect the same call`,
        body:
          (ko
            ? '두 모드가 아래 메서드 안의 같은 호출을 각자 바꾸려 해요. 둘 다 적용될 수 없어서 Mixin이 게임을 멈추는 경우가 많아요.'
            : 'Both try to replace the same call inside the methods below. Both can’t apply, and Mixin often stops the game when this happens.') + places(issue),
        fix: ko ? '둘 다 최신 버전으로 바꿔 보세요. 그래도 튕기면 하나를 빼세요.' : 'Update both. If it still crashes, take one out.',
      };
    case 'mixin-shared': {
      const pairs = p.pairs || [];
      return {
        title: ko ? `같은 메서드를 고치는 모드 쌍 ${esc(p.total)}개` : `${esc(p.total)} pairs of mods change the same methods`,
        body:
          (ko
            ? '흔한 일이고 대개 괜찮아요. 게임이 튕기면 이 쌍부터 의심해 보세요.'
            : 'That’s common and usually fine. If the game crashes, look at these pairs first.') +
          '<ul>' +
          pairs.map((x) => `<li>${b(x.a)} · ${b(x.b)}: ${ko ? `메서드 ${esc(x.methods)}개` : `${esc(x.methods)} method${x.methods === 1 ? '' : 's'}`}</li>`).join('') +
          '</ul>',
        fix: '',
      };
    }
    case 'broken-jar':
      return {
        title: ko ? '손상된 파일이에요' : 'This file is damaged',
        body: ko ? '읽을 수 있는 jar나 zip이 아니에요. 내려받다가 끊긴 경우가 많아요.' : 'It isn’t a readable jar or zip. The download most likely stopped halfway.',
        fix: ko ? '다시 내려받으세요.' : 'Download it again.',
      };
    case 'plugin-in-mods':
      return {
        title: ko ? `모드가 아니라 서버 플러그인이에요${p.name ? ': ' + b(p.name) : ''}` : `${p.name ? b(p.name) + ' is' : 'This is'} a server plugin, not a mod`,
        body: ko
          ? 'Paper, Spigot, Velocity 같은 플러그인 서버용 파일이에요. 모드 로더는 이 파일을 무시하거나 거부해요.'
          : 'It’s for plugin servers like Paper, Spigot or Velocity. Mod loaders ignore or reject it.',
        fix: ko ? 'mods 폴더에서 빼세요. 플러그인 서버라면 plugins 폴더에 넣어요.' : 'Move it out of mods. On a plugin server it goes in the plugins folder.',
      };
    case 'resource-pack-in-mods':
      return {
        title: ko ? 'mods 폴더에 리소스팩이 있어요' : 'A resource pack is in the mods folder',
        body: ko ? '리소스팩은 mods 폴더에서는 적용되지 않아요.' : 'Resource packs don’t load from the mods folder.',
        fix: ko ? `${c('resourcepacks')} 폴더로 옮기세요.` : `Move it to the ${c('resourcepacks')} folder.`,
      };
    case 'data-pack-in-mods':
      return {
        title: ko ? 'mods 폴더에 데이터팩이 있어요' : 'A data pack is in the mods folder',
        body: ko ? '데이터팩은 mods 폴더에서는 적용되지 않아요.' : 'Data packs don’t load from the mods folder.',
        fix: ko ? `월드의 ${c('datapacks')} 폴더(saves/월드 이름/datapacks)로 옮기세요.` : `Move it to the world’s ${c('datapacks')} folder (saves/<world>/datapacks).`,
      };
    case 'shader-pack-in-mods':
      return {
        title: ko ? 'mods 폴더에 셰이더팩이 있어요' : 'A shader pack is in the mods folder',
        body: ko ? '셰이더팩은 Iris나 OptiFine이 shaderpacks 폴더에서 읽어요.' : 'Iris or OptiFine read shader packs from the shaderpacks folder.',
        fix: ko ? `${c('shaderpacks')} 폴더로 옮기세요.` : `Move it to the ${c('shaderpacks')} folder.`,
      };
    case 'optifine':
      return p.fabric
        ? {
            title: ko ? 'OptiFine은 Fabric에서 그냥은 돌아가지 않아요' : 'OptiFine doesn’t run on Fabric by itself',
            body: ko
              ? 'Fabric에서는 OptiFabric이 따로 필요하고, 많은 모드와 충돌해요. Sodium과 Iris를 쓰면 같은 일을 하면서 대부분의 모드와 잘 맞아요.'
              : 'On Fabric it needs OptiFabric as well, and it clashes with many mods. Sodium with Iris does the same job and works with most mods.',
            fix: ko ? 'OptiFine을 빼고 Sodium과 Iris를 쓰는 걸 추천해요.' : 'We suggest taking OptiFine out and using Sodium and Iris.',
          }
        : {
            title: ko ? 'OptiFine이 들어 있어요' : 'OptiFine is in the folder',
            body: ko ? 'OptiFine은 게임 코드를 많이 바꿔서 여러 모드와 충돌해요.' : 'OptiFine changes a lot of game code and clashes with many mods.',
            fix: ko ? '게임이 튕기면 OptiFine을 빼고 먼저 실행해 보세요.' : 'If the game crashes, try without OptiFine first.',
          };
    case 'legacy-forge-mod':
      return {
        title: ko ? '옛 Forge(1.12.2 이하)용 모드예요' : 'This is a mod for old Forge (1.12.2 or earlier)',
        body: ko ? '1.13 이전 방식(mcmod.info)이라 지금 로더로는 실행할 수 없어요.' : 'It uses the format from before 1.13 (mcmod.info). Current loaders can’t run it.',
        fix: ko ? '지금 마인크래프트 버전에 맞는 판을 찾거나 빼세요.' : 'Find a version for your Minecraft, or take it out.',
      };
    case 'no-metadata':
      return {
        title: ko ? '모드 정보가 없는 jar예요' : 'This jar has no mod information',
        body: ko
          ? '코드는 있지만 fabric.mod.json이나 mods.toml 같은 모드 정보 파일이 없어서 로더가 모드로 읽지 않아요. 다른 모드가 쓰는 라이브러리이거나, 이 도구가 모르는 로더용일 수 있어요.'
          : 'It has code but no fabric.mod.json, mods.toml or other mod file, so loaders won’t load it as a mod. It may be a library another mod uses, or a mod for a loader this tool doesn’t know.',
        fix: ko ? '직접 넣은 파일이 아니라면 어디서 왔는지 확인해 보세요.' : 'If you didn’t add it on purpose, check where it came from.',
      };
    case 'metadata-unreadable':
      return {
        title: ko ? '모드 정보를 읽지 못했어요' : 'Plexus Doctor couldn’t read this mod’s information',
        body: p.detail ? c(p.detail) : '',
        fix: ko ? '게임에서도 이 파일 때문에 오류가 나면 다시 내려받으세요.' : 'If the game also complains about this file, download it again.',
      };
    default:
      return { title: esc(issue.kind), body: c(JSON.stringify(p)), fix: '' };
  }
}

/** Merges "X needs Fabric API" / "X needs Y" from several mods into one issue per missing mod. */
export function groupIssues(issues) {
  const out = [];
  const byDep = new Map();
  for (const i of issues) {
    if (i.kind !== 'missing-dep') {
      out.push(i);
      continue;
    }
    const key = (i.params.fabricApi ? 'fabric-api' : i.params.dep) + '|' + i.params.loader + '|' + (i.params.fabricApi ? '' : i.params.range);
    const seen = byDep.get(key);
    if (seen) {
      seen.params.owners.push(i.params.mod);
      for (const f of i.files) if (!seen.files.includes(f)) seen.files.push(f);
      for (const m of i.params.modules || []) if (!seen.params.modules.includes(m)) seen.params.modules.push(m);
    } else {
      const copy = { ...i, files: [...i.files], params: { ...i.params, owners: [i.params.mod], modules: [...(i.params.modules || [])] } };
      byDep.set(key, copy);
      out.push(copy);
    }
  }
  return out;
}
