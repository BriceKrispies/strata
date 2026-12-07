// Tests for scripts/gate-evidence.mjs. Run with: node --test scripts/gate-evidence.test.mjs
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { AUDIT_LEAN, auditCoverage, auditProblems, axiomProblem, statementProblems, statementsText, collectRefs, evaluateEvidence, forbiddenLean, indexJs, indexLean, indexRust, isRequirementRef, leanOutcome, normaliseScopes, parseAudit, parseCargo, parseLake, reportLines, rustOutcome, scopeMatches, scopeProblems, verifiesFromDoc } from './gate-evidence.mjs';

test('refs have the shape of a requirement id, and Verifies lines name them in any case', () => {
  for (const ok of ['KRN-001', 'EML-1562', 'MIG-602', 'A-B-12.3']) assert.ok(isRequirementRef(ok), ok);
  for (const bad of ['krn-001', 'KRN', 'KRN-ABC', 'the', 'KRN-12345']) assert.ok(!isRequirementRef(bad), bad);
  assert.deepEqual(verifiesFromDoc(' Verifies: KRN-001, krn-002.\n prose\n Verifies KRN-003; (`KRN-004`)\n Verifies: the thing'), ['KRN-001', 'KRN-002', 'KRN-003', 'KRN-004']);
});

const RUST = `
//! Verifies: NOT-001
mod inner {
    /// Verifies: KRN-001
    #[test]
    fn a_doc_line() {}

    // Verifies: KRN-002
    #[tokio::test]
    async fn a_plain_comment_line() {}

    /// Verifies: KRN-003
    fn not_a_test() { let s = "#[test] fn x() {}"; }

    #[test]
    fn no_line() {}
}
#[cfg(test)]
mod tests {
    #[test]
    #[should_panic]
    /// Verifies: KRN-004
    fn after_attributes() {}
}
`;

test('Rust tests with a Verifies line are indexed by the path cargo prints, in a unit file and an aggregator module', () => {
  const crateInfo = { kernel: { name: 'strata-kernel', mounts: { 'tests/limits.rs': [{ binary: 'kernel_it', mod: 'limits' }] } } };
  const unit = indexRust('crates/kernel/src/canon.rs', RUST, crateInfo);
  assert.deepEqual(unit.map((t) => [t.name, t.refs]), [
    ['canon::inner::a_doc_line', ['KRN-001']],
    ['canon::inner::a_plain_comment_line', ['KRN-002']],
    ['canon::tests::after_attributes', ['KRN-004']],
  ]);
  assert.deepEqual(unit[0].names, [{ name: 'canon::inner::a_doc_line', binaries: ['strata_kernel'] }]);
  const mounted = indexRust('crates/kernel/tests/limits.rs', '// Verifies: KRN-9\n#[test]\nfn t() {}', crateInfo);
  assert.deepEqual(mounted[0].names, [
    { name: 't', binaries: ['limits'] },
    { name: 'limits::t', binaries: ['kernel_it'] },
  ]);
});

const CARGO = [
  'running 2 tests',
  'test canon::inner::a_doc_line ... ok',
  'test canon::tests::after_attributes ... FAILED',
  'test result: FAILED. 1 passed; 1 failed',
  '',
  'running 2 tests',
  'test canon::inner::a_doc_line ... ok',
  'test t ... ignored, slow',
  'test result: ok. 1 passed; 0 failed; 1 ignored',
  String.raw`   Running unittests src\lib.rs (target\debug\deps\strata_kernel-10b4fa49682a4a5f.exe)`,
  String.raw`   Running tests\other.rs (target\debug\deps\other-8644bc85652f68d2.exe)`,
].join('\n');

