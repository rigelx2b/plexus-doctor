// Plexus Doctor page: language and theme, file picking, running the checker in workers, and showing results.
import { LANGS, t, esc, describeIssue, groupIssues } from '/i18n.js?v=__BUILD__';

const $ = (sel, root = document) => root.querySelector(sel);
const $$ = (sel, root = document) => [...root.querySelectorAll(sel)];

const PLEXUS_SITE = 'https://www.plexusmc.net';
const MC_VERSIONS = [
  '26.3', '26.2', '26.1.2', '26.1.1', '26.1', '1.21.11', '1.21.10', '1.21.9', '1.21.8', '1.21.7', '1.21.6', '1.21.5',
  '1.21.4', '1.21.3', '1.21.2', '1.21.1', '1.21', '1.20.6', '1.20.5', '1.20.4', '1.20.3', '1.20.2', '1.20.1', '1.20',
  '1.19.4', '1.19.2', '1.18.2', '1.16.5', '1.12.2',
];
const MOD_EXT = /\.(jar|zip|litemod)$/i;
const BIG_LOG = 2_000_000;

const state = {
  lang: 'en',
  side: 'client',
  reports: [], // JarReport objects from the last folder
  skipped: 0,
  mods: null, // last mods result { report, ms }
  crash: null, // last crash result { report, ms, withMods }
  view: null, // 'mods' | 'crash'
  log: null, // { name, text } when a big log was opened from a file
  showAllFiles: false,
  filter: '',
};

// ---------------------------------------------------------------- language

function detectLang() {
  if (location.pathname.startsWith('/ko')) return 'ko';
  try {
    const saved = localStorage.getItem('doctor.lang');
    if (LANGS.includes(saved)) return saved;
  } catch (_) {}
  return (navigator.languages || [navigator.language || 'en']).some((l) => String(l).toLowerCase().startsWith('ko')) ? 'ko' : 'en';
}

const plexusUrl = (path = '') => `${PLEXUS_SITE}/${state.lang}/${path}`;

function applyLang(lang, { save = false } = {}) {
  state.lang = lang;
  document.documentElement.lang = lang;
  for (const el of $$('[data-i18n]')) el.textContent = t(lang, el.dataset.i18n);
  for (const el of $$('[data-i18n-attr]')) {
    for (const pair of el.dataset.i18nAttr.split(';')) {
      const [attr, key] = pair.split(':');
      el.setAttribute(attr, t(lang, key));
    }
  }
  for (const el of $$('[data-plexus-link]')) el.href = plexusUrl(el.dataset.plexusLink);
  for (const el of $$('[data-lang]')) el.setAttribute('aria-pressed', String(el.dataset.lang === lang));
  const home = lang === 'ko' ? '/ko/' : '/';
  for (const el of $$('[data-home]')) el.setAttribute('href', home);
  if (location.pathname !== home && (location.pathname === '/' || location.pathname.startsWith('/ko'))) {
    history.replaceState(null, '', home + location.search + location.hash);
  }
  if (save) {
    try {
      localStorage.setItem('doctor.lang', lang);
    } catch (_) {}
  }
  rerender();
}

// ---------------------------------------------------------------- theme

function setTheme(theme) {
  document.documentElement.dataset.theme = theme;
  try {
    localStorage.setItem('doctor.theme', theme);
  } catch (_) {}
}

// ---------------------------------------------------------------- the checker

let modulePromise = null;
const workers = [];
let jobId = 0;
const pending = new Map();

function compileModule() {
  if (!modulePromise) {
    if (typeof WebAssembly !== 'object') return Promise.reject(new Error('no-wasm'));
    const url = '/pkg/doctor_core_bg.wasm?v=__BUILD__';
    modulePromise = (WebAssembly.compileStreaming ? WebAssembly.compileStreaming(fetch(url)) : fetch(url).then((r) => r.arrayBuffer()).then((b) => WebAssembly.compile(b))).catch(
      async () => WebAssembly.compile(await (await fetch(url)).arrayBuffer()),
    );
  }
  return modulePromise;
}

