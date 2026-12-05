// The web application's test files: every `web/test/*.test.js`, in one place. `npm run test:web`,
// the specification gate, the routine tier and the changed-files run all take this list, so a test
// file is run by all of them once it exists, and none can be left out by a list kept by hand.
//
//   node scripts/web-tests.mjs   runs them (what `npm run test:web` does)
import { spawnSync } from 'node:child_process';
import { readdirSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(import.meta.dirname, '..');

/** The web test files, relative to the repository root, in a fixed order. */
export function webTestFiles(root = ROOT) {
  return readdirSync(join(root, 'web', 'test'))
    .filter((f) => f.endsWith('.test.js'))
    .sort()
    .map((f) => `web/test/${f}`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const done = spawnSync(process.execPath, ['--test', ...webTestFiles()], { cwd: ROOT, stdio: 'inherit' });
  process.exit(done.status ?? 1);
}