test('cargo output is read per test and binary, the headers at its end naming each block', () => {
  const results = parseCargo(CARGO);
  assert.deepEqual(results.map((r) => [r.name, r.outcome, r.binary]), [
    ['canon::inner::a_doc_line', 'passed', 'strata_kernel'],
    ['canon::tests::after_attributes', 'failed', 'strata_kernel'],
    ['canon::inner::a_doc_line', 'passed', 'other'],
    ['t', 'ignored', 'other'],
  ]);
  const site = (name, binaries) => ({ names: [{ name, binaries }] });
  assert.equal(rustOutcome(site('canon::inner::a_doc_line', ['strata_kernel']), results), 'passed');
  assert.equal(rustOutcome(site('canon::tests::after_attributes', ['strata_kernel']), results), 'failed');
  assert.equal(rustOutcome(site('t', ['strata_kernel']), results), null, 'the result of another binary is not this test');
  assert.equal(rustOutcome(site('t', ['other']), results), 'ignored');
  // headers that do not match the blocks: the binary is unknown and the name alone decides
  assert.deepEqual(parseCargo(CARGO.split('\n').slice(0, -1).join('\n')).map((r) => r.binary), [null, null, null, null]);
});

test('a result that a test printed over is read from the start of a later line', () => {
  const text = [
    'running 2 tests',
    'test edge::cookie ... {"event":"bff.request","status":200}',
    '{"event":"bff.request","status":403}',
    'ok',
    'test edge::origin ... FAILED',
    'test result: FAILED. 1 passed; 1 failed',
  ].join('\n');
  assert.deepEqual(parseCargo(text).map((r) => [r.name, r.outcome]), [
    ['edge::cookie', 'passed'],
    ['edge::origin', 'failed'],
  ]);
});

const LEAN = `import Strata.Model

/-- Statement.

    Verifies: MIG-1. -/
theorem good (a : Nat) : a + 0 = a := by
  simp

/-- Verifies: MIG-2 -/
@[simp] theorem hollow : True := trivial

/-- Verifies: MIG-3 -/
theorem unfinished (a : Nat) : a = a := by
  sorry

-- Verifies: MIG-4
theorem not_a_doc_comment : 1 = 1 := rfl
`;

test('Lean theorems with a Verifies doc comment are indexed with their statement and range', () => {
  const sites = indexLean('lean/Strata/Evolution/Lens.lean', LEAN);
  assert.deepEqual(sites.map((s) => [s.name, s.refs, s.module, s.trivial, s.sorry]), [
    ['good', ['MIG-1'], 'Strata.Evolution.Lens', false, false],
    ['hollow', ['MIG-2'], 'Strata.Evolution.Lens', true, false],
    ['unfinished', ['MIG-3'], 'Strata.Evolution.Lens', false, true],
  ]);
  assert.equal(sites[0].startLine, 6);
  assert.equal(sites[0].endLine, 9, 'up to the line before the next command, its doc comment included');
});

const LAKE = [
  '✔ [1/4] Built Strata.Model',
  'ℹ [2/4] Replayed Strata.Evolution.Lens',
  '⚠ [3/4] Replayed Strata.Evolution.Lemmas',
  'warning: Strata/Evolution/Lemmas.lean:12:2: declaration uses \'sorry\'',
  '✖ [4/4] Building Strata.Broken',
  'trace: .> lean Strata/Broken.lean',
  'error: Strata/Broken.lean:3:0: unknown identifier',
].join('\n');

