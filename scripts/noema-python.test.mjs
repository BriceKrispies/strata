// The Python tests of the Noema translation tools (noema/core) and the emitter suite
// (noema/pipeline/emit), run from `npm run test:scripts`. Before this file they were run by hand, so a
// change to speed.py, swap.py or check.py could break its tests unseen (docs/design/noema-swap-in.md,
// "Adopting Noema #29").
//
// Each module runs with `python3 -m unittest` (standard library only). Every test_*.py of the two
// directories runs here unless SLOW lists it with the reason, so a new test is never left out by
// accident; a SLOW entry that names no file fails. Without python3 every test is reported as skipped
// with the reason, never passed.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readdirSync } from 'node:fs';
import { join, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '..');
const python = process.platform === 'win32' ? 'python' : 'python3';
const probe = spawnSync(python, ['--version'], { encoding: 'utf8' });
const skip = probe.status === 0 ? false : `${python} is not on the path; the Noema tools' Python tests cannot run`;

// directory (relative to the checkout) -> [working directory, module prefix]: the emitter suite's tests
// import its modules as the package `emit`, so they run from noema/pipeline.
const DIRS = {
  'noema/core': ['noema/core', ''],
  'noema/pipeline/emit': ['noema/pipeline', 'emit.'],
};

// Run by hand or by the gate that owns them, not here (test:scripts takes about 12 s).
const SLOW = {
  'noema/pipeline/emit/test_check_parity.py': 'regenerates the generate area per seeded case, about 40 s each',
  'noema/pipeline/emit/test_check_parity_surfaces.py': 'regenerates every surface area, about 90 s',
  'noema/pipeline/emit/test_no_doc_notes.py': 'loads the whole native specification several times and runs the WG-7255 converters, about 80 s',
};

function testFiles(dir) {
  return readdirSync(join(root, dir)).filter((f) => /^test_.*\.py$/.test(f)).sort();
}

for (const [dir, [cwd, prefix]] of Object.entries(DIRS)) {
  for (const file of testFiles(dir)) {
    const path = `${dir}/${file}`;
    if (SLOW[path]) continue;
    test(`python: ${path}`, { skip }, () => {
      const module = prefix + file.replace(/\.py$/, '');
      const r = spawnSync(python, ['-m', 'unittest', module], { cwd: join(root, cwd), encoding: 'utf8', timeout: 120_000 });
      assert.equal(r.status, 0, `${python} -m unittest ${module} (in ${cwd}) failed:\n${(r.stderr || '').slice(-4000)}${r.error ? String(r.error) : ''}`);
      assert.match(r.stderr, /\nOK\b/, `${module}: unittest reported no OK:\n${r.stderr.slice(-2000)}`);
      assert.doesNotMatch(r.stderr, /\nRan 0 tests/, `${module} ran no test`);
    });
  }
}

test('every Python test file of the Noema tools is run here or listed as slow with its reason', () => {
  const all = Object.keys(DIRS).flatMap((dir) => testFiles(dir).map((f) => `${dir}/${f}`));
  for (const path of Object.keys(SLOW)) assert.ok(all.includes(path), `SLOW names ${path}, which does not exist`);
  const run = all.filter((p) => !SLOW[p]);
  assert.ok(run.length >= 7, `only ${run.length} Python test files run: ${run.join(', ')}`);
});
