//! The model-core items the kernel calls, written whole from the specification (rule
//! `constraint-as-validator`, WG-7251).
//!
//! The kernel builds identifiers with `FieldId::new(text)` and the like. Those constructors live in
//! model-core, which the emitters generate from the specification's type constraints
//! (`constraints pattern=.. maxLength=..` in a type's note). This module writes their Noema
//! counterparts from the same constraints, so a filler calls `strata.kernel.model.FieldId.new`
//! instead of skipping the check:
//!
//! - `type $TypeConstraintViolation :: TypeConstraintViolation(type_id: str, constraint: str)` and its
//!   `Display` text (`$TypeConstraintViolation.to_string`);
//! - per constrained type `T`: `$T.matches(str) -> bool` (the pattern, compiled to a DFA and run as a
//!   fold over the text's chars) and `$T.new(str) -> Result(T, TypeConstraintViolation)`, which
//!   checks `maxLength` (in chars) first and then the pattern, as model-core's `validate` does.
//!
//! The pattern language is the subset the specification uses: `^`..`$` anchoring the whole text,
//! literals, escapes, classes with ranges, groups, `|`, and the quantifiers `*`, `+`, `?`, `{m}`,
//! `{m,}`, `{m,n}`. Anything else is refused by name, and that type gets no validator.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq)]
pub enum Re {
    Set(Vec<(u32, u32)>),
    Cat(Vec<Re>),
    Alt(Vec<Re>),
    Rep(Box<Re>, u32, Option<u32>),
}

struct P<'a> {
    s: &'a [char],
    i: usize,
}

impl<'a> P<'a> {
    fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }
    fn alt(&mut self) -> Result<Re, String> {
        let mut alts = vec![self.cat()?];
        while self.peek() == Some('|') {
            self.i += 1;
            alts.push(self.cat()?);
        }
        Ok(if alts.len() == 1 { alts.pop().unwrap() } else { Re::Alt(alts) })
    }
    fn cat(&mut self) -> Result<Re, String> {
        let mut items = vec![];
        while let Some(c) = self.peek() {
            if c == '|' || c == ')' {
                break;
            }
            let atom = self.atom()?;
            items.push(self.quant(atom)?);
        }
        Ok(Re::Cat(items))
    }
    fn num(&mut self) -> Option<u32> {
        let start = self.i;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.i += 1;
        }
        (self.i > start).then(|| self.s[start..self.i].iter().collect::<String>().parse().unwrap())
    }
    fn quant(&mut self, atom: Re) -> Result<Re, String> {
        let r = match self.peek() {
            Some('*') => Re::Rep(Box::new(atom), 0, None),
            Some('+') => Re::Rep(Box::new(atom), 1, None),
            Some('?') => Re::Rep(Box::new(atom), 0, Some(1)),
            Some('{') => {
                self.i += 1;
                let m = self.num().ok_or("a `{` without a count")?;
                let max = if self.peek() == Some(',') {
                    self.i += 1;
                    self.num()
                } else {
                    Some(m)
                };
                if self.peek() != Some('}') {
                    return Err("an unclosed `{`".into());
                }
                Re::Rep(Box::new(atom), m, max)
            }
            _ => return Ok(atom),
        };
        self.i += 1;
        if matches!(self.peek(), Some('?' | '+')) {
            return Err("a lazy or possessive quantifier".into());
        }
        Ok(r)
    }
    fn escaped(&mut self) -> Result<char, String> {
        let c = self.peek().ok_or("a trailing `\\`")?;
        self.i += 1;
        if c.is_ascii_alphanumeric() {
            return Err(format!("the escape `\\{c}`"));
        }
        Ok(c)
    }
    fn atom(&mut self) -> Result<Re, String> {
        let c = self.peek().unwrap();
        self.i += 1;
        match c {
            '(' => {
                if self.peek() == Some('?') {
                    return Err("a group with `(?`".into());
                }
                let r = self.alt()?;
                if self.peek() != Some(')') {
                    return Err("an unclosed group".into());
                }
                self.i += 1;
                Ok(r)
            }
            '[' => {
                if self.peek() == Some('^') {
                    return Err("a negated class".into());
                }
                let mut set = vec![];
                loop {
                    let a = match self.peek() {
                        None => return Err("an unclosed class".into()),
                        Some(']') => {
                            self.i += 1;
                            break;
                        }
                        Some('\\') => {
                            self.i += 1;
                            self.escaped()?
                        }
                        Some(x) => {
                            self.i += 1;
                            x
                        }
                    };
                    if self.peek() == Some('-') && self.s.get(self.i + 1).is_some_and(|x| *x != ']') {
                        self.i += 1;
                        let b = match self.peek().unwrap() {
                            '\\' => {
                                self.i += 1;
                                self.escaped()?
                            }
                            x => {
                                self.i += 1;
                                x
                            }
                        };
                        set.push((a as u32, b as u32));
                    } else {
                        set.push((a as u32, a as u32));
                    }
                }
                Ok(Re::Set(set))
            }
            '\\' => {
                let e = self.escaped()?;
                Ok(Re::Set(vec![(e as u32, e as u32)]))
            }
            '.' | '^' | '$' => Err(format!("`{c}` inside the pattern")),
            '*' | '+' | '?' | '{' => Err(format!("a quantifier `{c}` with nothing before it")),
            x => Ok(Re::Set(vec![(x as u32, x as u32)])),
        }
    }
}