test('a Lean theorem passes only when its module built with no sorry or error inside it', () => {
  const lake = parseLake(LAKE);
  assert.deepEqual([...lake.built].sort(), ['Strata.Evolution.Lemmas', 'Strata.Evolution.Lens', 'Strata.Model']);
  assert.deepEqual([...lake.failed], ['Strata.Broken']);
  const site = (file, startLine, endLine) => ({ file, module: file.replace(/^lean\//, '').replace(/\.lean$/, '').split('/').join('.'), startLine, endLine, sorry: false });
  assert.equal(leanOutcome(site('lean/Strata/Evolution/Lens.lean', 1, 10), lake), 'passed');
  assert.equal(leanOutcome(site('lean/Strata/Evolution/Lemmas.lean', 10, 14), lake), 'failed', 'a sorry inside the theorem');
  assert.equal(leanOutcome(site('lean/Strata/Evolution/Lemmas.lean', 20, 30), lake), 'passed', 'a sorry elsewhere in the module is another theorem');
  assert.equal(leanOutcome(site('lean/Strata/Broken.lean', 1, 5), lake), 'failed');
  assert.equal(leanOutcome(site('lean/Strata/Elsewhere.lean', 1, 5), lake), null, 'a module the log never mentions');
});

const requirement = (id, ref, milestone, realisation = 'checked') => ({ id, ref, milestone, kind: 'requirement', realisation });

test('a started requirement needs a passing proof; refs of contracts are known, others are reported', () => {
  const requirements = [
    requirement('a-1', 'AAA-001', 1),
    requirement('a-2', 'AAA-002', 1),
    requirement('a-3', 'AAA-003', 1),
    requirement('a-4', 'AAA-004', 1),
    requirement('a-5', 'AAA-005', 1, 'construction'),
    requirement('a-6', 'AAA-006', 1, 'construction'),
    requirement('b-1', 'BBB-001', 2),
  ];
  const site = (name, refs) => ({ file: 'crates/x/tests/t.rs', line: 1, name, names: [{ name, binaries: ['t'] }], refs });
  const report = evaluateEvidence({
    requirements,
    knownRefs: collectRefs({ contracts: [{ ref: 'CT-001' }], claims: requirements }),
    modelClaims: [{ id: 'm-5', models: 'a-5' }, { id: 'm-6', models: 'a-6' }],
    verdicts: [{ claimId: 'm-5', status: 'verified' }, { claimId: 'm-6', status: 'violated' }],
    rustTests: [site('passes', ['AAA-001']), site('fails', ['AAA-002']), site('ignored', ['AAA-003']), site('contract', ['CT-001']), site('stray', ['ZZZ-009']), site('planned', ['BBB-001'])],
    rustResults: [
      { name: 'passes', outcome: 'passed', binary: 't' },
      { name: 'fails', outcome: 'failed', binary: 't' },
      { name: 'ignored', outcome: 'ignored', binary: 't' },
      { name: 'planned', outcome: 'passed', binary: 't' },
    ],
    started: [1],
  });
  assert.equal(report.ok, false);
  assert.deepEqual(report.unproven.map((u) => u.ref), ['AAA-002', 'AAA-003', 'AAA-004', 'AAA-006']);
  assert.match(report.unproven[3].reason, /m-6 violated/);
  assert.deepEqual(report.unknownRefs.map((u) => u.ref), ['ZZZ-009']);
  assert.deepEqual(report.counts, { requirements: 7, documentation: 0, proven: 3, started: 6, startedProven: 2, planned: 1, sites: { rust: 6, rustPassed: 2, lean: 0, leanPassed: 0 } });
  assert.ok(reportLines(report)[0].startsWith('2 of 6 started requirements proven'));
});

test('a theorem that states True is reported and does not prove the requirement', () => {
  const lean = { file: 'lean/A.lean', module: 'A', name: 'hollow', startLine: 1, endLine: 3, refs: ['AAA-001'], trivial: true, sorry: false };
  const base = { requirements: [requirement('a-1', 'AAA-001', 1)], lake: parseLake('✔ [1/1] Built A\n'), started: [1] };
  const report = evaluateEvidence({ ...base, leanTheorems: [lean] });
  assert.equal(report.ok, false);
  assert.deepEqual(report.trivial, ['lean/A.lean:1 hollow']);
  assert.match(report.unproven[0].reason, /trivial/);
  assert.equal(evaluateEvidence({ ...base, leanTheorems: [{ ...lean, trivial: false }] }).ok, true);
});

test('a declared check must exist and name the requirement back, and documentation is outside the counts', () => {
  const site = (name, refs, file = 'crates/k/tests/t.rs') => ({ file, line: 1, name, names: [{ name, binaries: ['t'] }], refs });
  const base = {
    modelClaims: [{ id: 'm-1', models: 'a-1' }],
    rustResults: [{ name: 'held', outcome: 'passed', binary: 't' }],
    started: [1],
  };
  const standing = [
    { id: 'a-1', ref: 'AAA-001', milestone: 1, check: 'test', checkedBy: ['crates/k/tests/t.rs::held'] },
    { id: 'a-2', ref: 'AAA-002', milestone: 1, check: 'documentation' },
  ];
  const ok = evaluateEvidence({ ...base, requirements: standing, rustTests: [site('held', ['AAA-001'])] });
  assert.equal(ok.ok, true);
  assert.equal(ok.counts.documentation, 1);
  assert.equal(ok.counts.started, 1);
  assert.equal(ok.counts.requirements, 1);

  const named = (check, checkedBy, tests = [site('held', ['AAA-001'])]) =>
    evaluateEvidence({ ...base, requirements: [{ ...standing[0], check, checkedBy }], knownRefs: ['AAA-001', 'CT-001'], rustTests: tests });
  assert.match(named('test', ['crates/k/tests/t.rs::missing']).checkProblems[0], /not a test or theorem/);
  assert.match(named('test', ['crates/k/tests/other.rs::held']).checkProblems[0], /not a test or theorem/);
  assert.match(named('test', ['crates/k/tests/t.rs::held'], [site('held', ['AAA-009'])]).checkProblems[0], /no Verifies: line for AAA-001/);
  assert.match(named('model-claim', ['m-2']).checkProblems[0], /not an m- claim that models it/);
  assert.equal(named('model-claim', ['m-1']).checkProblems.length, 0);
  assert.match(named('conformance', ['CT-404']).checkProblems[0], /not a contract/);
  assert.equal(named('conformance', ['CT-001']).checkProblems.length, 0);
  assert.equal(named('test', ['crates/k/tests/t.rs::missing']).ok, false);
});

const scoped = [
  requirement('l-1', 'LDG-001', 11),
  requirement('l-2', 'LDG-002', 13),
  requirement('s-1', 'SEC-001', 2),
  requirement('s-2', 'ADM-1088', 2),
];

test('a scope holds the requirements its prefixes and refs name, less the milestones it excludes', () => {
  const [ledger, admin] = normaliseScopes([
    { name: 'ledger', prefixes: ['LDG-'], excludeMilestones: [13] },
    { name: 'admin', refs: ['adm-1088'] },
  ]);
  assert.deepEqual(scoped.filter((r) => scopeMatches(ledger, r)).map((r) => r.ref), ['LDG-001']);
  assert.deepEqual(scoped.filter((r) => scopeMatches(admin, r)).map((r) => r.ref), ['ADM-1088']);
  assert.deepEqual(normaliseScopes([{ prefixes: ['LDG-'] }, 'x']), [], 'an entry without a name is left out');
});

test('a malformed scope, one that names nothing, and one that names what is not there are refused', () => {
  const problems = (scopes) => scopeProblems(scopes, scoped);
  assert.match(problems([{ name: 'a', prefixes: ['LDG-'], owner: 'x' }])[0], /unknown key "owner"/);
  assert.match(problems([{ prefixes: ['LDG-'] }])[0], /name must be a non-empty string/);
  assert.match(problems([{ name: 'a' }])[0], /neither prefixes nor refs/);
  assert.match(problems([{ name: 'a', prefixes: ['XYZ-'] }])[0], /prefix "XYZ-" matches no requirement/);
  assert.match(problems([{ name: 'a', refs: ['ADM-1099'] }])[0], /ref "ADM-1099" is not a requirement of the specification/);
  assert.match(problems([{ name: 'a', prefixes: ['LDG-'] }, { name: 'a', refs: ['SEC-001'] }])[0], /given to two scopes/);
  assert.match(problems([{ name: 'a', prefixes: 'LDG-' }])[0], /prefixes must be an array of non-empty strings/);
  assert.match(problems([{ name: 'a', prefixes: ['LDG-'], excludeMilestones: ['13'] }])[0], /excludeMilestones must be an array of milestone numbers/);
  assert.match(problems([null])[0], /must be an object/);
  assert.match(problems('LDG-')[0], /startedScopes must be an array/);
  assert.deepEqual(problems([{ name: 'ledger', prefixes: ['LDG-'], excludeMilestones: [13] }, { name: 'admin', refs: ['LDG-001'] }]), []);
});

test('a scope-held requirement is held like a started milestone: it needs a proof, and the summary names the scopes', () => {
  const passing = { file: 'crates/x/tests/t.rs', line: 1, name: 'ledger_ok', names: [{ name: 'ledger_ok', binaries: ['t'] }], refs: ['LDG-001'] };
  const base = { requirements: scoped, rustTests: [passing], rustResults: [{ name: 'ledger_ok', outcome: 'passed', binary: 't' }], started: [], scopes: [{ name: 'ledger', prefixes: ['LDG-'], excludeMilestones: [13] }] };
  const proven = evaluateEvidence(base);
  assert.equal(proven.ok, true, 'LDG-001 is proven; LDG-002 is in milestone 13 and out of the scope; the rest are planned');
  assert.deepEqual(proven.scopes, [{ name: 'ledger', matched: ['l-1'], proven: ['l-1'], unproven: [] }]);
  assert.deepEqual(proven.scopeOnly, { held: 1, proven: 1 });
  assert.equal(reportLines(proven)[0], '0 of 0 started requirements proven, and scopes ledger hold 1 more, 1 of them proven; 1 proven in all; 3 planned (not held to the code)');
  assert.ok(reportLines(proven).includes('scope ledger: 1 matched, 1 proven, 0 unproven'));

  const unproven = evaluateEvidence({ ...base, rustTests: [], rustResults: [] });
  assert.equal(unproven.ok, false);
  assert.equal(unproven.unproven[0].holder, 'scope ledger');
  assert.match(reportLines(unproven).find((l) => l.startsWith('unproven:')), /LDG-001 \(l-1, scope ledger\)/);

  const refused = evaluateEvidence({ ...base, scopes: [{ name: 'ledger', prefixes: ['NOPE-'] }] });
  assert.equal(refused.ok, false);
  assert.ok(reportLines(refused).some((l) => l.startsWith('scope problem: scope ledger: prefix "NOPE-" matches no requirement')));
});

const AUDITED = `namespace Strata
/-- Verifies: KRN-901 -/
theorem top : 1 = 1 := rfl
section inner
mutual
  /-- Verifies: KRN-902 -/
  theorem inMutual : 2 = 2 := rfl
end
end inner
namespace Query
/-- Verifies: KRN-903 -/
theorem nested : 3 = 3 := rfl
end Query
end Strata
/-- Verifies: KRN-904 -/
theorem _root_.Other.rooted : 4 = 4 := rfl
`;

test('audit_is_generated_from_the_verifies_index: Lean names the theorems, the index must agree', () => {
  const sites = indexLean('lean/Strata/X.lean', AUDITED);
  assert.deepEqual(sites.map((s) => s.qualified), ['Strata.top', 'Strata.inMutual', 'Strata.Query.nested', 'Other.rooted']);
  assert.ok(AUDIT_LEAN.includes('import Strata.Claims\n'));
  assert.ok(AUDIT_LEAN.includes('collectAxioms'));
  assert.deepEqual(auditProblems(parseAudit(AUDIT_OUT), sites.slice(0, 2)).filter((p) => !p.startsWith('Lean finds')), []);
});

const row = (name, refs, axioms, module = 'Strata.X') => `AUDIT ${JSON.stringify({ name, module, private: false, doc: `Verifies: ${refs}`, axioms })}`;
const AUDIT_OUT = [
  row('Strata.top', 'KRN-901', []),
  row('Strata.inMutual', 'KRN-902', ['Classical.choice', 'Quot.sound', 'propext']),
  row('Strata.Query.nested', 'KRN-903', ['propext', 'sorryAx']),
  row('Other.rooted', 'KRN-904', ['Other.trustMe']),
  'some other output',
].join('\n');

test('a_theorem_resting_on_a_sorry_lemma_fails: the audit fails what the lake log passes', () => {
  const sites = indexLean('lean/Strata/X.lean', AUDITED);
  const audit = parseAudit(AUDIT_OUT);
  assert.deepEqual(audit.get('Strata.inMutual').axioms, ['Classical.choice', 'Quot.sound', 'propext']);
  const lake = parseLake('✔ [1/1] Built Strata.X\n');
  const outcome = (name) => leanOutcome(sites.find((s) => s.name.endsWith(name)), lake, 'lean', audit);
  assert.equal(outcome('top'), 'passed');
  assert.equal(outcome('inMutual'), 'passed');
  assert.equal(outcome('nested'), 'failed');
  assert.equal(leanOutcome(sites[2], lake), 'passed', 'without the audit the sorry lemma is not seen');
  assert.match(axiomProblem(audit, sites[2]), /sorryAx/);
  assert.match(axiomProblem(new Map(), sites[0]), /not in the Lean audit/);
});

test('a_forbidden_axiom_or_keyword_fails: other axioms and forbidden words, not in comments', () => {
  const sites = indexLean('lean/Strata/X.lean', AUDITED);
  assert.match(axiomProblem(parseAudit(AUDIT_OUT), sites[3]), /Other\.trustMe/);
  const text = '-- native_decide in a comment\n/- opaque in a block -/\ntheorem t : True := by native_decide\nopaque secret : Nat\npartial def loop : Nat → Nat := loop\naxiom cheat : False\n'
    + 'theorem n : 1 = 1 := by decide +native\ntheorem r : True := Lean.ofReduceBool\nelab_rules : command | _ => pure ()\n';
  assert.deepEqual(forbiddenLean('lean/Strata/Y.lean', text).map((h) => `${h.line}:${h.word}`),
    ['3:native_decide', '4:opaque', '5:partial', '6:axiom', '7:native', '8:Lean.ofReduceBool', '9:elab_rules']);
  assert.deepEqual(forbiddenLean('lean/Strata/Z.lean', 'theorem t : Foo.partial_sum = Nat.axiom_free := rfl\n'), [], 'dotted names are not the words');
});

test('a_quote_in_a_char_literal_hides_no_code: the lexer sees past it', () => {
  const text = "namespace Strata\ndef q₁ : Char := '\"'\naxiom unsound : 2 = 3\ndef q₂ : Char := '\"'\ndef e : Char := '\\''\naxiom two : 1 = 2\nend Strata\n";
  assert.deepEqual(forbiddenLean('lean/Strata/Q.lean', text).map((h) => `${h.line}:${h.word}`), ['3:axiom', '6:axiom']);
});

test('an_indented_or_modified_scope_is_tracked: names through indented namespaces and noncomputable sections', () => {
  const text = 'namespace Strata\nnoncomputable section\n  namespace Bad\n/-- Verifies: SCL-001 -/\ntheorem good : 1 = 1 := rfl\n  end Bad\nend\n/-- Verifies: SCL-002 -/\ntheorem after : 1 = 1 := rfl\nend Strata\n';
  assert.deepEqual(indexLean('lean/Strata/X.lean', text).map((s) => s.qualified), ['Strata.Bad.good', 'Strata.after']);
});

test('a_misnamed_or_unindexed_theorem_fails: Lean is the authority on what is audited', () => {
  const site = indexLean('lean/Strata/X.lean', '/-- Verifies: SCL-001 -/\ntheorem good : 1 = 1 := rfl\n')[0];
  // the index says Strata.X's good, Lean finds another declaration of that name elsewhere, and a theorem the index missed
  const audit = parseAudit([row('good', 'SCL-009', [], 'Strata.Other'), row('Strata.Bad.good', 'SCL-001', ['Strata.unsound'])].join('\n'));
  assert.match(axiomProblem(audit, site), /in Strata\.Other for Lean/);
  assert.match(axiomProblem(parseAudit(row('good', 'SCL-009', [])), site), /verifies SCL-009 for Lean/);
  assert.deepEqual(auditCoverage(audit, [site]), ["Lean finds Strata.Bad.good verifying SCL-001, which the gate's index does not"]);
});

const scl = (refs, extra) => `AUDIT ${JSON.stringify({ name: 'good', module: 'Strata.X', doc: `Verifies: ${refs}`, axioms: [], statement: '∀ n, n = n', ...extra })}`;

test('an_scl_theorem_needs_a_witness_and_a_broken_variant: Lean checks each, the gate requires them', () => {
  const site = indexLean('lean/Strata/X.lean', '/-- Verifies: SCL-001 -/\ntheorem good : 1 = 1 := rfl\n')[0];
  const ok = { name: 'w', problem: '', axioms: [] };
  assert.match(axiomProblem(parseAudit(scl('SCL-001', {})), site), /names no Witness:/);
  assert.match(axiomProblem(parseAudit(scl('SCL-001', { witness: ok })), site), /names no Broken:/);
  assert.equal(axiomProblem(parseAudit(scl('SCL-001', { witness: ok, broken: ok })), site), null);
  assert.match(axiomProblem(parseAudit(scl('SCL-001', { witness: { name: 'w', problem: 'w states a proposition with binders', axioms: [] }, broken: ok })), site), /binders/);
  assert.match(axiomProblem(parseAudit(scl('SCL-001', { witness: { ...ok, axioms: ['sorryAx'] }, broken: ok })), site), /w depends on sorryAx/);
  const older = indexLean('lean/Strata/X.lean', '/-- Verifies: KRN-001 -/\ntheorem good : 1 = 1 := rfl\n')[0];
  assert.equal(axiomProblem(parseAudit(scl('KRN-001', {})), older), null, 'requirements outside the prefixes need neither');
});

test('a_changed_statement_fails_until_recorded: lean/statements.txt is the reviewed claim', () => {
  const audit = parseAudit(scl('SCL-001', { statement: '∀ n,\n  n = n', deps: '42' }));
  assert.equal(statementsText(audit), 'good\t42\t∀ n, n = n\n');
  assert.deepEqual(statementProblems(audit, 'good\t42\t∀ n, n = n\n'), []);
  assert.deepEqual(statementProblems(audit, 'good\t42\t∀ n, n ≤ n\n'), ['the statement of good changed']);
  assert.deepEqual(statementProblems(audit, 'good\t41\t∀ n, n = n\n'), ['a definition the statement of good rests on changed']);
  assert.deepEqual(statementProblems(audit, ''), ['good is not in lean/statements.txt']);
  assert.deepEqual(statementProblems(new Map(), 'gone\t1\tTrue\n'), ['gone is in lean/statements.txt but not in the audit']);
  assert.match(statementProblems(new Map(), 'no tab here\n')[0], /malformed line/);
});

test('node tests with a Verifies comment above are indexed by their title, and a declared check may name them', () => {
  const lines = ['// Verifies: DS-001, DS-002', "test('a title, with punctuation', () => {});", '', "test('no line', () => {});", '// prose', 'test("double", () => {});'];
  const found = indexJs('scripts/x.test.mjs', lines.join('\n'));
  assert.deepEqual(found.map((t) => [t.name, t.refs]), [['a title, with punctuation', ['DS-001', 'DS-002']]]);
  const checkedBy = ['scripts/x.test.mjs::a title, with punctuation', 'scripts/x.test.mjs::no line'];
  const result = evaluateEvidence({ requirements: [{ id: 'ds-001', ref: 'DS-001', milestone: 7, check: 'test', checkedBy }], jsTests: found, started: [] });
  assert.equal(result.checkProblems.length, 1);
  assert.match(result.checkProblems[0], /no line is not a test or theorem with a Verifies: line/);
});
