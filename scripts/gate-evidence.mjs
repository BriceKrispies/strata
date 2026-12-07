// The requirement-to-evidence check of the specification gate.
//
// A requirement of a started milestone, or held by a started scope (gate.json `startedScopes`: requirements
// chosen by ref prefix, by ref and by milestone exclusion), must have a passing proof. A proof is one of:
//   - a Rust `#[test]` whose doc comment holds a `Verifies: <REF>` line, and that the recorded
//     `cargo test` output (var/test-results/cargo-test.txt) shows as passed;
//   - a Lean theorem whose doc comment holds a `Verifies: <REF>` line, whose module the recorded
//     `lake build` output (var/test-results/lake-build.txt) shows as built, with no `sorry` and no error
//     inside the theorem. A theorem whose statement is `True` establishes nothing: it is reported and not counted;
//   - for a requirement realised by `construction`: the Exegra verdicts of the `m-` claims that model it,
//     all `verified` (var/exegra-verdicts.json, which the gate writes from `exegra claims`).
//
// A requirement may declare the check that holds it (`check`, `checkedBy`; specifications/README.md, "What holds a
// requirement"). The declaration is read against the code: a test it names must exist and carry a `Verifies:` line
// for the requirement, an m- claim it names must model the requirement, a contract it names must exist. A statement
// declared `documentation` is outside the counts.
//
// The check fails when a requirement held by a started milestone or scope has no passing proof, when a declared
// check does not stand, when a scope is malformed, and when a `Verifies:` line names a ref the specification does
// not have. A requirement that no started milestone or scope holds is counted as planned and is not held to the code.
//
// Only the pure functions below read nothing from disk; `collectEvidence` and the command line do.
//
//   node scripts/gate-evidence.mjs [--root <dir>] [--results-dir <dir>] [--verdicts <file>] [--spec <file>] [--config <file>]
//
// Staleness is not decided here. The gate record binds the recorded results to the specification and to
// every source file by content hash (scripts/spec-gate.mjs), so results recorded before a change are refused.
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readSpecValue } from './spec-parts.mjs';

// ---------------------------------------------------------------------------------------------
// Refs and `Verifies:` lines
// ---------------------------------------------------------------------------------------------

/** Whether `s` has the shape of a requirement ref: `KRN-001`, `EML-1562`, `MIG-602`, `A-B-12.3`. */
export function isRequirementRef(s) {
  const parts = s.split('-');
  if (parts.length < 2 || s.length > 40) return false;
  const last = parts.pop();
  const dot = last.indexOf('.');
  const num = dot < 0 ? last : last.slice(0, dot);
  const sub = dot < 0 ? undefined : last.slice(dot + 1);
  const digits = (x) => /^[0-9]{1,4}$/.test(x);
  const tag = /^[A-Z]*/.exec(num)[0].length;
  if (tag > 2 || !digits(num.slice(tag)) || (sub !== undefined && !digits(sub))) return false;
  return /^[A-Z]/.test(parts[0]) && parts.every((p) => /^[A-Z0-9]{1,10}$/.test(p));
}

/** The refs named by `Verifies: REF, REF` lines of a doc comment text, upper-cased, in order, once each. */
export function verifiesFromDoc(doc) {
  const out = [];
  for (const raw of doc.split('\n')) {
    const line = raw.trim().replace(/^[*-]+\s*/, '');
    const m = /^verifies(?::|\s)(.*)$/i.exec(line);
    if (!m) continue;
    for (const token of m[1].split(/[\s,;]+/)) {
      let t = token.replace(/^[`*[\]():]+|[`*[\]():]+$/g, '');
      if (t.endsWith('.')) t = t.slice(0, -1);
      t = t.toUpperCase();
      if (t && isRequirementRef(t) && !out.includes(t)) out.push(t);
    }
  }
  return out;
}

// ---------------------------------------------------------------------------------------------
// Rust: the `#[test]` functions that carry a `Verifies:` line
// ---------------------------------------------------------------------------------------------

