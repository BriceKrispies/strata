import json, re, pathlib, collections, sys
sys.path.insert(0, r"C:\Users\owner\AppData\Local\Temp\opencode")
import convert as conv

claims = json.load(open(r'C:\Users\owner\AppData\Local\Temp\opencode\strata-spec-full.json', encoding='utf-8'))['claims']
text = pathlib.Path(r'C:\dev\noema\out\strata-store\native\work\claims\strata-claims.nl').read_text(encoding='utf-8')
lines = text.splitlines()
print("lines", len(lines), "bytes", len(text.encode('utf-8')))
kinds = collections.Counter(re.match(r'^(\w+)', ln).group(1) if re.match(r'^(\w+)', ln) else '?' for ln in lines if ln.strip())
print("clause heads:", dict(kinds))
defs = re.findall(r'^def \$([a-z0-9_]+) ::', text, re.M)
print("defs:", len(defs), "unique:", len(set(defs)))
props = re.findall(r"^property 'strata\.claim\.([^']+)'", text, re.M)
print("props:", len(props), "unique:", len(set(props)))
req_ids = {c['id'] for c in claims if c['kind'] == 'requirement'}
print("props == req ids:", set(props) == req_ids)
# every statement and rationale appears verbatim (nl-escaped) in the file
missing_stmt = [c['id'] for c in claims if conv.nl_str(c['statement']) not in text]
missing_rat = [c['id'] for c in claims if 'rationale' in c and conv.nl_str(c['rationale']) not in text]
print("statements missing:", len(missing_stmt), missing_stmt[:5])
print("rationales missing:", len(missing_rat), missing_rat[:5])
# doc notes: one per claim
notes = re.findall(r'^note \$([a-z0-9_]+) :: doc\(', text, re.M)
print("doc notes:", len(notes))
# cheating guard: no compact-JSON entity text anywhere
print("compact json fragments:", text.count('{"id"'), "(expect 0)")
# def names cover all claim ids
defset = set(defs)
missing_defs = []
for c in claims:
    pre = 'spec_requirement_' if c['kind'] == 'requirement' else 'spec_model_'
    if pre + c['id'].replace('-', '_') not in defset:
        missing_defs.append(c['id'])
print("claims without def:", len(missing_defs), missing_defs[:5])
# types present
for tname in ['SpecClaimKind','SpecLifecycle','SpecRealisation','SpecCheckKind','SpecFaultBasis','SpecStepRef','SpecComponentSet','SpecMutate','SpecNegative','SpecRelationParam','SpecRelation','SpecCaseExpect','SpecDataCase','SpecJourneyAct','SpecJourneyExpect','SpecJourneyLink','SpecTraceRef','SpecEvaluate','SpecRequirementClaim','SpecModelClaim']:
    print(f"type ${tname}:", ('type $%s ::' % tname) in text)
derives = re.findall(r'^derive \$([A-Za-z]+) :: \[([^\]]+)\]\.', text, re.M)
print("derives:", len(derives), "all [eq, cmp]:", all(d[1] == 'eq, cmp' for d in derives))
# sample lines
for pat in [r'^def \$spec_requirement_krn_001 .*', r'^\$spec_requirement_krn_001 := .*', r"^property 'strata\.claim\.krn-001'.*"]:
    m = re.search(pat, text, re.M)
    print("SAMPLE", pat, "->", (m.group(0)[:300] if m else None))
# probe extras coverage
probe_ids = ['idn-021', 'fe-114']
byid = {c['id']: c for c in claims}
for i in probe_ids:
    print(i, sorted(byid[i].keys()))
print("any seam claim in probe text 'seam' field value Some int:", bool(re.search(r"'Some', \[lit\(int\([123]\)\)\]", text)))
print("cases-option Some present:", "'cases'" not in text)
