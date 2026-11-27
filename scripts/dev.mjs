// Start the whole of Strata locally: backend, BFF and (unless --no-vite) the Vite dev server.
//
//   node scripts/dev.mjs                 development, with hot module replacement on :5173
//   node scripts/dev.mjs --no-vite       the BFF serves the built frontend from web/dist
//   node scripts/dev.mjs --fresh         delete the development databases first
//   node scripts/dev.mjs --no-vite --lan --confirm-lan   let other devices on the local network reach the BFF
//                                        (it exposes the development logins; --lan alone is refused)
//
// Options: --backend-port N, --bff-port N, --vite-port N, --db PATH, --tenant-files DIR,
// --store sqlite|memory, --web-dir DIR (the frontend Vite serves, default web), --no-build (use the binaries and the frontend bundle already built; it
// refuses to start when they are older than their sources), --quiet (no request log on screen).
// --fresh deletes the databases, and only under the repository's var/ directory.
//
// A fresh service token is generated on every start and handed to both services through their
// environment; it is never written to disk. Ctrl+C stops everything.

import { spawn, spawnSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { createWriteStream, existsSync, mkdirSync, readdirSync, rmSync, statSync } from 'node:fs';
import { networkInterfaces } from 'node:os';
import { basename, dirname, extname, isAbsolute, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const flag = (name) => args.includes(`--${name}`);
const option = (name, fallback) => {
  const at = args.indexOf(`--${name}`);
  return at >= 0 && args[at + 1] ? args[at + 1] : fallback;
};

const ports = {
  backend: Number(option('backend-port', 4101)),
  bff: Number(option('bff-port', 4100)),
  vite: Number(option('vite-port', 5173)),
};
const withVite = !flag('no-vite');
// The directory Vite serves, relative to the repository (the hot-reload test serves a copy).
const webDir = option('web-dir', 'web');
if (flag('lan') && !flag('confirm-lan')) {
  console.error('--lan exposes the development logins (published passwords) to every device on the network. Pass --confirm-lan as well if that is intended.');
  process.exit(1);
}
// --db names the control database (the tenant directory); each tenant's database file goes in
// --tenant-files, by default <stem>-tenants beside it (var/strata-tenants/<tenant>.db).
const db = resolve(root, option('db', 'var/strata.db'));
const tenantFiles = resolve(root, option('tenant-files', join(dirname(db), `${basename(db, extname(db))}-tenants`)));
const exe = process.platform === 'win32' ? '.exe' : '';
const children = [];
let stopping = false;

mkdirSync(join(root, 'var', 'logs'), { recursive: true });

function say(text) {
  process.stdout.write(`${text}\n`);
}

function stop(code = 0) {
  if (stopping) return;
  stopping = true;
  for (const child of children) {
    if (child.exitCode !== null) continue;
    if (process.platform === 'win32') spawnSync('taskkill', ['/pid', String(child.pid), '/T', '/F'], { stdio: 'ignore' });
    else child.kill('SIGTERM');
  }
  say('\nStrata stopped.');
  process.exit(code);
}

process.on('SIGINT', () => stop(0));
process.on('SIGTERM', () => stop(0));

// The kernel's acceptances and the domain events the backend logs through the generated telemetry
// functions (strata_model::telemetry, specified as event.logging in specifications/spec.jsonc).
const INSTALL_NOISE = new Set(['kernel.accepted', 'tenant.created', 'schema.changed', 'member.changed', 'record.created', 'record.updated', 'record.deleted']);

/** One log line for the screen: time, service, event and the fields worth a glance. */
function brief(name, line) {
  try {
    const entry = JSON.parse(line);
    if (flag('quiet') && entry.level === 'info') return null;
    // Installing the tenants commits many records; their domain events and acceptances stay in the file only.
    if (INSTALL_NOISE.has(entry.event) && String(entry.correlation).startsWith('install:')) return null;
    const { ts, level, service, event, correlation, ...rest } = entry;
    const fields = Object.entries(rest).map(([k, v]) => `${k}=${typeof v === 'object' ? JSON.stringify(v) : v}`).join(' ');
    return `${new Date(ts).toISOString().slice(11, 23)} ${String(service ?? name).padEnd(7)} ${level === 'info' ? '' : `${level.toUpperCase()} `}${event}${correlation ? ` [${correlation}]` : ''} ${fields}`;
  } catch {
    return `${name.padEnd(8)}${line}`;
  }
}

function start(name, command, commandArgs, env) {
  const child = spawn(command, commandArgs, { cwd: root, env: { ...process.env, ...env }, stdio: ['ignore', 'pipe', 'pipe'] });
  const file = createWriteStream(join(root, 'var', 'logs', `${name}.jsonl`), { flags: 'a' });
  const pipe = (stream) => {
    let buffered = '';
    stream.on('data', (chunk) => {
      buffered += chunk.toString();
      const lines = buffered.split(/\r?\n/);
      buffered = lines.pop() ?? '';
      for (const line of lines) {
        if (!line.trim()) continue;
        file.write(`${line}\n`);
        const shown = brief(name, line);
        if (shown) say(shown);
      }
    });
  };
  pipe(child.stdout);
  pipe(child.stderr);
  child.on('exit', (code) => {
    if (!stopping) {
      say(`${name} exited with code ${code}. Stopping the rest.`);
      stop(1);
    }
  });
  children.push(child);
  return child;
}

async function waitFor(url, what) {
  for (let attempt = 0; attempt < 240; attempt += 1) {
    try {
      const response = await fetch(url);
      if (response.ok) return;
    } catch {
      // Not listening yet.
    }
    await new Promise((done) => setTimeout(done, 250));
  }
  say(`${what} did not come up at ${url}.`);
  stop(1);
}

// The newest modification time of any file under the given files and directories, with its path.
function newestSource(paths) {
  let newest = { time: 0, file: '' };
  const visit = (path) => {
    if (!existsSync(path)) return;
    if (statSync(path).isDirectory()) {
      for (const entry of readdirSync(path)) if (!['target', 'node_modules', 'dist', '.git'].includes(entry)) visit(join(path, entry));
    } else if (statSync(path).mtimeMs > newest.time) {
      newest = { time: statSync(path).mtimeMs, file: relative(root, path) };
    }
  };
  paths.forEach(visit);
  return newest;
}

// With --no-build the program runs what exists, so it must not be older than what it is built from.
function requireFresh(output, sources, what) {
  const built = existsSync(output) ? statSync(output).mtimeMs : 0;
  const newest = newestSource(sources);
  if (built === 0 || newest.time > built) {
    say(`${what} ${built === 0 ? 'has not been built' : `is older than ${newest.file}`}: ${relative(root, output)}. Run without --no-build.`);
    process.exit(1);
  }
}

if (!flag('no-build')) {
  say('Building the backend and the BFF…');
  const built = spawnSync('cargo', ['build', '-p', 'strata-backend', '-p', 'strata-bff', '--features', 'strata-backend/development'], { cwd: root, stdio: 'inherit' });
  if (built.status !== 0) process.exit(built.status ?? 1);
} else {
  const crateSources = [join(root, 'crates'), join(root, 'Cargo.toml'), join(root, 'Cargo.lock')];
  requireFresh(join(root, 'target', 'debug', `strata-backend${exe}`), crateSources, 'The backend binary');
  requireFresh(join(root, 'target', 'debug', `strata-bff${exe}`), crateSources, 'The BFF binary');
}
if (!withVite && flag('no-build')) {
  requireFresh(join(root, 'web', 'dist', 'index.html'), [join(root, 'web', 'src'), join(root, 'web', 'public'), join(root, 'web', 'index.html'), join(root, 'web', 'vite.config.js'), join(root, 'package-lock.json')], 'The frontend bundle');
}
if (!withVite && !flag('no-build')) {
  say('Building the frontend…');
  const built = spawnSync(process.execPath, [join(root, 'node_modules', 'vite', 'bin', 'vite.js'), 'build', 'web'], { cwd: root, stdio: 'inherit' });
  if (built.status !== 0) process.exit(built.status ?? 1);
}
if (flag('fresh')) {
  // Only what lives under var/ may be deleted: --tenant-files . or ../tenants would otherwise erase source.
  const inside = (path) => {
    const rel = relative(join(root, 'var'), path);
    return rel !== '' && !rel.startsWith('..') && !isAbsolute(rel);
  };
  if (!inside(tenantFiles) || !inside(db)) {
    say(`--fresh refuses to delete outside ${join(root, 'var')}: --db ${db}, --tenant-files ${tenantFiles}`);
    process.exit(1);
  }
  for (const suffix of ['', '-wal', '-shm']) rmSync(`${db}${suffix}`, { force: true });
  rmSync(tenantFiles, { recursive: true, force: true });
}

const token = randomBytes(32).toString('hex');
const hosts = ['127.0.0.1', 'localhost', 'tidewater.localhost'];
// --lan: the BFF (never the backend) listens on every interface, and this machine's local
// network addresses are added as Fieldnotes sites and allowed origins.
const lanAddresses = flag('lan')
  ? Object.values(networkInterfaces()).flat().filter((a) => a && a.family === 'IPv4' && !a.internal).map((a) => a.address)
  : [];
hosts.push(...lanAddresses);
const sites = ['127.0.0.1=fieldnotes', 'localhost=fieldnotes', 'tidewater.localhost=tidewater', ...lanAddresses.map((a) => `${a}=fieldnotes`)].join(',');
const origins = hosts.flatMap((host) => [`http://${host}:${ports.bff}`, `http://${host}:${ports.vite}`]).join(',');

start('backend', join(root, 'target', 'debug', `strata-backend${exe}`), [], {
  STRATA_BACKEND_ADDR: `127.0.0.1:${ports.backend}`,
  STRATA_SERVICE_TOKEN: token,
  STRATA_STORE: option('store', 'sqlite'),
  STRATA_DB: db,
  STRATA_TENANT_FILES: tenantFiles,
  STRATA_TENANTS: join(root, 'tenants'),
  STRATA_LEAN_DIR: join(root, 'lean'),
  STRATA_DEV: '1',
});
await waitFor(`http://127.0.0.1:${ports.backend}/internal/health`, 'The backend');

start('bff', join(root, 'target', 'debug', `strata-bff${exe}`), [], {
  STRATA_BFF_ADDR: `${flag('lan') ? '0.0.0.0' : '127.0.0.1'}:${ports.bff}`,
  STRATA_SITES: sites,
  STRATA_BACKEND_URL: `http://127.0.0.1:${ports.backend}`,
  STRATA_SERVICE_TOKEN: token,
  STRATA_ORIGINS: origins,
  STRATA_WEB_DIST: join(root, 'web', 'dist'),
  STRATA_DEV: '1',
  // A throwaway tenant made while this runs (POST /api/dev/provision-tenant) is served at once: the
  // BFF asks the backend for the hosts it does not know after a second, not after five.
  STRATA_HOSTS_MISS_INTERVAL_SECS: '1',
});
await waitFor(`http://127.0.0.1:${ports.bff}/api/session`, 'The BFF');

if (withVite) {
  start('vite', process.execPath, [join(root, 'node_modules', 'vite', 'bin', 'vite.js'), webDir, '--port', String(ports.vite)], {
    STRATA_BFF_URL: `http://127.0.0.1:${ports.bff}`,
    STRATA_VITE_PORT: String(ports.vite),
  });
  await waitFor(`http://127.0.0.1:${ports.vite}/`, 'Vite');
}

const front = withVite ? ports.vite : ports.bff;
say(`
Strata is running.

  Fieldnotes          http://127.0.0.1:${front}/
  Writing desk        http://127.0.0.1:${front}/desk
  Impact Lab          http://127.0.0.1:${front}/lab            (sign in as admin)
  Reports             http://127.0.0.1:${front}/reports        (maintained summaries; npm run demo:scale loads a million records)
  Second tenant       http://tidewater.localhost:${front}/
  Throwaway tenant    POST /api/dev/provision-tenant (as admin) makes one under a name beginning "throwaway", with a
                      welcome message in the development mail outbox, served at the origin it is given
  ${withVite ? `BFF (built assets)  http://127.0.0.1:${ports.bff}/\n  ` : ''}Backend             127.0.0.1:${ports.backend}  (loopback only, service token required)

  Development logins, defined in tenants/fieldnotes/accounts.dev.json:
    admin  / strata-dev-admin     owner: settings, schema, Impact Lab
    ines   / strata-dev-ines      editor
    tomasz / strata-dev-tomasz    author
    mirela / strata-dev-mirela    author

  Database  ${option('store', 'sqlite') === 'memory' ? 'in memory' : `${db} (tenant files in ${tenantFiles})`}
  Logs      var/logs/*.jsonl
${lanAddresses.length ? `
  From another device on this network:
${lanAddresses.map((a) => `    http://${a}:${ports.bff}/`).join('\n')}
  The development logins above work from there too, so use this only on a network you trust.
` : ''}
Press Ctrl+C to stop.
`);
