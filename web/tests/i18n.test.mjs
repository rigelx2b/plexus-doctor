import { test } from 'node:test';
import assert from 'node:assert/strict';
import { UI, describeIssue, groupIssues } from '../i18n.js';

test('English and Korean have the same keys', () => {
  const en = Object.keys(UI.en).sort();
  const ko = Object.keys(UI.ko).sort();
  assert.deepEqual(en.filter((k) => !UI.ko[k]), []);
  assert.deepEqual(ko.filter((k) => !UI.en[k]), []);
});

const KINDS = [
  'wrong-minecraft', 'forge-and-neoforge', 'mixed-loaders', 'duplicate-mod', 'same-mod-two-loaders', 'missing-dep',
  'dep-other-loader', 'dep-version', 'optional-dep-version', 'declared-conflict', 'known-conflict',
  'client-only-on-server', 'mixin-overwrite-clash', 'mixin-overwrite-other', 'mixin-redirect-clash', 'mixin-shared',
  'broken-jar', 'plugin-in-mods', 'resource-pack-in-mods', 'data-pack-in-mods', 'shader-pack-in-mods', 'optifine',
  'legacy-forge-mod', 'no-metadata', 'metadata-unreadable',
];

test('every issue kind has a title in both languages', () => {
  for (const kind of KINDS) {
    for (const lang of ['en', 'ko']) {
      const issue = { kind, severity: 'warning', files: ['a.jar', 'b.jar'], params: { mod: 'a', dep: 'b', range: '>=1', loader: 'fabric', reason: { en: 'x', ko: 'x' }, places: ['T#m'], owners: ['a'] } };
      const out = describeIssue(lang, issue, { minecraft: '26.3' });
      assert.ok(out.title && !out.title.includes('undefined'), `${lang} ${kind}: ${out.title}`);
    }
  }
});

test('missing dependencies of the same mod are grouped', () => {
  const issues = [
    { kind: 'missing-dep', severity: 'error', files: ['a.jar'], params: { mod: 'a', dep: 'fabric-api', range: '*', loader: 'fabric' } },
    { kind: 'missing-dep', severity: 'error', files: ['b.jar'], params: { mod: 'b', dep: 'fabric-api', range: '*', loader: 'fabric' } },
  ];
  assert.equal(groupIssues(issues).length, 1);
});