async function getWorkers(n) {
  const module = await compileModule();
  while (workers.length < n) {
    const w = new Worker('/worker.js?v=__BUILD__', { type: 'module' });
    const ready = new Promise((resolve, reject) => {
      const onReady = (e) => {
        if (e.data && e.data.type === 'ready') {
          w.removeEventListener('message', onReady);
          if (e.data.error) reject(new Error(e.data.error));
          else resolve();
        }
      };
      w.addEventListener('message', onReady);
      w.addEventListener('error', (e) => reject(new Error(e.message || 'worker')), { once: true });
    });
    w.addEventListener('message', (e) => {
      const d = e.data;
      if (d && d.id && pending.has(d.id)) {
        pending.get(d.id)(d);
        pending.delete(d.id);
      }
    });
    w.postMessage({ type: 'init', module });
    workers.push({ w, ready });
  }
  await Promise.all(workers.slice(0, n).map((x) => x.ready));
  return workers.slice(0, n).map((x) => x.w);
}

function run(worker, job, transfer = []) {
  const id = ++jobId;
  return new Promise((resolve) => {
    pending.set(id, resolve);
    worker.postMessage({ ...job, id }, transfer);
  });
}

// ---------------------------------------------------------------- results area

const results = () => $('#results');

function showProgress(text, ratio) {
  const el = results();
  el.hidden = false;
  el.innerHTML = `<div class="progress"><span>${esc(text)}</span><div class="bar"><span style="width:${Math.round((ratio || 0) * 100)}%"></span></div></div>`;
}

function showMessage(text) {
  const el = results();
  el.hidden = false;
  el.innerHTML = `<div class="issues"><div class="issue warning"><p>${esc(text)}</p></div></div>`;
}

function failText(e) {
  if (e && e.message === 'no-wasm') return t(state.lang, 'r.noWasm');
  return t(state.lang, 'r.failed', { detail: e && e.message ? e.message : String(e) });
}

function rerender() {
  if (state.view === 'mods' && state.mods) renderMods();
  else if (state.view === 'crash' && state.crash) renderCrash();
}