/// Parse an anchored pattern (`^ .. $`).
pub fn parse(pattern: &str) -> Result<Re, String> {
    let inner = pattern
        .strip_prefix('^')
        .and_then(|p| p.strip_suffix('$'))
        .ok_or("a pattern not anchored at both ends")?;
    let s: Vec<char> = inner.chars().collect();
    let mut p = P { s: &s, i: 0 };
    let r = p.alt()?;
    if p.i != s.len() {
        return Err(format!("an unexpected `{}`", s[p.i]));
    }
    Ok(r)
}

// Thompson NFA, then the subset construction.

#[derive(Default)]
struct Nfa {
    eps: Vec<Vec<usize>>,
    edges: Vec<Vec<(u32, u32, usize)>>,
}

impl Nfa {
    fn state(&mut self) -> usize {
        self.eps.push(vec![]);
        self.edges.push(vec![]);
        self.eps.len() - 1
    }
    /// A fragment from `a` to a new end state.
    fn build(&mut self, r: &Re, a: usize) -> usize {
        match r {
            Re::Set(set) => {
                let b = self.state();
                for &(lo, hi) in set {
                    self.edges[a].push((lo, hi, b));
                }
                b
            }
            Re::Cat(items) => items.iter().fold(a, |s, it| self.build(it, s)),
            Re::Alt(alts) => {
                let end = self.state();
                for alt in alts {
                    let s = self.state();
                    self.eps[a].push(s);
                    let e = self.build(alt, s);
                    self.eps[e].push(end);
                }
                end
            }
            Re::Rep(inner, min, max) => {
                let mut s = a;
                for _ in 0..*min {
                    s = self.build(inner, s);
                }
                match max {
                    None => {
                        let loop_start = self.state();
                        self.eps[s].push(loop_start);
                        let e = self.build(inner, loop_start);
                        self.eps[e].push(loop_start);
                        loop_start
                    }
                    Some(mx) => {
                        let end = self.state();
                        self.eps[s].push(end);
                        for _ in *min..*mx {
                            s = self.build(inner, s);
                            self.eps[s].push(end);
                        }
                        end
                    }
                }
            }
        }
    }
    fn closure(&self, set: &mut BTreeSet<usize>) {
        let mut stack: Vec<usize> = set.iter().copied().collect();
        while let Some(s) = stack.pop() {
            for &t in &self.eps[s] {
                if set.insert(t) {
                    stack.push(t);
                }
            }
        }
    }
}

/// A DFA over code points: state 0 starts; `trans[s]` lists `(lo, hi, next)` in increasing `lo`
/// with adjacent ranges of one target merged; a code point no range covers leaves the language.
#[derive(Debug, PartialEq)]
pub struct Dfa {
    pub trans: Vec<Vec<(u32, u32, usize)>>,
    pub accept: Vec<bool>,
}

