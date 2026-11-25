// lean/Audit.lean is generated from the Lean theorems that carry a Verifies: line (D-8700).
//
//   node scripts/lean-audit.mjs           check: exit 1 when lean/Audit.lean is stale or lean/Strata uses a forbidden word
//   node scripts/lean-audit.mjs --write   rewrite lean/Audit.lean
import { readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join, relative, resolve } from 'node:path';
import { auditLeanText, collectEvidence, forbiddenLean } from './gate-evidence.mjs';

const toPosix = (p) => p.split('\\').join('/');

/** Each forbidden word under lean/Strata of a checkout. */
export function forbiddenInTree(root) {
  const hits = [];
  const walk = (dir) => {
    for (const name of readdirSync(dir)) {
      const path = join(dir, name);
      if (statSync(path).isDirectory()) walk(path);
      else if (name.endsWith('.lean')) hits.push(...forbiddenLean(toPosix(relative(root, path)), readFileSync(path, 'utf8')));
    }
  };
  walk(join(root, 'lean', 'Strata'));
  return hits;
}

/** `{expected, actual, fresh}` for lean/Audit.lean of a checkout. */
export function auditFreshness(root) {
  const expected = auditLeanText(collectEvidence(root).leanTheorems);
  const path = join(root, 'lean', 'Audit.lean');
  const actual = readFileSync(path, 'utf8').replace(/\r\n/g, '\n');
  return { path, expected, actual, fresh: actual === expected };
}

if (import.meta.url === `file:///${toPosix(resolve(process.argv[1]))}` || process.argv[1]?.endsWith('lean-audit.mjs')) {
  const root = resolve(import.meta.dirname, '..');
  const audit = auditFreshness(root);
  if (process.argv.includes('--write')) {
    writeFileSync(audit.path, audit.expected);
    console.log(`wrote ${toPosix(relative(root, audit.path))}`);
  } else {
    const hits = forbiddenInTree(root);
    for (const h of hits) console.error(`${h.file}:${h.line}: ${h.word} is not allowed under lean/Strata`);
    if (!audit.fresh) console.error('lean/Audit.lean is stale: run node scripts/lean-audit.mjs --write');
    process.exit(hits.length === 0 && audit.fresh ? 0 : 1);
  }
}
