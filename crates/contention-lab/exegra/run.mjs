// Lower a scenario of a spec to its engine input with Exegra, run it, print metrics.
// usage: node run.mjs <spec> <scenario> [seed]
// The engine is Exegra's Rust engine (engine/target/release/exegra-sim), which the differential check holds to the
// Lean semantics and which accumulates the metrics as it runs; EXEGRA_ENGINE=lean runs the Lean executable instead
// (it keeps every step: a burst of 256 writers takes about 6 GB and two minutes).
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
const bin = process.env.EXEGRA_ENGINE === 'lean' ? `${EX}/formal/.lake/build/bin/exegra-lean` : `${EX}/engine/target/release/exegra-sim`;
const out = execFileSync(bin, { input: JSON.stringify(input), maxBuffer: 1 << 30 }).toString();
const t = JSON.parse(out);
console.log(JSON.stringify({ scenario: sid, seed: input.scenario.seed, outcome: t.outcome, stepsTaken: t.stepsTaken, metrics: t.metrics }));