function scrollToResults() {
  const el = results();
  const top = el.getBoundingClientRect().top + window.scrollY - 72;
  window.scrollTo({ top, behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' });
}

// ---------------------------------------------------------------- mods

function pickModFiles(entries) {
  // entries: [{ file, path }] where path is the path inside the dropped folder ('' for loose files)
  const mods = [];
  let skipped = 0;
  for (const { file } of entries) {
    if (MOD_EXT.test(file.name)) mods.push(file);
    else skipped++;
  }
  return { mods, skipped };
}

async function readDirectory(dir) {
  const children = [];
  const reader = dir.createReader();
  for (;;) {
    const batch = await new Promise((resolve, reject) => reader.readEntries(resolve, reject));
    if (!batch.length) break;
    children.push(...batch);
  }
  return children;
}

const entryFile = (entry) => new Promise((resolve, reject) => entry.file(resolve, reject));

/** A dropped folder: use its mods subfolder if it has one (a whole .minecraft or instance folder), and only the files
 * directly inside, like the loaders do. */
async function filesOfDirectory(dir) {
  const children = await readDirectory(dir);
  const modsDir = children.find((c) => c.isDirectory && c.name.toLowerCase() === 'mods');
  if (modsDir) return filesOfDirectory(modsDir);
  const out = [];
  for (const c of children) if (c.isFile) out.push({ file: await entryFile(c), path: c.fullPath });
  return out;
}

async function filesOfDrop(dataTransfer) {
  const items = [...(dataTransfer.items || [])].filter((i) => i.kind === 'file');
  const entries = items.map((i) => (i.webkitGetAsEntry ? i.webkitGetAsEntry() : null));
  if (entries.length && entries.every(Boolean)) {
    const out = [];
    for (const e of entries) {
      if (e.isDirectory) out.push(...(await filesOfDirectory(e)));
      else out.push({ file: await entryFile(e), path: '' });
    }
    return out;
  }
  return [...(dataTransfer.files || [])].map((file) => ({ file, path: '' }));
}

function filesOfFolderInput(fileList) {
  const all = [...fileList].map((file) => ({ file, parts: (file.webkitRelativePath || file.name).split('/') }));
  const inMods = all.filter((x) => x.parts.length === 3 && x.parts[1].toLowerCase() === 'mods');
  const chosen = inMods.length ? inMods : all.filter((x) => x.parts.length <= 2);
  return chosen.map((x) => ({ file: x.file, path: x.parts.join('/') }));
}

async function checkMods(entries) {
  state.view = 'mods';
  const { mods, skipped } = pickModFiles(entries);
  if (!mods.length) {
    showMessage(t(state.lang, 'r.noFiles'));
    scrollToResults();
    return;
  }
  const started = performance.now();
  showProgress(t(state.lang, 'r.loading'), 0);
  scrollToResults();
  let pool;
  try {
    pool = await getWorkers(Math.max(1, Math.min(4, navigator.hardwareConcurrency || 2, mods.length)));
  } catch (e) {
    showMessage(failText(e));
    return;
  }
  const reports = new Array(mods.length);
  let next = 0;
  let done = 0;
  const lang = state.lang;
  await Promise.all(
    pool.map(async (w) => {
      while (next < mods.length) {
        const i = next++;
        const file = mods[i];
        let bytes;
        try {
          bytes = await file.arrayBuffer();
        } catch (_) {
          bytes = new ArrayBuffer(0);
        }
        const res = await run(w, { type: 'inspect', name: file.name, bytes }, [bytes]);
        try {
          reports[i] = JSON.parse(res.json);
        } catch (_) {
          reports[i] = null;
        }
        done++;
        showProgress(t(lang, 'r.reading1', { done, n: mods.length }), done / mods.length);
      }
    }),
  );
  state.reports = reports.filter(Boolean);
  state.skipped = skipped;
  await analyzeMods(performance.now() - started);
}

function options() {
  return { minecraft: $('#opt-mc').value, side: state.side };
}

async function analyzeMods(readMs = 0) {
  if (!state.reports.length) return;
  const started = performance.now();
  try {
    const [w] = await getWorkers(1);
    const res = await run(w, { type: 'analyze', reports: JSON.stringify(state.reports), options: JSON.stringify(options()) });
    if (!res.ok) throw new Error(res.error);
    const report = JSON.parse(res.json);
    if (report.error) throw new Error(report.error);
    state.mods = { report, ms: readMs + (performance.now() - started) };
    state.view = 'mods';
    addVersions(report.minecraft.candidates.map((c) => c.version));
    renderMods();
  } catch (e) {
    showMessage(failText(e));
  }
}

function addVersions(versions) {
  const select = $('#opt-mc');
  const have = new Set([...select.options].map((o) => o.value));
  for (const v of versions) {
    if (v && !have.has(v)) {
      const o = document.createElement('option');
      o.value = o.textContent = v;
      select.append(o);
      have.add(v);
    }
  }
}

const LOADER_ORDER = ['plexus', 'fabric', 'quilt', 'forge', 'neoforge'];

function tagFor(row) {
  const lang = state.lang;
  if (row.kind === 'mod') {
    const ls = [...row.loaders].sort((a, b) => LOADER_ORDER.indexOf(a) - LOADER_ORDER.indexOf(b));
    const l = ls[0] || 'fabric';
    const label = ls.map((x) => t(lang, 'loader.' + x)).join(' + ');
    return `<span class="tag ${esc(l)}" title="${esc(label)}">${esc(t(lang, 'loader.' + l))}${ls.length > 1 ? '+' : ''}</span>`;
  }
  return `<span class="tag">${esc(t(lang, 'r.kind.' + row.kind))}</span>`;
}

function fileRow(row) {
  const lang = state.lang;
  const m = row.mods[0];
  const name = m ? m.name || m.id : row.file;
  const version = m && m.version ? ` <span class="mono">${esc(m.version)}</span>` : '';
  const bits = [esc(row.file)];
  if (row.bundled) bits.push(esc(t(lang, 'r.bundledN', { n: row.bundled })));
  if (row.mixin_classes) bits.push(esc(t(lang, 'r.mixinN', { n: row.mixin_classes })));
  const status = row.status || 'ok';
  const hay = (row.file + ' ' + row.mods.map((x) => x.name + ' ' + x.id).join(' ')).toLowerCase();
  return `<li class="row ${status === 'ok' ? '' : esc(status)}" data-hay="${esc(hay)}" data-status="${esc(status)}">
    ${tagFor(row)}
    <div class="row-name"><b title="${esc(name)}">${esc(name)}${version}</b><small title="${esc(row.file)}">${bits.join(' · ')}</small></div>
    <span class="state ${esc(status)}">${esc(t(lang, 'r.state.' + status))}</span>
  </li>`;
}

function issueItem(issue, ctx, html) {
  const lang = state.lang;
  const d = html || describeIssue(lang, issue, ctx);
  const files = (issue.files || []).slice(0, 6).map((f) => `<span title="${esc(f)}">${esc(f)}</span>`).join('');
  return `<li class="issue ${esc(issue.severity)}">
    <div class="issue-head"><span class="sev">${esc(t(lang, 'r.sev.' + issue.severity))}</span><h3>${d.title}</h3></div>
    ${d.body ? `<p>${d.body}</p>` : ''}
    ${d.extra || ''}
    ${d.fix ? `<p class="fix">${d.fix}</p>` : ''}
    ${files ? `<div class="files">${files}</div>` : ''}
  </li>`;
}

function plexusCard(title, body, check) {
  const lang = state.lang;
  return `<div class="plexus-card-frame"><div class="plexus-card">
    <img src="/assets/logo.svg" alt="" width="39" height="42">
    <div><h3>${esc(title)}</h3><p>${esc(body)}</p></div>
    <div class="drop-actions" style="margin:0">
      <a class="btn btn-cta" href="${esc(plexusUrl('download/'))}">${esc(t(lang, 'r.plexus.cta'))}</a>
      ${check ? `<a class="btn btn-secondary" href="${esc(plexusUrl('docs/reference/compatibility/'))}">${esc(t(lang, 'r.plexus.check'))}</a>` : ''}
    </div>
  </div></div>`;
}

const ISSUE_LIMIT = 12;

function renderMods() {
  const lang = state.lang;
  const { report, ms } = state.mods;
  const c = report.counts || {};
  const verdict = report.loaders.verdict || 'empty';
  const mc = report.minecraft;
  const issues = groupIssues(report.issues);
  const serious = issues.filter((i) => i.severity !== 'info');
  const notes = issues.filter((i) => i.severity === 'info');
  const errors = serious.filter((i) => i.severity === 'error').length;
  const warnings = serious.length - errors;
  const ctx = { inferred: mc.inferred };

  let sub;
  if (!serious.length) sub = t(lang, 'r.sub.clean');
  else if (errors && warnings) sub = t(lang, 'r.sub.counts', { errors, warnings });
  else if (errors) sub = t(lang, 'r.sub.errors', { errors });
  else sub = t(lang, 'r.sub.warnings', { warnings });

  const meta = [
    `<li>${esc(t(lang, 'r.meta.mc'))} <b>${esc(mc.chosen || t(lang, 'r.meta.mcUnknown'))}</b>${mc.chosen && mc.inferred ? ` (${esc(t(lang, 'r.meta.mcAuto'))})` : ''}</li>`,
    `<li><b>${esc(c.files || 0)}</b> ${esc(t(lang, 'r.meta.files'))}</li>`,
    `<li><b>${esc(c.mods || 0)}</b> ${esc(t(lang, 'r.meta.mods'))}${c.bundled ? ` · <b>${esc(c.bundled)}</b> ${esc(t(lang, 'r.meta.bundled'))}` : ''}</li>`,
    c.mixinClasses ? `<li><b>${esc(c.mixinClasses)}</b> ${esc(t(lang, 'r.meta.mixins'))}</li>` : '',
    `<li>${esc(t(lang, 'r.meta.time'))} <b>${(ms / 1000).toFixed(ms < 10000 ? 1 : 0)}s</b></li>`,
  ].join('');

  const plexusLater = verdict === 'plexus' && mc.chosen && !report.loaders.plexus_supports_version;
  const headline = plexusLater ? t(lang, 'r.verdict.plexusLater', { minecraft: mc.chosen }) : t(lang, 'r.verdict.' + verdict);
  const showPlexus = (verdict === 'plexus' || (report.loaders.mixed && verdict !== 'none')) && !plexusLater;
  const card = showPlexus
    ? plexusCard(
        t(lang, 'r.plexus.title'),
        mc.chosen && report.loaders.plexus_supports_version ? t(lang, 'r.plexus.body', { minecraft: mc.chosen }) : t(lang, 'r.plexus.bodyAny'),
        true,
      )
    : '';

  const shown = serious.slice(0, ISSUE_LIMIT);
  const rest = serious.slice(ISSUE_LIMIT);
  const issueHtml = serious.length
    ? `<ul class="issues">${shown.map((i) => issueItem(i, ctx)).join('')}</ul>` +
      (rest.length
        ? `<details class="box more"><summary>${esc(t(lang, 'r.moreIssues', { n: rest.length }))}</summary><ul class="issues">${rest.map((i) => issueItem(i, ctx)).join('')}</ul></details>`
        : '')
    : `<ul class="issues"><li class="issue ok"><div class="issue-head"><span class="sev">OK</span><h3>${esc(t(lang, 'r.noIssues'))}</h3></div></li></ul>`;
  const notesHtml = notes.length
    ? `<details class="box"><summary>${esc(t(lang, 'r.notes', { n: notes.length }))}</summary><ul class="issues">${notes.map((i) => issueItem(i, ctx)).join('')}</ul></details>`
    : '';
  const skippedHtml = state.skipped ? `<p class="hint">${esc(t(lang, 'r.skipped', { n: state.skipped }))}</p>` : '';

  const hasProblems = report.files.some((f) => f.status !== 'ok');
  const onlyProblems = hasProblems && !state.showAllFiles;

  results().hidden = false;
  results().innerHTML = `
    <div class="verdict">
      <h2>${esc(headline)}</h2>
      <p class="sub">${esc(sub)}</p>
    </div>
    <ul class="meta">${meta}</ul>
    ${card}
    <div class="result-grid">
      <div>
        <h3 class="col-title">${esc(t(lang, 'r.issues'))}</h3>
        ${issueHtml}${notesHtml}${skippedHtml}
      </div>
      <div>
        <h3 class="col-title">${esc(t(lang, 'r.files'))}</h3>
        <div class="filter">
          <input type="search" id="file-filter" placeholder="${esc(t(lang, 'r.filter'))}" aria-label="${esc(t(lang, 'r.filter'))}" value="${esc(state.filter)}">
          ${
            hasProblems
              ? `<div class="seg" role="group"><button type="button" class="seg-btn" data-rows="problems" aria-pressed="${onlyProblems}">${esc(t(lang, 'r.onlyProblems'))}</button><button type="button" class="seg-btn" data-rows="all" aria-pressed="${!onlyProblems}">${esc(t(lang, 'r.allFiles'))}</button></div>`
              : ''
          }
        </div>
        <ul class="rows" id="file-rows">${report.files.map(fileRow).join('')}</ul>
      </div>
    </div>
    <div class="result-actions">
      <button type="button" class="btn btn-secondary" id="copy-summary">${esc(t(lang, 'r.copy'))}</button>
      <button type="button" class="btn btn-ghost" id="check-again">${esc(t(lang, 'r.again'))}</button>
    </div>`;
  filterRows();
}

function filterRows() {
  const q = state.filter.trim().toLowerCase();
  const hasProblems = $$('#file-rows .row').some((r) => r.dataset.status !== 'ok');
  const onlyProblems = hasProblems && !state.showAllFiles && !q;
  for (const r of $$('#file-rows .row')) {
    r.hidden = (q && !r.dataset.hay.includes(q)) || (onlyProblems && r.dataset.status === 'ok');
  }
}

function plain(html) {
  const d = document.createElement('div');
  d.innerHTML = html;
  return d.textContent.replace(/\s+/g, ' ').trim();
}

function summaryText() {
  const lang = state.lang;
  const lines = [];
  if (state.view === 'mods' && state.mods) {
    const { report } = state.mods;
    lines.push(`Plexus Doctor: ${t(lang, 'r.verdict.' + (report.loaders.verdict || 'empty'))}`);
    lines.push(`${t(lang, 'r.meta.mc')} ${report.minecraft.chosen || '?'} · ${report.counts.files} ${t(lang, 'r.meta.files')} · ${report.counts.mods} ${t(lang, 'r.meta.mods')}`);
    for (const i of groupIssues(report.issues)) {
      if (i.severity === 'info') continue;
      const d = describeIssue(lang, i, { inferred: report.minecraft.inferred });
      lines.push(`- [${t(lang, 'r.sev.' + i.severity)}] ${plain(d.title)}${d.fix ? ' → ' + plain(d.fix) : ''}`);
    }
  } else if (state.view === 'crash' && state.crash) {
    const { report } = state.crash;
    const env = report.env;
    lines.push(`Plexus Doctor: ${[env.minecraft, env.loader && env.loader + ' ' + env.loader_version, env.java && 'Java ' + env.java].filter(Boolean).join(' · ')}`);
    for (const f of report.findings) lines.push(`- ${f.title[lang] || f.title.en}${f.fix[lang] || f.fix.en ? ' → ' + (f.fix[lang] || f.fix.en) : ''}`);
    if (report.suspects.length) lines.push(`${t(lang, 'c.suspects')}: ${report.suspects.map((s) => s.name || s.id).join(', ')}`);
  }
  lines.push('https://doctor.plexusmc.net' + (lang === 'ko' ? '/ko/' : '/'));
  return lines.join('\n');
}

// ---------------------------------------------------------------- crash logs

async function readLogFile(file) {
  if (/\.gz$/i.test(file.name) && 'DecompressionStream' in window) {
    const stream = file.stream().pipeThrough(new DecompressionStream('gzip'));
    return new Response(stream).text();
  }
  return file.text();
}

async function openLog(file) {
  const text = await readLogFile(file);
  const area = $('#crash-text');
  if (text.length > BIG_LOG) {
    state.log = { name: file.name, text };
    area.value = `${file.name}\n\n…\n${text.slice(-4000)}`;
    area.dataset.fromFile = area.value;
  } else {
    state.log = null;
    area.value = text;
  }
  await checkCrash();
}

async function checkCrash() {
  const area = $('#crash-text');
  const text = state.log && area.value === area.dataset.fromFile ? state.log.text : area.value;
  if (!text.trim()) {
    state.view = 'crash';
    state.crash = null;
    showMessage(t(state.lang, 'r.emptyLog'));
    return;
  }
  const withMods = $('#crash-with-mods').checked && state.reports.length > 0;
  const started = performance.now();
  showProgress(t(state.lang, 'r.readingLog'), 0.4);
  scrollToResults();
  try {
    const [w] = await getWorkers(1);
    const res = await run(w, { type: 'crash', text, reports: withMods ? JSON.stringify(state.reports) : '[]' });
    if (!res.ok) throw new Error(res.error);
    const report = JSON.parse(res.json);
    if (report.error) throw new Error(report.error);
    state.crash = { report, ms: performance.now() - started, withMods: withMods ? state.reports.length : 0 };
    state.view = 'crash';
    renderCrash();
  } catch (e) {
    showMessage(failText(e));
  }
}

function pick(text) {
  return text ? text[state.lang] || text.en || '' : '';
}

function findingItem(f) {
  const items = (f.items || []).map((x) => `<li><code>${esc(pick(x))}</code></li>`).join('');
  const mods = (f.mods || []).map((m) => `<span>${esc(m)}</span>`).join('');
  return issueItem(
    { severity: f.severity === 'error' || f.severity === 'warning' ? f.severity : 'info', files: [] },
    {},
    {
      title: esc(pick(f.title)),
      body: esc(pick(f.explain)) + (items ? `<ul>${items}</ul>` : ''),
      fix: esc(pick(f.fix)),
      extra: mods ? `<div class="files">${mods}</div>` : '',
    },
  );
}

function renderCrash() {
  const lang = state.lang;
  const { report, withMods } = state.crash;
  const env = report.env;
  const main = report.findings[0];
  const meta = [
    `<li><b>${esc(t(lang, 'c.env.kind.' + (env.kind || 'unknown')))}</b></li>`,
    env.minecraft ? `<li>${esc(t(lang, 'r.meta.mc'))} <b>${esc(env.minecraft)}</b></li>` : '',
    env.loader ? `<li><b>${esc(t(lang, 'loader.' + env.loader))}</b>${env.loader_version ? ' ' + esc(env.loader_version) : ''}</li>` : '',
    env.java ? `<li>${esc(t(lang, 'c.env.java'))} <b>${esc(env.java)}</b></li>` : '',
    env.side ? `<li>${esc(t(lang, 'c.env.' + env.side))}</li>` : '',
    `<li>${esc(t(lang, 'c.env.lines', { n: report.lines }))}${report.truncated ? ' · ' + esc(t(lang, 'c.env.cut')) : ''}</li>`,
  ].join('');

  const findings = report.findings.length
    ? `<h3 class="col-title">${esc(t(lang, 'c.found'))}</h3><ul class="issues">${findingItem(report.findings[0])}</ul>` +
      (report.findings.length > 1
        ? `<h3 class="col-title" style="margin-top:1.4rem">${esc(t(lang, 'c.more'))}</h3><ul class="issues">${report.findings.slice(1).map(findingItem).join('')}</ul>`
        : '')
    : `<ul class="issues"><li class="issue info"><p>${esc(t(lang, 'c.sub.none'))}</p></li></ul>`;

  const codes = report.plexus_codes.length
    ? `<ul class="issues" style="margin-top:.75rem"><li class="issue info"><div class="issue-head"><span class="sev">Plexus</span><h3>${esc(t(lang, 'c.codes'))}</h3></div><p>${esc(t(lang, 'c.codesBody'))}</p><div class="files">${report.plexus_codes.map((x) => `<span>${esc(x)}</span>`).join('')}</div><a class="btn btn-secondary" href="${esc(plexusUrl('docs/reference/error-codes/'))}">${esc(t(lang, 'nav.codes'))}</a></li></ul>`
    : '';

  const top = report.suspects[0] ? report.suspects[0].score : 1;
  const suspects = report.suspects.length
    ? `<ol class="suspects">${report.suspects
        .map(
          (s, i) => `<li class="suspect"><span class="rank">${i + 1}</span>
        <div class="row-name"><b title="${esc(s.name || s.id)}">${esc(s.name || s.id)}</b><small>${[s.file || (s.name && s.name !== s.id ? s.id : ''), ...s.reasons.map((r) => t(lang, 'c.reason.' + r))].filter(Boolean).map(esc).join(' · ')}</small></div>
        <span class="meter" aria-hidden="true"><span style="width:${Math.max(12, Math.round((s.score / top) * 100))}%"></span></span></li>`,
        )
        .join('')}</ol>`
    : `<p class="hint" style="margin-top:0">${esc(t(lang, 'c.suspectsNone'))}</p>`;

  let stack = `<p class="hint" style="margin-top:0">${esc(t(lang, 'c.noError'))}</p>`;
  if (report.exception) {
    const ex = report.exception;
    const head = ex.chain.map((x, i) => `<span class="ex">${i ? 'Caused by: ' : ''}${esc(x.class)}${x.message ? ': ' + esc(x.message) : ''}</span>`).join('\n');
    const frames = ex.frames.map((f) => `  at ${esc(f.text)}${f.owner ? ` <span class="own">[${esc(f.owner)}]</span>` : ''}`).join('\n');
    const more = ex.more_frames ? `\n  … ${esc(t(lang, 'c.moreFrames', { n: ex.more_frames }))}` : '';
    stack = `<pre class="stack">${head}\n${frames}${more}</pre>`;
  }

  const mods = report.mods.length
    ? `<details class="box"><summary>${esc(t(lang, 'c.mods', { n: report.mods.length }))}</summary><div class="files">${report.mods
        .map((m) => `<span title="${esc(m.file || '')}">${esc(m.id)} ${esc(m.version)}</span>`)
        .join('')}</div></details>`
    : '';

  const card = report.plexus_hint ? plexusCard(t(lang, 'c.plexus.title'), t(lang, 'c.plexus.body'), false) : '';

  results().hidden = false;
  results().innerHTML = `
    <div class="verdict">
      <h2>${esc(main ? pick(main.title) : t(lang, 'c.title.none'))}</h2>
      ${withMods ? `<p class="sub">${esc(t(lang, 'c.withMods', { n: withMods }))}</p>` : ''}
    </div>
    <ul class="meta">${meta}</ul>
    ${card}
    <div class="result-grid">
      <div>${findings}${codes}</div>
      <div>
        <h3 class="col-title">${esc(t(lang, 'c.suspects'))}</h3>
        ${suspects}
        <h3 class="col-title" style="margin-top:1.4rem">${esc(t(lang, 'c.error'))}</h3>
        ${stack}
        ${mods}
      </div>
    </div>
    <div class="result-actions">
      <button type="button" class="btn btn-secondary" id="copy-summary">${esc(t(lang, 'r.copy'))}</button>
    </div>`;
}

// ---------------------------------------------------------------- wiring

function selectTab(name) {
  for (const tab of $$('.tab')) {
    const on = tab.id === 'tab-' + name;
    tab.setAttribute('aria-selected', String(on));
    tab.tabIndex = on ? 0 : -1;
    $('#' + tab.getAttribute('aria-controls')).hidden = !on;
  }
}

function setupDrop(el, onFiles, { text = false } = {}) {
  let depth = 0;
  el.addEventListener('dragenter', (e) => {
    e.preventDefault();
    depth++;
    el.classList.add('is-over');
  });
  el.addEventListener('dragover', (e) => {
    e.preventDefault();
    e.dataTransfer.dropEffect = 'copy';
  });
  el.addEventListener('dragleave', () => {
    if (--depth <= 0) {
      depth = 0;
      el.classList.remove('is-over');
    }
  });
  el.addEventListener('drop', async (e) => {
    e.preventDefault();
    e.stopPropagation();
    depth = 0;
    el.classList.remove('is-over');
    if (text && !e.dataTransfer.files.length) {
      const s = e.dataTransfer.getData('text');
      if (s) {
        el.value = s;
        checkCrash();
      }
      return;
    }
    onFiles(await filesOfDrop(e.dataTransfer));
  });
}

function init() {
  const select = $('#opt-mc');
  for (const v of MC_VERSIONS) {
    const o = document.createElement('option');
    o.value = o.textContent = v;
    select.append(o);
  }

  applyLang(detectLang());

  for (const b of $$('[data-lang]')) b.addEventListener('click', () => applyLang(b.dataset.lang, { save: true }));
  $('#theme').addEventListener('click', () => setTheme(document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark'));

  for (const tab of $$('.tab')) {
    tab.addEventListener('click', () => selectTab(tab.id.slice(4)));
    tab.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') {
        const next = tab.id === 'tab-mods' ? 'crash' : 'mods';
        selectTab(next);
        $('#tab-' + next).focus();
        e.preventDefault();
      }
    });
  }

  // Dropping anywhere else must not open the file in the tab.
  window.addEventListener('dragover', (e) => e.preventDefault());
  window.addEventListener('drop', (e) => e.preventDefault());

  const drop = $('#drop-mods');
  setupDrop(drop, (entries) => checkMods(entries));
  drop.addEventListener('click', (e) => {
    if (e.target === drop || e.target.closest('.drop-title, .drop-sub, .drop-art')) $('#input-files').click();
  });
  drop.addEventListener('keydown', (e) => {
    if ((e.key === 'Enter' || e.key === ' ') && e.target === drop) {
      e.preventDefault();
      $('#input-files').click();
    }
  });
  $('#pick-folder').addEventListener('click', () => $('#input-folder').click());
  $('#pick-files').addEventListener('click', () => $('#input-files').click());
  $('#input-folder').addEventListener('change', (e) => {
    const files = filesOfFolderInput(e.target.files);
    e.target.value = '';
    checkMods(files);
  });
  $('#input-files').addEventListener('change', (e) => {
    const files = [...e.target.files].map((file) => ({ file, path: '' }));
    e.target.value = '';
    checkMods(files);
  });

  select.addEventListener('change', () => state.reports.length && analyzeMods());
  for (const b of $$('[data-side]')) {
    b.addEventListener('click', () => {
      state.side = b.dataset.side;
      for (const x of $$('[data-side]')) x.setAttribute('aria-checked', String(x === b));
      if (state.reports.length) analyzeMods();
    });
  }

  const area = $('#crash-text');
  setupDrop(
    area,
    async (entries) => {
      const f = entries.find((x) => /\.(txt|log|gz)$/i.test(x.file.name)) || entries[0];
      if (f) await openLog(f.file);
    },
    { text: true },
  );
  $('#read-crash').addEventListener('click', checkCrash);
  $('#pick-log').addEventListener('click', () => $('#input-log').click());
  $('#input-log').addEventListener('change', async (e) => {
    const f = e.target.files[0];
    e.target.value = '';
    if (f) await openLog(f);
  });
  area.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) checkCrash();
  });

  results().addEventListener('input', (e) => {
    if (e.target.id === 'file-filter') {
      state.filter = e.target.value;
      filterRows();
    }
  });
  results().addEventListener('click', async (e) => {
    const rows = e.target.closest('[data-rows]');
    if (rows) {
      state.showAllFiles = rows.dataset.rows === 'all';
      for (const b of $$('[data-rows]')) b.setAttribute('aria-pressed', String(b === rows));
      filterRows();
    }
    if (e.target.id === 'copy-summary') {
      try {
        await navigator.clipboard.writeText(summaryText());
        e.target.textContent = t(state.lang, 'r.copied');
        setTimeout(() => (e.target.textContent = t(state.lang, 'r.copy')), 1600);
      } catch (_) {}
    }
    if (e.target.id === 'check-again') {
      selectTab('mods');
      $('#tool').scrollIntoView({ behavior: 'smooth', block: 'center' });
      $('#pick-folder').focus({ preventScroll: true });
    }
  });

  // Start compiling the checker while the person finds their folder.
  const warm = () => compileModule().catch(() => {});
  if ('requestIdleCallback' in window) requestIdleCallback(warm, { timeout: 2500 });
  else setTimeout(warm, 1200);
}

if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', init);
else init();

