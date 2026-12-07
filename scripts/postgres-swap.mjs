// SQLite and PostgreSQL are interchangeable stores, and this is how that is kept true.
//
//   node scripts/postgres-swap.mjs up [--volumes]   start a local PostgreSQL (deploy/compose.postgres.yaml)
//   node scripts/postgres-swap.mjs down [--volumes] stop it
//   node scripts/postgres-swap.mjs conformance      the shared adapter suite on SQLite, then on PostgreSQL
//   node scripts/postgres-swap.mjs roundtrip        a seeded tenant SQLite -> PostgreSQL -> SQLite, hashes compared
//   node scripts/postgres-swap.mjs all              conformance, then roundtrip (the default)
//   node scripts/postgres-swap.mjs available        exit 0 when the server answers, 1 when it does not
//
// STRATA_PG_URL names the server (default postgres://strata:strata@127.0.0.1:55432/strata?sslmode=disable, the one
// `up` starts). Every command but `up`, `down` and `available` needs it to answer, and says so when
// it does not. `--gate` makes `conformance`, `roundtrip` and `all` skip cleanly (exit 0, a line that
// starts with SKIPPED) when it does not, and run only the PostgreSQL half of the conformance, since the
// gate's cargo test already ran SQLite's: that is how scripts/spec-gate.mjs calls it.
//
// Tests run with at most two jobs (CARGO_BUILD_JOBS=2, RUST_TEST_THREADS=2). The round trip's scratch
// files are under var/swap, which every run starts empty.
import { spawnSync } from 'node:child_process';
import { mkdirSync, rmSync } from 'node:fs';
import { connect } from 'node:net';
import { resolve } from 'node:path';

const root = resolve(import.meta.dirname, '..');
const [command = 'all', ...rest] = process.argv.slice(2);
const gate = rest.includes('--gate');
const volumes = rest.includes('--volumes');
const port = process.env.STRATA_PG_PORT ?? '55432';
const url = process.env.STRATA_PG_URL?.trim() || `postgres://strata:strata@127.0.0.1:${port}/strata?sslmode=disable`;
const composeFile = 'deploy/compose.postgres.yaml';
const env = {
  ...process.env,
  STRATA_PG_URL: url,
  CARGO_BUILD_JOBS: '2',
  RUST_TEST_THREADS: '2',
  ...(process.env.CARGO_TARGET_DIR ? {} : gate ? { CARGO_TARGET_DIR: 'target/gate' } : {}),
};

function run(program, args, options = {}) {
  console.log(`$ ${[program, ...args].join(' ')}`);
  const done = spawnSync(program, args, { cwd: root, stdio: 'inherit', env, ...options });
  if (done.error) {
    console.error(`${program}: ${done.error.message}`);
    return 1;
  }
  return done.status ?? 1;
}

function composeCommand() {
  if (process.env.STRATA_COMPOSE) return process.env.STRATA_COMPOSE.split(/\s+/);
  const probe = spawnSync('podman', ['compose', 'version'], { cwd: root, stdio: 'ignore' });
  return probe.status === 0 ? ['podman', 'compose'] : ['podman-compose'];
}

// Whether something accepts connections at the URL's host and port. PostgreSQL itself is spoken to
// by the tests; this only decides whether to try.
function answers() {
  let host;
  let tcpPort;
  try {
    const parsed = new URL(url);
    host = parsed.hostname;
    tcpPort = Number(parsed.port || 5432);
  } catch {
    return Promise.resolve(false);
  }
  return new Promise((done) => {
    const socket = connect({ host, port: tcpPort, timeout: 2000 });
    socket.once('connect', () => { socket.destroy(); done(true); });
    socket.once('timeout', () => { socket.destroy(); done(false); });
    socket.once('error', () => done(false));
  });
}

async function requireServer() {
  if (await answers()) return true;
  // Never a skip, in the gate or out of it: the swap is required (STO-022).
  console.error(`PostgreSQL does not answer at ${url.replace(/:[^:@/]*@/, ':***@')}. Start it with: node scripts/postgres-swap.mjs up (or set STRATA_PG_URL).`);
  process.exit(2);
}

function conformance() {
  const results = [];
  const suite = (backend, args) => {
    console.log(`\n=== conformance: ${backend} ===`);
    results.push([backend, run('cargo', args)]);
  };
  if (!gate) {
    suite('SQLite', ['test', '-p', 'strata-storage-sqlite', '--test', 'storage_sqlite_it', '--', 'sqlite_passes_the_adapter_suite', '--nocapture']);
  }
  suite('PostgreSQL', ['test', '-p', 'strata-storage-postgres', '--test', 'storage_postgres_slow', '--', '--ignored', '--nocapture']);
  console.log('\nconformance results');
  for (const [backend, status] of results) console.log(`  ${backend.padEnd(11)} ${status === 0 ? 'passed' : 'FAILED'}`);
  return results.every(([, status]) => status === 0);
}

// SQLite -> PostgreSQL -> SQLite, through the store contract (crates/corpus/src/copy.rs).
// Replace this copy with the tenant export of the tenant move when that format lands (WG-6331).
function roundtrip() {
  const dir = resolve(root, 'var/swap');
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const corpus = (args) => run('cargo', ['run', '--quiet', '-p', 'strata-corpus', '--', ...args]);
  console.log('\n=== round trip: seed a tenant on SQLite ===');
  if (corpus(['build', '--scale', 'small', '--seed', '1', '--replace', '--store', 'sqlite:var/swap/source.db']) !== 0) return false;
  console.log('\n=== round trip: SQLite -> PostgreSQL -> SQLite ===');
  return corpus(['roundtrip', '--replace', '--store', 'sqlite:var/swap/source.db', '--via', `postgres:${url}`, '--back', 'sqlite:var/swap/back.db']) === 0;
}

switch (command) {
  case 'up': {
    const [program, ...base] = composeCommand();
    // `--wait` is a Docker Compose flag that podman-compose does not have, so start detached and
    // ask the server itself. A TCP probe is not enough: podman's port forwarder accepts
    // connections before PostgreSQL listens.
    const started = run(program, [...base, '-f', composeFile, 'up', '-d']);
    if (started !== 0) process.exit(started);
    const ready = () =>
      spawnSync(program, [...base, '-f', composeFile, 'exec', '-T', 'postgres', 'pg_isready', '-U', 'strata', '-d', 'strata'], { stdio: 'ignore' }).status === 0;
    const deadline = Date.now() + 120_000;
    while (!ready()) {
      if (Date.now() > deadline) {
        console.error('PostgreSQL did not become ready within 120 s; see its logs with: podman logs strata-postgres-local');
        process.exit(1);
      }
      await new Promise((resolve) => setTimeout(resolve, 1000));
    }
    console.log('PostgreSQL is ready.');
    process.exit(0);
    break;
  }
  case 'down': {
    const [program, ...base] = composeCommand();
    process.exit(run(program, [...base, '-f', composeFile, 'down', ...(volumes ? ['--volumes'] : [])]));
    break;
  }
  case 'available':
    process.exit((await answers()) ? 0 : 1);
    break;
  case 'conformance':
  case 'roundtrip':
  case 'all': {
    await requireServer();
    const ok = (command === 'roundtrip' || conformance()) && (command === 'conformance' || roundtrip());
    console.log(ok ? '\nPostgreSQL swap checks passed' : '\nPostgreSQL swap checks FAILED');
    process.exit(ok ? 0 : 1);
    break;
  }
  default:
    console.error('usage: node scripts/postgres-swap.mjs up|down|available|conformance|roundtrip|all [--gate] [--volumes]');
    process.exit(2);
}