pub fn dfa(r: &Re) -> Dfa {
    let mut n = Nfa::default();
    let start = n.state();
    let end = n.build(r, start);
    // Disjoint intervals from every range boundary.
    let mut cuts: BTreeSet<u32> = BTreeSet::new();
    for es in &n.edges {
        for &(lo, hi, _) in es {
            cuts.insert(lo);
            cuts.insert(hi + 1);
        }
    }
    let cuts: Vec<u32> = cuts.into_iter().collect();
    let intervals: Vec<(u32, u32)> = cuts.windows(2).map(|w| (w[0], w[1] - 1)).collect();
    let mut first = BTreeSet::from([start]);
    n.closure(&mut first);
    let mut ids: BTreeMap<BTreeSet<usize>, usize> = BTreeMap::from([(first.clone(), 0)]);
    let mut work = vec![first];
    let mut trans: Vec<Vec<(u32, u32, usize)>> = vec![vec![]];
    let mut accept = vec![false];
    while let Some(set) = work.pop() {
        let id = ids[&set];
        accept[id] = set.contains(&end);
        let mut out: Vec<(u32, u32, usize)> = vec![];
        for &(lo, hi) in &intervals {
            let mut next = BTreeSet::new();
            for &s in &set {
                for &(a, b, t) in &n.edges[s] {
                    if a <= lo && hi <= b {
                        next.insert(t);
                    }
                }
            }
            if next.is_empty() {
                continue;
            }
            n.closure(&mut next);
            let nid = match ids.get(&next) {
                Some(&i) => i,
                None => {
                    let i = ids.len();
                    ids.insert(next.clone(), i);
                    trans.push(vec![]);
                    accept.push(false);
                    work.push(next);
                    i
                }
            };
            match out.last_mut() {
                Some(last) if last.2 == nid && last.1 + 1 == lo => last.1 = hi,
                _ => out.push((lo, hi, nid)),
            }
        }
        trans[id] = out;
    }
    Dfa { trans, accept }
}

#[cfg(test)]
impl Dfa {
    /// Run the DFA (for tests).
    pub fn matches(&self, s: &str) -> bool {
        let mut st = 0usize;
        for c in s.chars() {
            let k = c as u32;
            match self.trans[st].iter().find(|(lo, hi, _)| *lo <= k && k <= *hi) {
                Some(&(_, _, n)) => st = n,
                None => return false,
            }
        }
        self.accept[st]
    }
}

// ------------------------------------------------------------------------------------------------
// emission

fn chain(arms: Vec<(String, String)>, otherwise: String) -> String {
    arms.into_iter().rev().fold(otherwise, |acc, (c, v)| format!("( {c} -> {v} ; {acc} )"))
}

fn int(n: i64) -> String {
    if n < 0 {
        format!("prim(intNeg, [lit(int({}))])", -n)
    } else {
        format!("lit(int({n}))")
    }
}

/// `$name(S) := ..`: whether the whole text matches.
fn matcher(d: &Dfa) -> String {
    let states: Vec<(String, String)> = d
        .trans
        .iter()
        .enumerate()
        .map(|(s, ts)| {
            let arms = ts
                .iter()
                .map(|&(lo, hi, n)| {
                    let c = if lo == hi {
                        format!("prim(intEq, [K, {}])", int(lo as i64))
                    } else {
                        format!("prim(boolAnd, [prim(intLe, [{}, K]), prim(intLe, [K, {}])])", int(lo as i64), int(hi as i64))
                    };
                    (c, int(n as i64))
                })
                .collect();
            (format!("prim(intEq, [St, {}])", int(s as i64)), chain(arms, int(-1)))
        })
        .collect();
    let step = chain(states, int(-1));
    let accepting: Vec<(String, String)> = d
        .accept
        .iter()
        .enumerate()
        .filter(|(_, a)| **a)
        .map(|(s, _)| (format!("prim(intEq, [Final, {}])", int(s as i64)), "lit(bool(true))".to_string()))
        .collect();
    format!(
        "(Final is prim(arrFold(char, int), [app(ref(std.str.chars), S), {}, fn(F, St, int, [], arrow(char, [], int), fn(G, C, char, [], int, (K is app(ref(std.char.code), C), {step})))]), {})",
        int(0),
        chain(accepting, "lit(bool(false))".into())
    )
}

