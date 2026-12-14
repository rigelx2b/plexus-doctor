// Writes dist/ko/index.html: the same page with the Korean words already in place, so search engines and people
// without JavaScript see Korean at /ko/.
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const dist = process.argv[2];
const { UI } = await import(pathToFileURL(join(process.cwd(), 'web', 'i18n.js')).href);
const ko = UI.ko;
const attr = (s) => s.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;');
const text = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');

let html = readFileSync(join(dist, 'index.html'), 'utf8');
let missing = [];
html = html.replace(/(<([a-z0-9]+)\b[^>]*\bdata-i18n="([^"]+)"[^>]*>)([^<]*)(<\/\2>)/g, (m, open, tag, key, _old, close) => {
  if (!(key in ko)) {
    missing.push(key);
    return m;
  }
  return open + text(ko[key]) + close;
});
html = html.replace(/<[^>]*\bdata-i18n-attr="([^"]+)"[^>]*>/g, (tagText, spec) => {
  for (const pair of spec.split(';')) {
    const [name, key] = pair.split(':');
    if (!(key in ko)) {
      missing.push(key);
      continue;
    }
    tagText = tagText.replace(new RegExp(`\\s${name}="[^"]*"`), ` ${name}="${attr(ko[key])}"`);
  }
  return tagText;
});
html = html
  .replace('<html lang="en"', '<html lang="ko"')
  .replace('<link rel="canonical" href="https://doctor.plexusmc.net/">', '<link rel="canonical" href="https://doctor.plexusmc.net/ko/">')
  .replace(/https:\/\/www\.plexusmc\.net\/en\//g, 'https://www.plexusmc.net/ko/')
  .replace('<a class="brand" href="/"', '<a class="brand" href="/ko/"');
// The data-i18n elements nested inside <title> etc. are covered above; the og:locale is not set on purpose.
if (missing.length) {
  console.error('Missing Korean strings:', [...new Set(missing)].join(', '));
  process.exit(1);
}
mkdirSync(join(dist, 'ko'), { recursive: true });
writeFileSync(join(dist, 'ko', 'index.html'), html);
