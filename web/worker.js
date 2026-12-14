// Runs the checker (WebAssembly) off the page's main thread. The page sends the compiled module once, then jobs.
import init, { inspect_jar, analyze, analyze_crash } from '/pkg/doctor_core.js?v=__BUILD__';

let module = null;
let ready = null;

function start() {
  ready = init({ module_or_path: module });
  return ready;
}

self.onmessage = async (event) => {
  const job = event.data;
  if (job.type === 'init') {
    module = job.module;
    try {
      await start();
      self.postMessage({ type: 'ready' });
    } catch (e) {
      self.postMessage({ type: 'ready', error: String(e && e.message ? e.message : e) });
    }
    return;
  }
  await ready;
  try {
    let json;
    if (job.type === 'inspect') json = inspect_jar(job.name, new Uint8Array(job.bytes));
    else if (job.type === 'analyze') json = analyze(job.reports, job.options);
    else if (job.type === 'crash') json = analyze_crash(job.text, job.reports);
    self.postMessage({ id: job.id, ok: true, json });
  } catch (e) {
    // A panic leaves the WebAssembly instance unusable: start a fresh one for the next job.
    const message = String(e && e.message ? e.message : e);
    let fallback = null;
    try {
      await start();
      if (job.type === 'inspect') fallback = inspect_jar(job.name, new Uint8Array(0));
    } catch (_) {
      // nothing more to try
    }
    self.postMessage({ id: job.id, ok: false, error: message, json: fallback });
  }
};