/// One constrained type of the specification.
pub struct Constrained {
    /// The Noema type name (`FieldId`) and its constructor (the same name).
    pub name: String,
    /// The specification id (`field-id`): `TypeConstraintViolation.type_id`.
    pub spec_id: String,
    pub max_length: Option<u64>,
    pub pattern: Option<String>,
}

/// The text of a Noema string literal `"..."` starting at `s` (after the opening quote): its
/// escapes undone, and the rest of `s` after the closing quote.
fn nl_lit(s: &str) -> Option<(String, &str)> {
    let mut out = String::new();
    let mut chars = s.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, &s[i + 1..])),
            '\\' => out.push(chars.next()?.1),
            c => out.push(c),
        }
    }
    None
}

/// The constrained types of the specification: every `SpecType` value of `26-types.nl` (WG-7255,
/// the typed home of a type's facts) whose `constraints` hold a pattern or a maximum length. Read
/// from the typed value, never from a doc note: a note is a pointer for the reader.
pub fn constrained(spec_files: &[(String, String)]) -> Vec<Constrained> {
    const HEAD: &str = "con(strata.types.SpecType, [], 'SpecType', [lit(str(\"";
    const SOME: &str = "con(std.Option, [adt(strata.types.SpecTypeConstraints, [])], 'Some', [con(strata.types.SpecTypeConstraints, [], 'SpecTypeConstraints', [";
    let mut out = vec![];
    for (_, text) in spec_files {
        for line in text.lines() {
            let Some(at) = line.find(HEAD) else { continue };
            // SpecType(native, id, kind, constraints, ..)
            let Some((native, rest)) = nl_lit(&line[at + HEAD.len()..]) else { continue };
            let Some((tid, rest)) = rest.strip_prefix(")), lit(str(\"").and_then(nl_lit) else { continue };
            let Some((_kind, rest)) = rest.strip_prefix(")), lit(str(\"").and_then(nl_lit) else { continue };
            let Some(rest) = rest.strip_prefix(")), ") else { continue };
            let Some(cons) = rest.strip_prefix(SOME) else { continue };
            let (pattern, rest) = if let Some(r) = cons.strip_prefix("con(std.Option, [str], 'Some', [lit(str(\"") {
                let Some((p, r)) = nl_lit(r) else { continue };
                let Some(r) = r.strip_prefix("))]), ") else { continue };
                (Some(p), r)
            } else if let Some(r) = cons.strip_prefix("con(std.Option, [str], 'None', []), ") {
                (None, r)
            } else {
                continue;
            };
            let max_length = rest.strip_prefix("lit(int(")
                .and_then(|r| r.split_once(')'))
                .and_then(|(n, _)| n.parse().ok());
            if pattern.is_some() || max_length.is_some() {
                out.push(Constrained { name: native, spec_id: tid, max_length, pattern });
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

fn nl_str(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The module's text, and the types refused with their reason.
pub fn module(prefix: &str, types: &[Constrained]) -> (String, Vec<(String, String)>) {
    let m = format!("{prefix}.model");
    let tcv = format!("adt({m}.TypeConstraintViolation, [])");
    let mut s = format!("module {m}.\n\n");
    s += "type $TypeConstraintViolation :: TypeConstraintViolation(type_id: str, constraint: str).\n";
    s += "note $TypeConstraintViolation :: doc(\"rust crates/model-core/src/types.rs strata_model_core::TypeConstraintViolation [rules: constraint-as-validator] -- A value of a declared type that breaks one of the type's constraints.\").\n";
    s += "derive $TypeConstraintViolation :: [eq, cmp].\n\n";
    s += &format!("def $TypeConstraintViolation.to_string :: arrow({tcv}, [], str).\n");
    s += "$TypeConstraintViolation.to_string(TypeConstraintViolation(Id, C)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str(\"a value of type \")), Id]), lit(str(\" breaks its \"))]), C]), lit(str(\" constraint\"))]).\n";
    s += "note $TypeConstraintViolation.to_string :: doc(\"rust crates/model-core/src/types.rs Display for TypeConstraintViolation [rules: constraint-as-validator]\").\n\n";
    let mut refused = vec![];
    for t in types {
        let ty = format!("adt(strata.types.{}, [])", t.name);
        let res = format!("adt(strata.types.Result, [{ty}, {tcv}])");
        let err = |c: &str| format!("con(strata.types.Result, [{ty}, {tcv}], 'Err', [con({m}.TypeConstraintViolation, [], 'TypeConstraintViolation', [lit(str({})), lit(str({}))])])", nl_str(&t.spec_id), nl_str(c));
        let ok = format!("con(strata.types.Result, [{ty}, {tcv}], 'Ok', [con(strata.types.{n}, [], '{n}', [S])])", n = t.name);
        let mut checked = ok;
        if let Some(p) = &t.pattern {
            match parse(p) {
                Ok(re) => {
                    let d = dfa(&re);
                    s += &format!("def ${}.matches :: arrow(str, [], bool).\n", t.name);
                    s += &format!("${}.matches(S) := {}.\n", t.name, matcher(&d));
                    s += &format!(
                        "note ${}.matches :: doc({}).\n\n",
                        t.name,
                        nl_str(&format!("spec type {}: pattern {p} as a {}-state DFA over chars [rules: constraint-as-validator]", t.spec_id, d.trans.len()))
                    );
                    checked = format!("( app(ref({m}.{}.matches), S) -> {checked} ; {} )", t.name, err("pattern"));
                }
                Err(e) => {
                    refused.push((t.name.clone(), format!("pattern {p}: {e}")));
                    continue;
                }
            }
        }
        if let Some(n) = t.max_length {
            checked = format!("( prim(intLt, [lit(int({n})), prim(arrLen(char), [app(ref(std.str.chars), S)])]) -> {} ; {checked} )", err("maxLength"));
        }
        s += &format!("def ${}.new :: arrow(str, [], {res}).\n", t.name);
        s += &format!("${}.new(S) := {checked}.\n", t.name);
        s += &format!(
            "note ${}.new :: doc({}).\n\n",
            t.name,
            nl_str(&format!(
                "rust crates/model-core/src/types.rs strata_model_core::{}::new -- spec type {}: maxLength {} then pattern {} [rules: constraint-as-validator]",
                t.name,
                t.spec_id,
                t.max_length.map_or("none".into(), |n| n.to_string()),
                t.pattern.as_deref().unwrap_or("none")
            ))
        );
    }
    (s, refused)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(p: &str, s: &str) -> bool {
        dfa(&parse(p).unwrap()).matches(s)
    }

    #[test]
    fn the_specifications_patterns_match_as_the_regex_crate_would() {
        let id = "^[a-z][a-z0-9_]*$";
        assert!(m(id, "a") && m(id, "field_1") && !m(id, "") && !m(id, "1a") && !m(id, "a-b") && !m(id, "aé"));
        let dotted = "^[a-z][a-z0-9-]*(\\.[a-z][a-z0-9-]*){0,3}$";
        assert!(m(dotted, "a.b.c.d") && !m(dotted, "a.b.c.d.e") && !m(dotted, "a.") && !m(dotted, "a..b"));
        let time = "^([01][0-9]|2[0-3]):[0-5][0-9]$";
        assert!(m(time, "00:00") && m(time, "23:59") && !m(time, "24:00") && !m(time, "9:00"));
        let lang = "^[a-z]{2,3}(-[a-z0-9]{2,8})*$";
        assert!(m(lang, "en") && m(lang, "en-gb") && m(lang, "zho-hant-tw") && !m(lang, "e") && !m(lang, "en-") && !m(lang, "engl"));
        let unit = "^[A-Za-z][A-Za-z0-9_+-]*(/[A-Za-z0-9_+-]+){0,2}$";
        assert!(m(unit, "kg/m/s") && !m(unit, "kg/m/s/x") && !m(unit, "kg//m"));
        let wide = "^[A-Za-z0-9_:.-]+$";
        assert!(m(wide, "a:b.c-d_e") && !m(wide, "") && !m(wide, "a b"));
    }

    #[test]
    fn what_is_outside_the_subset_is_refused() {
        assert!(parse("[a-z]+").is_err());
        assert!(parse("^a.b$").is_err());
        assert!(parse("^[^a]$").is_err());
        assert!(parse("^\\d$").is_err());
        assert!(parse("^a+?$").is_err());
    }

    #[test]
    fn constraints_are_read_from_typed_spec_types_not_notes() {
        let ty = |native: &str, id: &str, cons: &str| {
            format!("$spec_type_x() := con(strata.types.SpecType, [], 'SpecType', [lit(str(\"{native}\")), lit(str(\"{id}\")), lit(str(\"id\")), {cons}, lit(str(\"{id}\")), con(std.Option, [str], 'None', [])]).\n")
        };
        let some = |pat: &str, n: u64| {
            format!("con(std.Option, [adt(strata.types.SpecTypeConstraints, [])], 'Some', [con(strata.types.SpecTypeConstraints, [], 'SpecTypeConstraints', [{pat}, lit(int({n}))])])")
        };
        let text = ty("FieldId", "field-id", &some("con(std.Option, [str], 'Some', [lit(str(\"^[a-z][a-z0-9_]*$\"))])", 64))
            + &ty("Other", "other", "con(std.Option, [adt(strata.types.SpecTypeConstraints, [])], 'None', [])")
            // a doc note in the old form is a pointer for the reader: never read
            + "note $Noted :: doc(\"type noted; kind id; constraints pattern=^a$ maxLength=1; name: noted\").\n";
        let spec = vec![("26-types.nl".to_string(), text)];
        let c = constrained(&spec);
        assert_eq!(c.len(), 1);
        assert_eq!((c[0].name.as_str(), c[0].spec_id.as_str(), c[0].max_length), ("FieldId", "field-id", Some(64)));
        let (text, refused) = module("strata.kernel", &c);
        assert!(refused.is_empty());
        assert!(text.contains("$FieldId.new(S) := ( prim(intLt, [lit(int(64)), "));
        assert!(text.contains("'Err', [con(strata.kernel.model.TypeConstraintViolation, [], 'TypeConstraintViolation', [lit(str(\"field-id\")), lit(str(\"pattern\"))])])"));
    }
}

#[cfg(test)]
mod agree_with_regex {
    use super::*;

    /// Every pattern of the specification, compiled to a DFA, accepts exactly what the regex crate
    /// (which model-core uses) accepts, on every string of up to 4 chars over an alphabet of each
    /// pattern's boundary characters and some outside them.
    #[test]
    fn every_spec_pattern_agrees_with_the_regex_crate() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../spec");
        let files: Vec<(String, String)> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "nl"))
            .map(|p| (p.display().to_string(), std::fs::read_to_string(&p).unwrap()))
            .collect();
        let types = constrained(&files);
        let mut checked = 0;
        for t in &types {
            let Some(p) = &t.pattern else { continue };
            let d = dfa(&parse(p).unwrap());
            let re = regex::Regex::new(p).unwrap();
            let mut alpha: BTreeSet<char> = "aZ09_-.:/+ é".chars().collect();
            for ts in &d.trans {
                for &(lo, hi, _) in ts {
                    for c in [lo.wrapping_sub(1), lo, hi, hi + 1] {
                        if let Some(c) = char::from_u32(c) {
                            alpha.insert(c);
                        }
                    }
                }
            }
            let alpha: Vec<char> = alpha.into_iter().collect();
            let mut words = vec![String::new()];
            for _ in 0..4 {
                let next: Vec<String> = words.iter().filter(|w| w.chars().count() == words.last().unwrap().chars().count()).flat_map(|w| alpha.iter().map(move |c| format!("{w}{c}"))).collect();
                if words.len() + next.len() > 400_000 {
                    break;
                }
                words.extend(next);
            }
            for w in &words {
                assert_eq!(d.matches(w), re.is_match(w), "{} on {w:?}", t.name);
            }
            checked += 1;
        }
        assert!(checked >= 30, "only {checked} patterns found");
    }
}
