// Runs the page's check of a draft (`web/src/kernel/record-rules.js`) on the cases that
// record_rules_differential.rs wrote, each with the kernel's own verdict on the same draft, reader
// and time, and prints every case where the page refuses a draft the kernel accepts (CMS-2992), or
// passes one the kernel refuses for a check the page evaluates (the page's own `disagreement`).
//
//   node record-rules-cases.mjs <record-rules.js> <cases.json>
//
// Prints one line per such case and exits 1 when there is one; on success prints a summary of
// how many cases the page refused, passed and left undecided, so the run can show it was not
// vacuous.
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const [modulePath, casesPath] = process.argv.slice(2);
if (!modulePath || !casesPath) {
  console.error('usage: node record-rules-cases.mjs <record-rules.js> <cases.json>');
  process.exit(2);
}
const { checkRecord, disagreement, draftOf } = await import(pathToFileURL(modulePath).href);
const cases = JSON.parse(readFileSync(casesPath, 'utf8'));

let unsound = 0;
const counts = { refused: 0, passed: 0, undecided: 0, kernelRefused: 0, agreedRefusal: 0, disagreements: 0 };
for (const c of cases) {
  c.draft = draftOf({ op: c.old ? 'update' : 'create', fields: c.request }, c.old);
  const verdict = checkRecord(c.rules, c.draft, { old: c.old, principal: c.principal, roles: c.roles, now: c.now });
  if (!c.kernel.accepted) {
    counts.kernelRefused += 1;
    // The other direction: a refusal of a kind the page evaluates that it neither made nor left to the server.
    const drift = disagreement(verdict, { failed: c.kernel.failed });
    if (drift) {
      counts.disagreements += 1;
      unsound += 1;
      console.log(`case ${c.index}: ${drift}; request ${JSON.stringify(c.request).slice(0, 160)}`);
    }
  }
  if (verdict.failed.length) {
    counts.refused += 1;
    if (c.kernel.accepted) {
      unsound += 1;
      console.log(`case ${c.index}: the page refused a draft the kernel accepted: ${JSON.stringify(verdict.failed)}; draft ${JSON.stringify(c.draft)}`);
    } else counts.agreedRefusal += 1;
  } else if (verdict.undecided.length) counts.undecided += 1;
  else counts.passed += 1;
}
console.log(JSON.stringify({ cases: cases.length, ...counts }));
process.exit(unsound ? 1 : 0);
