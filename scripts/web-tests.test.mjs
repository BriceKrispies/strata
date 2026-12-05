// Every web test file is run (scripts/web-tests.mjs): the list is read from the directory, and the
// scripts that run web tests take it rather than a list of their own.
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { test } from 'node:test';
import { webTestFiles } from './web-tests.mjs';

const root = resolve(import.meta.dirname, '..');

test('the web test list is every test file of web/test', () => {
  const files = readdirSync(resolve(root, 'web/test')).filter((f) => f.endsWith('.test.js'));
  assert.equal(webTestFiles().length, files.length);
  assert.ok(webTestFiles().includes('web/test/record-rules.test.js'));
});

test('no script names web test files of its own', () => {
  for (const script of ['package.json', 'scripts/spec-gate.mjs', 'scripts/test-tiers.mjs', 'scripts/test-changed.mjs']) {
    const text = readFileSync(resolve(root, script), 'utf8');
    assert.doesNotMatch(text, /web\/test\/[a-z-]+\.test\.js/, `${script} names a web test file; take webTestFiles() instead`);
  }
});
