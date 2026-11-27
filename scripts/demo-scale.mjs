// Demo 1 (D-8707): refused before, instant and proven after.
//
//   npm run demo:scale                    load the XLarge corpus once, then start the stack
//   node scripts/demo-scale.mjs --fresh   load it again
//
// The corpus (crates/corpus, about a million records at --scale xlarge) is loaded into the
// Fieldnotes tenant, created from tenants/fieldnotes so the desk works on it, with the report of
// crates/corpus/src/reports.rs declared before any record: its summaries are kept by every commit
// from the first. The load is checked by a recount of every summary, then the stack starts
// (scripts/dev.mjs --no-vite) on the loaded database. Sign in as admin / strata-dev-admin and open
// Desk, then Reports.
//
// Nothing is fetched from the network: cargo runs offline (CARGO_NET_OFFLINE) on the crates already
// in its cache, and the frontend is built locally.
//
// Options: --scale tiny|small|medium|large|xlarge (default xlarge), --seed N, --count TYPE=N (repeatable),
// --db PATH (default var/demo-scale/strata.db, which must be under var/), --fresh, --load-only,
// --backend-port N, --bff-port N, --no-build (passed to dev.mjs).
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { basename, dirname, extname, isAbsolute, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const flag = (name) => args.includes(`--${name}`);
const option = (name, fallback) => {
  const at = args.indexOf(`--${name}`);
  return at >= 0 && args[at + 1] ? args[at + 1] : fallback;
};
const options = (name) => args.flatMap((a, i) => (a === `--${name}` && args[i + 1] ? [args[i + 1]] : []));

const scale = option('scale', 'xlarge');
const seed = option('seed', '1');
const counts = options('count');
const db = resolve(root, option('db', 'var/demo-scale/strata.db'));
const tenantFiles = join(dirname(db), `${basename(db, extname(db))}-tenants`);
const marker = join(dirname(db), 'demo-scale.json');
const exe = process.platform === 'win32' ? '.exe' : '';
const offline = { ...process.env, CARGO_NET_OFFLINE: 'true' };

const insideVar = (path) => {
  const rel = relative(join(root, 'var'), path);
  return rel !== '' && !rel.startsWith('..') && !isAbsolute(rel);
};
if (!insideVar(db)) {
  console.error(`demo-scale: --db must be under ${join(root, 'var')}`);
  process.exit(1);
}

function run(command, commandArgs, what) {
  const started = Date.now();
  const done = spawnSync(command, commandArgs, { cwd: root, env: offline, stdio: 'inherit' });
  if (done.status !== 0) {
    console.error(`demo-scale: ${what} failed`);
    process.exit(done.status ?? 1);
  }
  return (Date.now() - started) / 1000;
}

const wanted = { scale, seed, counts };
const held = existsSync(marker) ? JSON.parse(readFileSync(marker, 'utf8')) : null;
const same = held && JSON.stringify(held.wanted) === JSON.stringify(wanted);

if (flag('fresh') || !same || !existsSync(db)) {
  for (const suffix of ['', '-wal', '-shm']) rmSync(`${db}${suffix}`, { force: true });
  rmSync(tenantFiles, { recursive: true, force: true });
  rmSync(marker, { force: true });
  mkdirSync(dirname(db), { recursive: true });
  console.log('Building the corpus loader (release)…');
  run('cargo', ['build', '--release', '-q', '-p', 'strata-corpus'], 'building the corpus loader');
  const corpus = join(root, 'target', 'release', `strata-corpus${exe}`);
  const store = `sqlite:${db}`;
  console.log(`Loading the corpus at scale ${scale} into ${relative(root, db)}…`);
  const loadSeconds = run(
    corpus,
    ['build', '--scale', scale, '--seed', seed, '--store', store, '--base', 'tenants/fieldnotes', '--report', '--lenient', ...counts.flatMap((c) => ['--count', c])],
    'loading the corpus',
  );
  console.log('Recounting every summary from every order…');
  const recountSeconds = run(corpus, ['recount', '--store', store, '--base', 'tenants/fieldnotes'], 'the recount');
  writeFileSync(marker, JSON.stringify({ wanted, loadSeconds, recountSeconds, at: new Date().toISOString() }, null, 2));
  console.log(`Loaded in ${loadSeconds.toFixed(0)} s; the summaries equal their recount (${recountSeconds.toFixed(1)} s).`);
} else {
  console.log(`Using the corpus already loaded in ${relative(root, db)} (${JSON.stringify(held.wanted)}); --fresh loads it again.`);
}

if (flag('load-only')) process.exit(0);

const dev = ['scripts/dev.mjs', '--no-vite', '--db', db, '--tenant-files', tenantFiles];
for (const name of ['backend-port', 'bff-port']) {
  const value = option(name, null);
  if (value) dev.push(`--${name}`, value);
}
if (flag('no-build')) dev.push('--no-build');
if (flag('quiet')) dev.push('--quiet');
const child = spawn(process.execPath, dev, { cwd: root, env: offline, stdio: 'inherit' });
const forward = (signal) => () => child.kill(signal);
process.on('SIGINT', forward('SIGINT'));
process.on('SIGTERM', forward('SIGTERM'));
child.on('exit', (code) => process.exit(code ?? 0));
