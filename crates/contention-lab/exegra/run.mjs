// Lower a scenario of a spec to its engine input with Exegra, run the native Lean engine, print metrics.
// usage: node run.mjs <spec> <scenario> [seed]
import fs from 'node:fs';
import { execFileSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const EX = process.env.EXEGRA_HOME ?? path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../../../exegra');
const { parseSpec } = await import(`${EX}/src/core/parse.js`);
const { readSpecFile } = await import(`${EX}/tools/spec-manifest.js`);
const { initEngine, engineInput } = await import(`${EX}/src/core/engine.js`);
const [spec, sid, seed] = process.argv.slice(2);
const read = readSpecFile(spec);
const text = typeof read === 'string' ? read : (read.text ?? read.resolved?.text);
const { model, diagnostics } = parseSpec(text);
if (!model) { console.error(diagnostics.slice(0, 5)); process.exit(1); }
initEngine();
const input = engineInput(model, sid);
if (seed) input.scenario.seed = String(seed);
const out = execFileSync(`${EX}/formal/.lake/build/bin/exegra-lean`, { input: JSON.stringify(input), maxBuffer: 1 << 30 }).toString();
const t = JSON.parse(out);
console.log(JSON.stringify({ scenario: sid, seed: input.scenario.seed, outcome: t.outcome, stepsTaken: t.stepsTaken, metrics: t.metrics }));