function rustTokens(text) {
  const toks = [];
  let i = 0;
  let line = 1;
  const n = text.length;
  while (i < n) {
    const c = text[i];
    if (c === '\n') {
      line += 1;
      i += 1;
    } else if (/\s/.test(c)) {
      i += 1;
    } else if (c === '/' && text[i + 1] === '/') {
      let j = i;
      while (j < n && text[j] !== '\n') j += 1;
      const body = text.slice(i, j);
      // a doc comment, or a plain `//` comment above the test: the crates use both for `Verifies:`
      if (body.startsWith('///') && !body.startsWith('////')) toks.push({ t: 'doc', v: body.slice(3), line });
      else if (!body.startsWith('//!')) toks.push({ t: 'doc', v: body.slice(2), line });
      i = j;
    } else if (c === '/' && text[i + 1] === '*') {
      const isDoc = text[i + 2] === '*' && text[i + 3] !== '*' && text[i + 3] !== '/';
      const startLine = line;
      let depth = 1;
      let j = i + 2;
      while (j < n && depth > 0) {
        if (text[j] === '/' && text[j + 1] === '*') {
          depth += 1;
          j += 2;
        } else if (text[j] === '*' && text[j + 1] === '/') {
          depth -= 1;
          j += 2;
        } else {
          if (text[j] === '\n') line += 1;
          j += 1;
        }
      }
      if (isDoc) toks.push({ t: 'doc', v: text.slice(i + 3, j - 2), line: startLine });
      i = j;
    } else if (c === '"' || ((c === 'r' || c === 'b') && /^(?:b?r#*"|b")/.test(text.slice(i, i + 12)))) {
      // a string, a byte string or a raw string: skipped
      const raw = /^b?r(#*)"/.exec(text.slice(i, i + 12));
      let j;
      if (raw) {
        const close = `"${raw[1]}`;
        j = text.indexOf(close, i + raw[0].length);
        j = j < 0 ? n : j + close.length;
      } else {
        j = i + (c === 'b' ? 2 : 1);
        while (j < n && text[j] !== '"') j += text[j] === '\\' ? 2 : 1;
        j += 1;
      }
      for (let k = i; k < Math.min(j, n); k += 1) if (text[k] === '\n') line += 1;
      toks.push({ t: 'str', v: '', line });
      i = j;
    } else if (c === "'") {
      // a char literal, or a lifetime
      if (text[i + 1] === '\\') {
        let j = i + 2;
        while (j < n && text[j] !== "'") j += 1;
        i = j + 1;
      } else if (text[i + 2] === "'") {
        i += 3;
      } else {
        i += 1;
      }
    } else if (/[A-Za-z_]/.test(c)) {
      let j = i + 1;
      while (j < n && /[A-Za-z0-9_]/.test(text[j])) j += 1;
      toks.push({ t: 'id', v: text.slice(i, j), line });
      i = j;
    } else {
      toks.push({ t: 'p', v: c, line });
      i += 1;
    }
  }
  return toks;
}

/**
 * Where a Rust file's tests run: the variants `{prefix, binaries}` it can be compiled as, that is the module path
 * its test names start with and the binaries that can report them. A file of tests/ is a binary of its own and
 * may also be mounted as a module of another binary (`mod x;` or `#[path = "x.rs"] mod x;` in tests/y.rs),
 * which is how the crates gather their integration tests (`crateInfo[dir].mounts`).
 */
export function rustFileScope(path, crateInfo = {}) {
  const m = /^crates\/([^/]+)\/(src|tests)\/(.+)\.rs$/.exec(path);
  if (!m) return [];
  const mounts = (crateInfo[m[1]]?.mounts ?? {})[`${m[2]}/${m[3]}.rs`] ?? [];
  return [rustOwnScope(m, crateInfo), ...mounts.map((x) => ({ prefix: [x.mod], binaries: [x.binary] }))];
}

function rustOwnScope(m, crateInfo) {
  const [, dir, kind, rest] = m;
  const pkg = (crateInfo[dir]?.name ?? dir).replace(/-/g, '_');
  const lib = (crateInfo[dir]?.lib ?? pkg).replace(/-/g, '_');
  const segs = rest.split('/');
  if (kind === 'tests') {
    if (segs.length === 1) return { prefix: [], binaries: [segs[0]] };
    const [stem, ...more] = segs;
    if (more.length === 1 && more[0] === 'main') return { prefix: [], binaries: [stem] };
    return { prefix: more[more.length - 1] === 'mod' ? more.slice(0, -1) : more, binaries: [stem] };
  }
  if (segs[0] === 'bin') {
    if (segs.length === 2) return { prefix: [], binaries: [segs[1]] };
    const [, stem, ...more] = segs;
    return { prefix: more.length === 1 && more[0] === 'main' ? [] : more, binaries: [stem] };
  }
  const prefix = segs[segs.length - 1] === 'mod' ? segs.slice(0, -1) : segs;
  if (prefix.length === 1 && (prefix[0] === 'lib' || prefix[0] === 'main')) return { prefix: [], binaries: [...new Set([pkg, lib])] };
  return { prefix, binaries: [...new Set([pkg, lib])] };
}

/**
 * The `#[test]` functions of one Rust file that have a `Verifies:` doc line:
 * `{file, line, name, binaries, refs}`. `name` is the path cargo prints for the test.
 */
export function indexRust(path, text, crateInfo = {}) {
  const variants = rustFileScope(path, crateInfo);
  const toks = rustTokens(text);
  const out = [];
  const stack = [];
  let docs = [];
  let isTest = false;
  let pendingMod = null;
  for (let i = 0; i < toks.length; i += 1) {
    const tk = toks[i];
    if (tk.t === 'doc') {
      docs.push(tk.v.replace(/^ /, ''));
    } else if (tk.v === '#' && (toks[i + 1]?.v === '[' || (toks[i + 1]?.v === '!' && toks[i + 2]?.v === '['))) {
      const inner = toks[i + 1].v === '!';
      let j = i + (inner ? 3 : 2);
      const start = j;
      let depth = 1;
      while (j < toks.length && depth > 0) {
        if (toks[j].v === '[') depth += 1;
        else if (toks[j].v === ']') depth -= 1;
        j += 1;
      }
      if (!inner) {
        const path = [];
        for (let k = start; k < j - 1; k += 1) {
          if (toks[k].t === 'id') path.push(toks[k].v);
          else if (toks[k].v !== ':') break;
        }
        if (['test', 'rstest'].includes(path[path.length - 1])) isTest = true;
      }
      i = j - 1;
    } else if (tk.t === 'id' && tk.v === 'mod' && toks[i + 1]?.t === 'id' && toks[i + 2]?.v === '{') {
      pendingMod = toks[i + 1].v;
    } else if (tk.t === 'id' && tk.v === 'fn' && toks[i + 1]?.t === 'id') {
      if (isTest) {
        const refs = verifiesFromDoc(docs.join('\n'));
        if (refs.length > 0) {
          const inner = [...stack.filter((s) => s !== null), toks[i + 1].v];
          const names = variants.map((v) => ({ name: [...v.prefix, ...inner].join('::'), binaries: v.binaries }));
          out.push({ file: path, line: tk.line, name: names[0]?.name ?? inner.join('::'), names, refs });
        }
      }
      docs = [];
      isTest = false;
    } else if (tk.v === '{') {
      stack.push(pendingMod);
      pendingMod = null;
      docs = [];
      isTest = false;
    } else if (tk.v === '}') {
      stack.pop();
      docs = [];
      isTest = false;
    } else if (tk.v === ';') {
      docs = [];
      isTest = false;
    }
  }
  return out;
}

const RANK = { passed: 0, ignored: 1, failed: 2 };

/**
 * The outcomes in the output of `cargo test`: `{name, outcome, binary}` for each `test NAME ... ok|FAILED|ignored`.
 * The recorded text is stdout followed by stderr, so the `Running ... (target\debug\deps\x-hash.exe)` headers are
 * at the end; the n-th `running N tests` block of stdout belongs to the n-th header. When the counts differ the
 * binary is unknown (`null`) and a result is matched by its name alone.
 */
export function parseCargo(text) {
  const lines = text.split('\n').map((l) => l.replace(/\r$/, ''));
  const headers = [];
  for (const l of lines) {
    const run = /^\s+Running (?:unittests )?(.*?) \((.*)\)\s*$/.exec(l);
    if (run) {
      const exe = run[2].split(/[\\/]/).pop().replace(/\.exe$/, '').replace(/-[0-9a-f]{16}$/, '');
      headers.push(exe);
      continue;
    }
    if (/^\s+Doc-tests /.test(l)) headers.push('doc-tests');
  }
  const blocks = lines.reduce((n, l) => n + (/^running \d+ tests?$/.test(l) ? 1 : 0), 0);
  const known = blocks > 0 && blocks === headers.length;
  const results = [];
  const outcome = (word) => (word === 'ok' ? 'passed' : word === 'FAILED' ? 'failed' : 'ignored');
  let block = -1;
  // A test that prints while it runs puts its output between `test NAME ... ` and the result, so the
  // result then stands at the start of a later line. The pending names wait for it, in order.
  const pending = [];
  for (const l of lines) {
    if (/^running \d+ tests?$/.test(l)) {
      block += 1;
      pending.length = 0;
      continue;
    }
    const m = /^test (\S+) \.\.\. (.*)$/.exec(l);
    if (m) {
      const done = /^(ok|FAILED|ignored)\b/.exec(m[2]);
      if (done) results.push({ name: m[1], outcome: outcome(done[1]), binary: known ? headers[block] ?? null : null });
      else pending.push({ name: m[1], binary: known ? headers[block] ?? null : null });
      continue;
    }
    const late = /^(ok|FAILED|ignored)\b/.exec(l);
    if (late && pending.length) results.push({ ...pending.shift(), outcome: outcome(late[1]) });
  }
  return results;
}

/** The outcome of a Rust test site against parsed cargo results: 'passed', 'failed', 'ignored' or null (no result). */
export function rustOutcome(site, results) {
  let worst = null;
  for (const r of results) {
    if (!site.names.some((v) => v.name === r.name && (r.binary === null || v.binaries.includes(r.binary)))) continue;
    if (worst === null || RANK[r.outcome] > RANK[worst]) worst = r.outcome;
  }
  return worst;
}

// ---------------------------------------------------------------------------------------------
// JavaScript: node:test tests that carry a `Verifies:` line
// ---------------------------------------------------------------------------------------------

/**
 * The top-level `test('title', ...)` calls of one node:test file with a `Verifies:` comment directly above:
 * `{file, line, name, refs}`, `name` the title. Their results are not recorded, so they prove nothing by
 * themselves; they let a requirement's declared check name them (`<file>::<title>`).
 */
export function indexJs(path, text) {
  const lines = text.split('\n');
  const out = [];
  for (let i = 0; i < lines.length; i += 1) {
    const m = /^test\((?:'((?:[^'\\]|\\.)*)'|"((?:[^"\\]|\\.)*)"|`([^`$]*)`)/.exec(lines[i]);
    if (!m) continue;
    const comment = [];
    for (let j = i - 1; j >= 0 && /^\s*\/\//.test(lines[j]); j -= 1) comment.unshift(lines[j].replace(/^\s*\/\/+/, ''));
    const refs = verifiesFromDoc(comment.join('\n'));
    if (refs.length > 0) out.push({ file: path, line: i + 1, name: (m[1] ?? m[2] ?? m[3]).replace(/\\(.)/g, '$1'), refs });
  }
  return out;
}

// ---------------------------------------------------------------------------------------------
// Lean: theorems that carry a `Verifies:` line
// ---------------------------------------------------------------------------------------------

function leanLex(text) {
  const toks = [];
  const comments = [];
  let i = 0;
  let line = 1;
  let col = 0;
  let lineStart = true;
  const n = text.length;
  const advance = (k) => {
    for (let j = 0; j < k; j += 1) {
      if (text[i + j] === '\n') {
        line += 1;
        col = 0;
        lineStart = true;
      } else {
        col += 1;
      }
    }
    i += k;
  };
  while (i < n) {
    const c = text[i];
    if (c === '\n' || c === ' ' || c === '\t' || c === '\r') {
      advance(1);
    } else if (c === '-' && text[i + 1] === '-') {
      let j = i;
      while (j < n && text[j] !== '\n') j += 1;
      advance(j - i);
    } else if (c === '/' && text[i + 1] === '-') {
      const startLine = line;
      const own = lineStart;
      const kind = text[i + 2] === '-' ? 'doc' : text[i + 2] === '!' ? 'module' : 'block';
      let depth = 1;
      let j = i + 2;
      while (j < n && depth > 0) {
        if (text[j] === '/' && text[j + 1] === '-') {
          depth += 1;
          j += 2;
        } else if (text[j] === '-' && text[j + 1] === '/') {
          depth -= 1;
          j += 2;
        } else {
          j += 1;
        }
      }
      const body = text.slice(i, j);
      advance(j - i);
      comments.push({ kind, own, startLine, endLine: line, text: body.replace(/^\/-[-!]?/, '').replace(/-\/$/, '') });
    } else if (c === "'" && (text[i + 1] === '\\' || text[i + 1 + (text.codePointAt(i + 1) > 0xffff ? 2 : 1)] === "'")) {
      let j = i + 1;
      if (text[j] === '\\') {
        j += 2;
        while (j < n && text[j] !== "'") j += 1;
      } else {
        j += text.codePointAt(j) > 0xffff ? 2 : 1;
      }
      toks.push({ t: 'c', v: "'", line, col, first: lineStart });
      lineStart = false;
      advance(Math.min(j + 1, n) - i);
    } else if (c === 'r' && /^#*"/.test(text.slice(i + 1, i + 260))) {
      const hashes = /^#*/.exec(text.slice(i + 1))[0];
      const close = '"' + hashes;
      const j = text.indexOf(close, i + 2 + hashes.length);
      toks.push({ t: 's', v: '"', line, col, first: lineStart });
      lineStart = false;
      advance((j < 0 ? n : j + close.length) - i);
    } else if (c === '«') {
      const j = text.indexOf('»', i);
      toks.push({ t: 'id', v: text.slice(i + 1, j < 0 ? n : j), line, col, first: lineStart });
      lineStart = false;
      advance((j < 0 ? n : j + 1) - i);
    } else if (c === '"') {
      let j = i + 1;
      while (j < n && text[j] !== '"') j += text[j] === '\\' ? 2 : 1;
      toks.push({ t: 's', v: '"', line, col, first: lineStart });
      lineStart = false;
      advance(Math.min(j + 1, n) - i);
    } else if (/[\p{L}_]/u.test(c)) {
      let j = i + 1;
      while (j < n && /[\p{L}\p{N}_'.!?]/u.test(text[j])) j += 1;
      const word = text.slice(i, j).replace(/\.+$/, '');
      toks.push({ t: 'id', v: word, line, col, first: lineStart });
      lineStart = false;
      advance(word.length);
    } else {
      toks.push({ t: 'p', v: c, line, col, first: lineStart });
      lineStart = false;
      advance(1);
    }
  }
  return { toks, comments };
}

const SCOPE_MODIFIERS = new Set(['noncomputable', 'public', 'private', 'protected']);
const LEAN_MODIFIERS = new Set(['private', 'protected', 'noncomputable', 'nonrec', 'partial', 'unsafe']);

/**
 * The theorems and lemmas of one Lean file that have a `Verifies:` doc comment:
 * `{file, module, name, startLine, endLine, refs, trivial, sorry}`. `module` is the dotted path of the file under `leanRoot`.
 */
export function indexLean(path, text, leanRoot = 'lean') {
  const rel = path.startsWith(`${leanRoot}/`) ? path.slice(leanRoot.length + 1) : path;
  const module = rel.replace(/\.lean$/, '').split('/').join('.');
  const { toks, comments } = leanLex(text);
  const out = [];
  // Open namespaces and sections, so that a theorem's full name can be printed by the audit.
  const scopes = [];
  for (let i = 0; i < toks.length; i += 1) {
    const tk = toks[i];
    const opener = tk.t === 'id' && (tk.first || (SCOPE_MODIFIERS.has(toks[i - 1]?.v) && toks[i - 1].first && toks[i - 1].line === tk.line));
    if (opener) {
      const next = toks[i + 1];
      const named = next && next.t === 'id' && next.line === tk.line ? next.v : '';
      if (tk.v === 'namespace') scopes.push({ ns: named });
      else if (tk.v === 'section' || tk.v === 'mutual') scopes.push({ ns: '' });
      else if (tk.v === 'end') scopes.pop();
    }
    if (tk.t !== 'id' || (tk.v !== 'theorem' && tk.v !== 'lemma')) continue;
    // walk back over modifiers and attributes to the first token of the command
    let first = i;
    for (;;) {
      const prev = toks[first - 1];
      if (prev && prev.t === 'id' && LEAN_MODIFIERS.has(prev.v)) {
        first -= 1;
      } else if (prev && prev.v === ']') {
        let k = first - 1;
        let depth = 0;
        for (; k >= 0; k -= 1) {
          if (toks[k].v === ']') depth += 1;
          else if (toks[k].v === '[') {
            depth -= 1;
            if (depth === 0) break;
          }
        }
        if (k > 0 && toks[k - 1].v === '@') first = k - 1;
        else break;
      } else {
        break;
      }
    }
    if (!toks[first].first) continue;
    // the doc comment directly above, through adjacent own-line comments
    const parts = [];
    let want = toks[first].line;
    const prevEnd = first > 0 ? toks[first - 1].line : 0;
    for (let k = comments.length - 1; k >= 0; k -= 1) {
      const cm = comments[k];
      if (cm.startLine >= want || cm.startLine < prevEnd) continue;
      if (!cm.own || cm.kind === 'module' || cm.endLine + 1 < want) break;
      parts.unshift(cm.text);
      want = cm.startLine;
    }
    const refs = verifiesFromDoc(parts.join('\n'));
    if (refs.length === 0) continue;
    // the command runs to the next token in column 0
    let end = i + 1;
    while (end < toks.length && !(toks[end].first && toks[end].col === 0)) end += 1;
    const endLine = end < toks.length ? toks[end].line - 1 : text.split('\n').length;
    const name = toks[i + 1]?.t === 'id' ? toks[i + 1].v : '';
    // the statement: after the first `:` outside brackets, up to `:=`, `where` or `|` outside brackets
    let depth = 0;
    let statement = null;
    for (let k = i + 2; k < end; k += 1) {
      const v = toks[k].v;
      if ('([{⟨'.includes(v)) depth += 1;
      else if (')]}⟩'.includes(v)) depth -= 1;
      else if (depth === 0 && statement === null && v === ':' && toks[k + 1]?.v !== '=') statement = [];
      else if (depth === 0 && statement !== null && ((v === ':' && toks[k + 1]?.v === '=') || v === 'where' || v === '|')) break;
      else if (statement !== null) statement.push(v);
    }
    const trivial = statement !== null && statement.length === 1 && statement[0] === 'True';
    const sorry = toks.slice(i, end).some((t) => t.t === 'id' && t.v === 'sorry');
    const qualified = name.startsWith('_root_.')
      ? name.slice('_root_.'.length)
      : [...scopes.map((s) => s.ns).filter(Boolean), name].join('.');
    out.push({ file: path, module, name, qualified, startLine: toks[first].line, endLine, refs, trivial, sorry });
  }
  return out;
}

/**
 * What `lake build` reported: the modules built (or replayed from its cache), the modules that failed,
 * and the `[file, line]` of each error and each `declaration uses 'sorry'` warning.
 */
export function parseLake(text) {
  const out = { built: new Set(), failed: new Set(), errors: [], sorries: [], completed: false };
  const norm = (p) => p.trim().replace(/\\/g, '/').replace(/^\.\//, '');
  for (const raw of text.split('\n')) {
    const line = raw.trim();
    if (line.includes('Build completed successfully')) out.completed = true;
    const prefixed = /^(error|warning): (.+?\.lean):(\d+):\d+:?\s*(.*)$/.exec(line);
    if (prefixed) {
      const [, level, file, ln, msg] = prefixed;
      if (level === 'error') out.errors.push([norm(file), Number(ln)]);
      else if (/declaration uses ['`]sorry['`]/.test(msg)) out.sorries.push([norm(file), Number(ln)]);
      continue;
    }
    const direct = /^(\.\/)?(\S+?\.lean):(\d+):\d+:\s*(.*)$/.exec(line);
    if (direct) {
      const [, , file, ln, msg] = direct;
      if (msg.startsWith('error')) out.errors.push([norm(file), Number(ln)]);
      else if (/declaration uses ['`]sorry['`]/.test(msg)) out.sorries.push([norm(file), Number(ln)]);
      continue;
    }
    const mark = line[0];
    const rest = /^[\u2714\u26a0\u2716\u2139]/.test(mark) ? line.slice(1).trim() : line;
    const progress = /^(?:\[\d+\/\d+\]\s+)?(Built|Building|Compiling|Replayed)\s+(\S+)/.exec(rest);
    if (!progress) continue;
    const module = progress[2].split(':')[0].replace(/[«»]/g, '');
    if (!/^[\p{L}«]/u.test(module)) continue;
    if (mark === '\u2716') out.failed.add(module);
    else if (progress[1] === 'Built' || progress[1] === 'Replayed') out.built.add(module);
  }
  return out;
}

const sameFile = (rel, file) => rel === file || rel.endsWith(`/${file}`) || file.endsWith(`/${rel}`);

/** The outcome of a Lean theorem against a parsed lake build: 'passed', 'failed' or null (the log says nothing of it). */
export function leanOutcome(site, lake, leanRoot = 'lean', audit = null) {
  const rel = site.file.startsWith(`${leanRoot}/`) ? site.file.slice(leanRoot.length + 1) : site.file;
  const inside = (list) => list.some(([f, l]) => sameFile(rel, f) && l >= site.startLine && l <= site.endLine);
  if (site.sorry || inside(lake.sorries) || inside(lake.errors)) return 'failed';
  if (lake.failed.has(site.module) || lake.errors.some(([f]) => sameFile(rel, f))) return 'failed';
  // The sorry check above sees only the theorem's own lines; the audit sees every lemma it rests on.
  if (audit && axiomProblem(audit, site)) return 'failed';
  return lake.built.has(site.module) ? 'passed' : null;
}

// ---------------------------------------------------------------------------------------------
// Lean audit: the axioms of every theorem a requirement names (D-8700)
// ---------------------------------------------------------------------------------------------

/** The axioms a proof the gate counts may use. `sorryAx` is not among them. */
export const ALLOWED_AXIOMS = new Set(['propext', 'Classical.choice', 'Quot.sound']);

/**
 * The words refused anywhere in code under lean/Strata: each lets a theorem pass without a kernel-checked proof,
 * or lets a module rewrite what the audit prints.
 */
export const FORBIDDEN_LEAN = new Set([
  'native_decide', 'native', 'ofReduceBool', 'implemented_by', 'extern', 'opaque', 'partial', 'axiom', 'unsafe',
  'elab', 'elab_rules', 'macro', 'macro_rules', 'syntax', 'run_cmd', 'initialize', 'builtin_initialize',
  'notation', 'infix', 'infixl', 'infixr', 'prefix', 'postfix', 'app_unexpander', 'delab', 'unexpander',
]);

/** lean/Audit.lean. Lean finds the Verifies: declarations itself, so no lexer mistake can choose what is audited. */
export const AUDIT_LEAN = "/-\nThe gate's Lean audit (D-8700). Lean, not the gate's lexer, finds every declaration of a Strata\nmodule whose doc comment says Verifies:, and prints one AUDIT line per declaration: its name,\nmodule, doc comment, statement, a hash of the Strata definitions the statement rests on, its\naxioms, and the checks of the Witness: and Broken: it names.\n-/\nimport Strata.Claims\nimport Lean\n\nopen Lean Meta Elab Command\n\n/-- The arguments a statement takes once definitions and lets are unfolded. A final `→ False` is\nthe statement of a negation, not an argument a witness can supply. -/\ndef auditArity (type : Expr) : MetaM Nat := do\n  forallTelescopeReducing type fun xs body => do\n    let body ← whnf body\n    if body.isConstOf ``False && xs.size > 0 then return xs.size - 1 else return xs.size\n\n/-- The one line of the doc comment that starts with `key`, or why there is not exactly one. -/\ndef auditDocName (doc key : String) : Except String (Option Name) :=\n  let lines := doc.splitOn \"\\n\"\n  if lines.any (fun line => !line.startsWith key && line.trimAscii.toString.startsWith key) then\n    .error s!\"a {key} line of the doc comment is indented\"\n  else match lines.filter (fun line => line.startsWith key) with\n  | [] => .ok none\n  | [line] => .ok (some (line.drop key.length).trimAscii.toString.toName)\n  | _ => .error s!\"the doc comment has more than one {key} line\"\n\n/-- `¬ A`, or `A → False` with `A` not depending on its binder: the proposition `A`. -/\ndef auditNeg? (e : Expr) : Option Expr :=\n  match e.not? with\n  | some p => some p\n  | none => match e with\n    | .forallE _ a b _ => if b.isConstOf ``False && !b.hasLooseBVars then some a else none\n    | _ => none\n\n/-- A witness proves a closed proposition by applying the theorem to every argument, hypotheses\nincluded, with no variable left free: so the hypotheses hold of at least one concrete case. -/\ndef auditWitness (thm w : Name) : MetaM String := do\n  let some info := (← getEnv).find? w | return s!\"{w} does not exist\"\n  let some value := info.value? (allowOpaque := true) | return s!\"{w} has no proof term\"\n  unless ← isProp info.type do return s!\"{w} is not a proof\"\n  let wt ← whnf info.type\n  -- a concrete negation witnesses a theorem that concludes False\n  let closed := match auditNeg? wt with | some p => !p.hasLooseBVars | none => !wt.isForall\n  unless closed do return s!\"{w} states a proposition with binders, not a concrete case\"\n  let n ← auditArity (← getConstInfo thm).type\n  if n == 0 then return s!\"{thm} takes no arguments once unfolded, so a witness shows nothing\"\n  let full := value.find? fun e => e.isAppOf thm && e.getAppNumArgs ≥ n && !e.hasLooseBVars\n  return if full.isSome then \"\" else s!\"{w} does not apply {thm} to all {n} arguments with none free\"\n\n/-- A broken variant proves a negation over a definition the theorem's statement uses, without\nusing the theorem. -/\ndef auditBroken (thm b : Name) : MetaM String := do\n  let some info := (← getEnv).find? b | return s!\"{b} does not exist\"\n  let some p := auditNeg? info.type | return s!\"{b} does not state a negation\"\n  if let some v := info.value? (allowOpaque := true) then\n    if v.getUsedConstants.contains thm then return s!\"{b} is proved from {thm}\"\n  let mine := (← getConstInfo thm).type.getUsedConstants.filter (`Strata).isPrefixOf\n  return if p.getUsedConstants.any mine.contains then \"\" else s!\"{b} shares no Strata definition with {thm}\"\n\n/-- The Strata definitions reachable from `todo`, each with its type, value and constructors. -/\npartial def auditVisit (env : Environment) : List Name → NameSet → Array String → Array String\n  | [], _, acc => acc\n  | n :: rest, seen, acc =>\n    if seen.contains n || !(`Strata).isPrefixOf n then auditVisit env rest seen acc\n    else\n      let seen := seen.insert n\n      match env.find? n with\n      | none => auditVisit env rest seen acc\n      | some info =>\n        let body := match info with\n          | .defnInfo d => [d.value]\n          | .opaqueInfo d => [d.value]\n          | _ => []\n        let ctors := match info with | .inductInfo d => d.ctors | _ => []\n        let parts := [info.type] ++ body ++ ctors.filterMap (fun c => (env.find? c).map (·.type))\n        let used := parts.foldl (fun us e => us ++ e.getUsedConstants.toList) []\n        auditVisit env (used ++ ctors ++ rest) seen (acc.push s!\"{n}:{parts.map toString}\")\n\n/-- A hash of every Strata definition a statement rests on, through the definitions they use:\nchanging one changes what the theorem claims. -/\ndef auditDeps (env : Environment) (type : Expr) : String :=\n  let acc := auditVisit env type.getUsedConstants.toList {} #[]\n  s!\"{(\"\\n\".intercalate (acc.qsort (· < ·)).toList).hash}\"\n\ndef auditCheck (thm : Name) (key : String) (doc : String) (check : Name → Name → MetaM String) : CommandElabM Json := do\n  match auditDocName doc key with\n  | .error e => return Json.mkObj [(\"name\", toJson \"\"), (\"problem\", toJson e), (\"axioms\", toJson ([] : List String))]\n  | .ok none => return Json.null\n  | .ok (some w) =>\n    let problem ← liftTermElabM (check thm w)\n    let axioms ← if ((← getEnv).find? w).isSome then collectAxioms w else pure #[]\n    return Json.mkObj [(\"name\", toJson w.toString), (\"problem\", toJson problem),\n      (\"axioms\", toJson ((axioms.map (·.toString)).qsort (· < ·)))]\n\nrun_cmd do\n  let env ← getEnv\n  let mut rows : Array (String × Json) := #[]\n  for (name, info) in env.constants.toList do\n    let some idx := env.getModuleIdxFor? name | continue\n    let some mod := env.header.moduleNames[idx.toNat]? | continue\n    unless (`Strata).isPrefixOf mod do continue\n    let some doc ← findDocString? env name | continue\n    unless (doc.splitOn \"Verifies:\").length > 1 do continue\n    let axioms ← collectAxioms name\n    let statement ← liftTermElabM <| withOptions (fun o => (o.setBool `pp.explicit true).setBool `pp.universes true) do\n      return (← ppExpr info.type).pretty 100000\n    let deps := auditDeps env info.type\n    let user := (privateToUserName? name).getD name\n    let row := Json.mkObj [(\"name\", toJson user.toString), (\"module\", toJson mod.toString),\n      (\"doc\", toJson doc), (\"statement\", toJson statement), (\"deps\", toJson deps),\n      (\"axioms\", toJson ((axioms.map (·.toString)).qsort (· < ·))),\n      (\"witness\", ← auditCheck name \"Witness:\" doc auditWitness),\n      (\"broken\", ← auditCheck name \"Broken:\" doc auditBroken)]\n    rows := rows.push (user.toString, row)\n  for (_, row) in rows.qsort (·.1 < ·.1) do\n    IO.println s!\"AUDIT {row.compress}\"\n  -- Every theorem of a Strata module, for the proof obligations of `crates/verification`.\n  let mut theorems : Array (String × Json) := #[]\n  for (name, info) in env.constants.toList do\n    let .thmInfo _ := info | continue\n    let some idx := env.getModuleIdxFor? name | continue\n    let some mod := env.header.moduleNames[idx.toNat]? | continue\n    unless (`Strata).isPrefixOf mod && !name.isInternal do continue\n    let axioms ← collectAxioms name\n    let user := (privateToUserName? name).getD name\n    theorems := theorems.push (user.toString, Json.mkObj [(\"name\", toJson user.toString),\n      (\"axioms\", toJson ((axioms.map (·.toString)).qsort (· < ·)))])\n  for (_, row) in theorems.qsort (·.1 < ·.1) do\n    IO.println s!\"AXIOMS {row.compress}\"\n";

/** Requirements whose theorems must also name a Witness: (a concrete case) and a Broken: variant (D-8700). */
export const WITNESS_PREFIXES = ['SCL-'];

/** The output of `lean Audit.lean`: a map from full name to `{module, doc, refs, axioms}` of each Verifies: declaration. */
export function parseAudit(text) {
  const out = new Map();
  for (const line of text.split(/\r?\n/)) {
    if (!line.startsWith('AUDIT ')) continue;
    const row = JSON.parse(line.slice('AUDIT '.length));
    out.set(row.name, {
      module: row.module, doc: row.doc, refs: verifiesFromDoc(row.doc), axioms: row.axioms,
      statement: row.statement == null ? null : row.statement.replace(/\s*\n\s*/g, ' '),
      deps: row.deps ?? null, witness: row.witness ?? null, broken: row.broken ?? null,
    });
  }
  return out;
}

/** Why a theorem's audit fails, or null: Lean does not find it in its module with its refs, or it rests on an axiom that is not allowed. */
export function axiomProblem(audit, site) {
  const row = audit.get(site.qualified);
  if (row === undefined) return `${site.qualified} is not in the Lean audit`;
  if (row.module !== site.module) return `${site.qualified} is in ${row.module} for Lean, not ${site.module}`;
  const same = row.refs.length === site.refs.length && site.refs.every((r) => row.refs.includes(r));
  if (!same) return `${site.qualified} verifies ${row.refs.join(', ')} for Lean, not ${site.refs.join(', ')}`;
  const bad = row.axioms.filter((a) => !ALLOWED_AXIOMS.has(a));
  if (bad.length > 0) return `${site.qualified} depends on ${bad.join(', ')}`;
  if (!site.refs.some((r) => WITNESS_PREFIXES.some((p) => r.startsWith(p)))) return null;
  for (const [key, check] of [['Witness:', row.witness], ['Broken:', row.broken]]) {
    if (!check) return `${site.qualified} names no ${key}`;
    if (check.problem) return check.problem;
    const worse = check.axioms.filter((a) => !ALLOWED_AXIOMS.has(a));
    if (worse.length > 0) return `${check.name} depends on ${worse.join(', ')}`;
  }
  return null;
}

/**
 * lean/statements.txt: each audited theorem's statement as Lean prints it with every argument explicit,
 * and a hash of the Strata definitions it rests on, one per line, so a changed claim is a reviewed diff.
 */
export function statementsText(audit) {
  return [...audit.entries()].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
    .map(([name, row]) => `${name}\t${row.deps}\t${row.statement}`).join('\n') + '\n';
}

/** Each theorem whose statement differs from lean/statements.txt, or is missing from it. */
export function statementProblems(audit, recorded) {
  const out = [];
  const known = new Map();
  for (const line of recorded.replace(/\r\n/g, '\n').split('\n').filter(Boolean)) {
    const [name, deps, ...rest] = line.split('\t');
    if (rest.length === 0) out.push(`lean/statements.txt has a malformed line: ${line.slice(0, 60)}`);
    else known.set(name, { deps, statement: rest.join('\t') });
  }
  for (const [name, row] of audit) {
    const was = known.get(name);
    if (!was) out.push(`${name} is not in lean/statements.txt`);
    else if (was.statement !== row.statement) out.push(`the statement of ${name} changed`);
    else if (was.deps !== row.deps) out.push(`a definition the statement of ${name} rests on changed`);
  }
  for (const name of known.keys()) if (!audit.has(name)) out.push(`${name} is in lean/statements.txt but not in the audit`);
  return out;
}

/** Each Verifies: declaration Lean finds that the gate's index does not: the index has misread its file. */
export function auditCoverage(audit, sites) {
  const indexed = new Set(sites.map((s) => s.qualified));
  return [...audit.entries()].filter(([name, row]) => row.refs.length > 0 && !indexed.has(name))
    .map(([name, row]) => `Lean finds ${name} verifying ${row.refs.join(', ')}, which the gate's index does not`);
}

/** Every audit problem of a checkout's Lean theorems. */
export function auditProblems(audit, sites) {
  return [...sites.map((s) => axiomProblem(audit, s)).filter(Boolean), ...auditCoverage(audit, sites)];
}

/** Each forbidden word in the code of one Lean file, outside comments and strings: `{file, line, word}`. */
export function forbiddenLean(path, text) {
  return leanLex(text).toks.filter((t) => t.t === 'id' && t.v.split('.').some((w) => FORBIDDEN_LEAN.has(w))).map((t) => ({ file: path, line: t.line, word: t.v }));
}

// ---------------------------------------------------------------------------------------------
// The check
// ---------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------
// Scopes: `startedScopes` in gate.json hold requirements by ref prefix and ref, not only by milestone
// ---------------------------------------------------------------------------------------------

const SCOPE_KEYS = new Set(['name', 'prefixes', 'refs', 'excludeMilestones']);
const nonEmptyStrings = (v) => Array.isArray(v) && v.every((x) => typeof x === 'string' && x.trim() !== '');
const isScopeObject = (s) => s !== null && typeof s === 'object' && !Array.isArray(s);

/**
 * The problems in `startedScopes` of gate.json, as messages: an unknown key, a missing name or a repeated one,
 * a scope with neither prefixes nor refs, a prefix that matches no requirement, a ref that is not a requirement.
 * `requirements` is every requirement claim of the specification, documentation ones included.
 */
export function scopeProblems(scopes, requirements) {
  if (scopes === undefined) return [];
  if (!Array.isArray(scopes)) return ['gate.json: startedScopes must be an array of scopes'];
  const refs = requirements.map((r) => String(r.ref ?? '').toUpperCase()).filter((x) => x !== '');
  const refSet = new Set(refs);
  const prefixMatches = (p) => refs.some((ref) => ref.startsWith(p.toUpperCase()));
  const names = new Set();
  const problems = [];
  scopes.forEach((scope, i) => {
    if (!isScopeObject(scope)) {
      problems.push(`startedScopes[${i}]: a scope must be an object`);
      return;
    }
    const label = typeof scope.name === 'string' && scope.name.trim() !== '' ? `scope ${scope.name}` : `startedScopes[${i}]`;
    for (const key of Object.keys(scope)) {
      if (!SCOPE_KEYS.has(key)) problems.push(`${label}: unknown key "${key}" (the keys are name, prefixes, refs, excludeMilestones)`);
    }
    if (typeof scope.name !== 'string' || scope.name.trim() === '') problems.push(`${label}: name must be a non-empty string`);
    else if (names.has(scope.name)) problems.push(`${label}: the name is given to two scopes`);
    else names.add(scope.name);
    if (scope.prefixes !== undefined && !nonEmptyStrings(scope.prefixes)) problems.push(`${label}: prefixes must be an array of non-empty strings`);
    if (scope.refs !== undefined && !nonEmptyStrings(scope.refs)) problems.push(`${label}: refs must be an array of non-empty strings`);
    if (scope.excludeMilestones !== undefined && !(Array.isArray(scope.excludeMilestones) && scope.excludeMilestones.every(Number.isInteger))) {
      problems.push(`${label}: excludeMilestones must be an array of milestone numbers`);
    }
    const prefixes = nonEmptyStrings(scope.prefixes) ? scope.prefixes : [];
    const listed = nonEmptyStrings(scope.refs) ? scope.refs : [];
    if (prefixes.length === 0 && listed.length === 0) problems.push(`${label}: neither prefixes nor refs, so it holds no requirement`);
    for (const p of prefixes) if (!prefixMatches(p)) problems.push(`${label}: prefix "${p}" matches no requirement`);
    for (const x of listed) if (!refSet.has(x.toUpperCase())) problems.push(`${label}: ref "${x}" is not a requirement of the specification`);
  });
  return problems;
}

/**
 * The scopes as they hold requirements: `{name, prefixes, refs, excludeMilestones}`, the refs and prefixes upper-cased.
 * An entry without a name is left out here; `scopeProblems` reports it.
 */
export function normaliseScopes(scopes) {
  if (!Array.isArray(scopes)) return [];
  const upper = (v) => (nonEmptyStrings(v) ? v.map((x) => x.toUpperCase()) : []);
  return scopes
    .filter((s) => isScopeObject(s) && typeof s.name === 'string' && s.name.trim() !== '')
    .map((s) => ({
      name: s.name,
      prefixes: upper(s.prefixes),
      refs: upper(s.refs),
      excludeMilestones: Array.isArray(s.excludeMilestones) ? s.excludeMilestones.filter(Number.isInteger) : [],
    }));
}

/** Whether a normalised scope holds a requirement: its ref has a listed prefix or is listed, and its milestone is not excluded. */
export function scopeMatches(scope, requirement) {
  const ref = String(requirement.ref ?? '').toUpperCase();
  if (ref === '' || scope.excludeMilestones.includes(requirement.milestone)) return false;
  return scope.prefixes.some((p) => ref.startsWith(p)) || scope.refs.includes(ref);
}

/**
 * Judge every requirement.
 *   requirements  claims of kind requirement: `{id, ref, milestone, realisation, check, checkedBy}`; those with check `documentation` are left out of every count
 *   knownRefs     every ref the specification defines (contracts too), upper-case; defaults to the requirements' refs.
 *                 A `Verifies:` line naming a ref outside it is reported; one naming a known ref that is not a
 *                 requirement (a contract) is accepted and proves nothing.
 *   modelClaims   the `m-` claims: `{id, models}`
 *   verdicts      Exegra claim verdicts: `{claimId, status}[]`, or null when there are none
 *   rustTests     `indexRust` results, with `rustResults` from `parseCargo`
 *   jsTests       `indexJs` results (declared checks only: their results are not recorded)
 *   leanTheorems  `indexLean` results, with `lake` from `parseLake`
 *   started       the started milestone numbers
 * Returns `{ok, proven, unproven, unknownRefs, checkProblems, trivial, counts}`. `unproven` lists the started requirements with no passing proof.
 */
export function evaluateEvidence({ requirements: allRequirements, knownRefs = null, modelClaims = [], verdicts = null, rustTests = [], rustResults = [], jsTests = [], leanTheorems = [], lake = null, audit = null, started, scopes = [] }) {
  const startedSet = new Set(started);
  let requirements = allRequirements;
  const byRef = new Map();
  for (const r of requirements) if (r.ref) byRef.set(String(r.ref).toUpperCase(), r);

  // the proofs of each ref
  const proofs = new Map(); // REF -> [{kind, where, outcome}]
  const unknownRefs = [];
  const trivial = [];
  const known = knownRefs ? new Set(knownRefs) : new Set(byRef.keys());
  const add = (ref, proof) => {
    if (!known.has(ref)) {
      unknownRefs.push({ ref, where: proof.where });
      return;
    }
    if (!byRef.has(ref)) return;
    if (!proofs.has(ref)) proofs.set(ref, []);
    proofs.get(ref).push(proof);
  };
  const sites = { rust: rustTests.length, rustPassed: 0, lean: leanTheorems.length, leanPassed: 0 };
  for (const site of rustTests) {
    const outcome = rustOutcome(site, rustResults);
    if (outcome === 'passed') sites.rustPassed += 1;
    for (const ref of site.refs) add(ref, { kind: 'rust', where: `${site.file}:${site.line} ${site.name}`, outcome: outcome ?? 'no result' });
  }
  for (const site of leanTheorems) {
    const outcome = lake ? leanOutcome(site, lake, 'lean', audit) : null;
    const where = `${site.file}:${site.startLine} ${site.name}`;
    if (site.trivial) trivial.push(where);
    else if (outcome === 'passed') sites.leanPassed += 1;
    for (const ref of site.refs) add(ref, { kind: 'lean', where, outcome: site.trivial ? 'trivial' : outcome ?? 'no result' });
  }

  // A Lean theorem's strongest verdict is proved; it counts as verified here.
  const verdictOf = new Map((verdicts ?? []).map((v) => [v.claimId, v.method === 'lean-theorem' && v.status === 'proved' ? 'verified' : v.status]));
  const modellers = (r) => modelClaims.filter((c) => c.models === r.id || (r.ref && String(c.models).toUpperCase() === String(r.ref).toUpperCase()));

  // a declared check must exist and name the requirement back
  const checkProblems = [];
  for (const r of requirements) {
    if (!r.check || r.check === 'documentation') continue;
    const ref = String(r.ref ?? '').toUpperCase();
    const where = r.ref ?? r.id;
    for (const name of r.checkedBy ?? []) {
      if (r.check === 'test' || r.check === 'differential') {
        const at = name.indexOf('::');
        const file = name.slice(0, at);
        const fn = name.slice(at + 2);
        const rust = rustTests.find((s) => s.file === file && (s.name === fn || (s.names ?? []).some((n) => n.name === fn)));
        const lean = leanTheorems.find((s) => s.file === file && s.name === fn);
        const js = jsTests.find((s) => s.file === file && s.name === fn);
        const site = rust ?? lean ?? js;
        if (!site) checkProblems.push(`${where}: ${r.check} ${name} is not a test or theorem with a Verifies: line`);
        else if (!site.refs.includes(ref)) checkProblems.push(`${where}: ${name} carries no Verifies: line for ${where}`);
      } else if (r.check === 'model-claim') {
        if (!modelClaims.some((c) => c.id === name && (c.models === r.id || String(c.models).toUpperCase() === ref))) checkProblems.push(`${where}: ${name} is not an m- claim that models it`);
      } else if (r.check === 'conformance') {
        if (!known.has(name.toUpperCase())) checkProblems.push(`${where}: ${name} is not a contract of the specification`);
      }
    }
  }

  const documentation = requirements.filter((r) => r.check === 'documentation').length;
  requirements = requirements.filter((r) => r.check !== 'documentation');
  const proven = [];
  const unproven = [];
  const judge = (r) => {
    if (r.realisation === 'construction') {
      const claims = modellers(r);
      if (claims.length === 0) return { ok: false, reason: 'construction requirement modelled by no m- claim' };
      const bad = claims.filter((c) => verdictOf.get(c.id) !== 'verified');
      if (bad.length > 0) return { ok: false, reason: `Exegra: ${bad.map((c) => `${c.id} ${verdictOf.get(c.id) ?? 'has no verdict'}`).join(', ')}` };
      return { ok: true, by: `Exegra ${claims.map((c) => c.id).join(', ')}` };
    }
    if (!r.ref) return { ok: false, reason: 'no ref, so no test can name it' };
    const list = proofs.get(String(r.ref).toUpperCase()) ?? [];
    if (list.length === 0) return { ok: false, reason: 'no test or theorem names it with a Verifies: line' };
    const failed = list.filter((p) => p.outcome === 'failed');
    if (failed.length > 0) return { ok: false, reason: `failed: ${failed.map((p) => p.where).join(', ')}` };
    const passed = list.filter((p) => p.outcome === 'passed');
    if (passed.length === 0) return { ok: false, reason: `named by ${list.map((p) => `${p.where} (${p.outcome})`).join(', ')}, none passing` };
    return { ok: true, by: passed.map((p) => p.where).join(', ') };
  };
  // A requirement is held when its milestone is started or a started scope holds it; planned requirements are not held to the code.
  const scopeList = normaliseScopes(scopes);
  const scopeProblemList = scopeProblems(scopes, allRequirements);
  let planned = 0;
  let startedCount = 0;
  let startedProven = 0;
  let scopeOnly = 0;
  let scopeOnlyProven = 0;
  for (const r of requirements) {
    const isStarted = startedSet.has(r.milestone);
    const holders = scopeList.filter((s) => scopeMatches(s, r)).map((s) => s.name);
    const held = isStarted || holders.length > 0;
    if (!held) planned += 1;
    else if (isStarted) startedCount += 1;
    else scopeOnly += 1;
    const verdict = judge(r);
    if (verdict.ok) {
      proven.push({ id: r.id, ref: r.ref, milestone: r.milestone, by: verdict.by });
      if (isStarted) startedProven += 1;
      else if (holders.length > 0) scopeOnlyProven += 1;
    } else if (held) {
      const holder = isStarted ? `milestone ${r.milestone}` : `scope ${holders.join(', ')}`;
      unproven.push({ id: r.id, ref: r.ref, milestone: r.milestone, holder, scopes: holders, reason: verdict.reason });
    }
  }
  const provenIds = new Set(proven.map((p) => p.id));
  const unprovenIds = new Set(unproven.map((u) => u.id));
  const scopeReport = scopeList.map((s) => {
    const matched = requirements.filter((r) => scopeMatches(s, r)).map((r) => r.id);
    return { name: s.name, matched, proven: matched.filter((id) => provenIds.has(id)), unproven: matched.filter((id) => unprovenIds.has(id)) };
  });
  const counts = { requirements: requirements.length, documentation, proven: proven.length, started: startedCount, startedProven, planned, sites };
  const ok = unproven.length === 0 && unknownRefs.length === 0 && checkProblems.length === 0 && scopeProblemList.length === 0;
  return {
    ok,
    proven,
    unproven,
    unknownRefs,
    checkProblems,
    scopeProblems: scopeProblemList,
    scopes: scopeReport,
    scopeOnly: { held: scopeOnly, proven: scopeOnlyProven },
    trivial,
    counts,
  };
}

/** The report as lines, for the gate's output: the counts first, then each problem. */
export function reportLines(report, limit = 30) {
  const { counts } = report;
  const scopes = report.scopes ?? [];
  const head = scopes.length === 0
    ? `${counts.startedProven} of ${counts.started} started requirements proven; ${counts.proven} proven in all; ${counts.planned} planned (not held to the code)`
    : `${counts.startedProven} of ${counts.started} started requirements proven, and scopes ${scopes.map((s) => s.name).join(', ')} hold ${report.scopeOnly.held} more, ${report.scopeOnly.proven} of them proven; ${counts.proven} proven in all; ${counts.planned} planned (not held to the code)`;
  const lines = [
    head,
    `proofs indexed: ${counts.sites.rustPassed} of ${counts.sites.rust} Rust tests passed, ${counts.sites.leanPassed} of ${counts.sites.lean} Lean theorems built`,
  ];
  for (const s of scopes) lines.push(`scope ${s.name}: ${s.matched.length} matched, ${s.proven.length} proven, ${s.unproven.length} unproven`);
  for (const p of report.scopeProblems ?? []) lines.push(`scope problem: ${p}`);
  for (const u of report.unproven.slice(0, limit)) lines.push(`unproven: ${u.ref ?? u.id} (${u.id}, ${u.holder ?? `milestone ${u.milestone}`}): ${u.reason}`);
  if (report.unproven.length > limit) lines.push(`... and ${report.unproven.length - limit} more unproven`);
  for (const u of report.unknownRefs.slice(0, limit)) lines.push(`unknown ref: ${u.ref} in ${u.where}`);
  if (report.unknownRefs.length > limit) lines.push(`... and ${report.unknownRefs.length - limit} more unknown refs`);
  for (const p of (report.checkProblems ?? []).slice(0, limit)) lines.push(`declared check does not stand: ${p}`);
  for (const t of report.trivial) lines.push(`not counted: theorem states True: ${t}`);
  return lines;
}

// ---------------------------------------------------------------------------------------------
// Reading the repository
// ---------------------------------------------------------------------------------------------

function walk(dir, files, skip) {
  for (const entry of readdirSync(dir)) {
    if (skip.has(entry)) continue;
    const path = join(dir, entry);
    if (statSync(path).isDirectory()) walk(path, files, skip);
    else files.push(path);
  }
}

const rel = (root, path) => path.slice(root.length + 1).split('\\').join('/');

/** The package and library name of each crate under crates/, from its Cargo.toml. */
function crateInfoOf(root) {
  const info = {};
  const dir = join(root, 'crates');
  if (!existsSync(dir)) return info;
  for (const name of readdirSync(dir)) {
    const manifest = join(dir, name, 'Cargo.toml');
    if (!existsSync(manifest)) continue;
    const text = readFileSync(manifest, 'utf8');
    const pkg = /^\[package\][^[]*?^name\s*=\s*"([^"]+)"/ms.exec(text)?.[1];
    const lib = /^\[lib\][^[]*?^name\s*=\s*"([^"]+)"/ms.exec(text)?.[1];
    const mounts = {};
    const tests = join(dir, name, 'tests');
    if (existsSync(tests)) {
      for (const file of readdirSync(tests).filter((f) => f.endsWith('.rs'))) {
        const stem = file.slice(0, -3);
        for (const m of readFileSync(join(tests, file), 'utf8').matchAll(/(?:#\[path\s*=\s*"([^"]+)"\]\s*)?(?:pub\s+)?mod\s+(\w+)\s*;/g)) {
          const target = m[1] ?? `${m[2]}.rs`;
          if (target === file || target.includes('/')) continue;
          (mounts[`tests/${target}`] ??= []).push({ binary: stem, mod: m[2] });
        }
      }
    }
    info[name] = { name: pkg ?? name, lib, mounts };
  }
  return info;
}

/** Index the repository: the Rust tests and Lean theorems that carry a `Verifies:` line. */
export function collectEvidence(root) {
  const skip = new Set(['target', 'node_modules', '.lake', '.git', 'fixtures']);
  const crateInfo = crateInfoOf(root);
  const rustTests = [];
  const leanTheorems = [];
  const rustFiles = [];
  if (existsSync(join(root, 'crates'))) walk(join(root, 'crates'), rustFiles, skip);
  for (const file of rustFiles.filter((f) => f.endsWith('.rs'))) {
    rustTests.push(...indexRust(rel(root, file), readFileSync(file, 'utf8'), crateInfo));
  }
  const leanFiles = [];
  if (existsSync(join(root, 'lean'))) walk(join(root, 'lean'), leanFiles, skip);
  for (const file of leanFiles.filter((f) => f.endsWith('.lean'))) {
    leanTheorems.push(...indexLean(rel(root, file), readFileSync(file, 'utf8')));
  }
  const jsTests = [];
  const jsFiles = [];
  for (const dir of ['scripts', 'web/test']) if (existsSync(join(root, dir))) walk(join(root, dir), jsFiles, skip);
  for (const file of jsFiles.filter((f) => /\.test\.(mjs|js)$/.test(f))) jsTests.push(...indexJs(rel(root, file), readFileSync(file, 'utf8')));
  return { rustTests, leanTheorems, jsTests };
}

/**
 * The recorded results of the last test run: `{cargoText, lakeText, rustResults, lake}`, the texts null when the file is
 * missing. `rustResults` and `lake` are parsed from them (empty and null when missing).
 */
export function readEvidenceResults(resultsDir) {
  const read = (name) => (existsSync(join(resultsDir, name)) ? readFileSync(join(resultsDir, name), 'utf8') : null);
  const cargoText = read('cargo-test.txt');
  const lakeText = read('lake-build.txt');
  const auditText = read('lean-audit.txt');
  return {
    cargoText,
    lakeText,
    rustResults: cargoText === null ? [] : parseCargo(cargoText),
    lake: lakeText === null ? null : parseLake(lakeText),
    audit: auditText === null ? null : parseAudit(auditText),
  };
}

/**
 * The whole check on a checkout. `spec` is the parsed specification, `resultsDir` holds cargo-test.txt and
 * lake-build.txt, `verdicts` is the parsed `exegra claims` list (or null), `scopes` is gate.json's `startedScopes`.
 */
export function runEvidence({ root, spec, resultsDir, verdicts, started, scopes = [] }) {
  const results = readEvidenceResults(resultsDir);
  const claims = spec.claims ?? [];
  const evidence = collectEvidence(root);
  return evaluateEvidence({
    requirements: claims.filter((c) => c.kind === 'requirement'),
    knownRefs: collectRefs(spec),
    modelClaims: claims.filter((c) => String(c.id).startsWith('m-')),
    verdicts,
    rustTests: evidence.rustTests,
    rustResults: results.rustResults,
    jsTests: evidence.jsTests,
    leanTheorems: evidence.leanTheorems,
    lake: results.lake,
    audit: results.audit,
    started,
    scopes,
  });
}

/** Every `ref` string anywhere in the specification, upper-cased: the requirements' and the contracts'. */
export function collectRefs(spec) {
  const refs = new Set();
  const visit = (value) => {
    if (Array.isArray(value)) value.forEach(visit);
    else if (value && typeof value === 'object') {
      for (const [key, v] of Object.entries(value)) {
        if (key === 'ref' && typeof v === 'string') refs.add(v.toUpperCase());
        else visit(v);
      }
    }
  };
  visit(spec);
  return refs;
}

/** The started milestones of the gate config (gate.json at the repository root). */
export function readGateConfig(root, file = 'gate.json') {
  const config = JSON.parse(readFileSync(resolve(root, file), 'utf8'));
  if (!Array.isArray(config.startedMilestones) || !config.startedMilestones.every(Number.isInteger)) {
    throw new Error('gate.json: startedMilestones must be an array of milestone numbers');
  }
  return config;
}

// ---------------------------------------------------------------------------------------------
// Command line
// ---------------------------------------------------------------------------------------------
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const args = process.argv.slice(2);
  const flag = (name, fallback) => (args.includes(name) ? args[args.indexOf(name) + 1] : fallback);
  const root = resolve(flag('--root', resolve(dirname(fileURLToPath(import.meta.url)), '..')));
  const resultsDir = resolve(flag('--results-dir', join(root, 'var/test-results')));
  const verdictsPath = resolve(flag('--verdicts', join(root, 'var/exegra-verdicts.json')));
  const spec = readSpecValue(flag('--spec', join(root, 'specifications/spec.jsonc')));
  const verdicts = existsSync(verdictsPath) ? JSON.parse(readFileSync(verdictsPath, 'utf8')).results ?? null : null;
  const gateConfig = readGateConfig(root, flag('--config', 'gate.json'));
  const report = runEvidence({ root, spec, resultsDir, verdicts, started: gateConfig.startedMilestones, scopes: gateConfig.startedScopes ?? [] });
  for (const line of reportLines(report)) console.log(line);
  process.exit(report.ok ? 0 : 1);
}
