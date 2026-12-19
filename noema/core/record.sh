#!/usr/bin/env bash
# Record the calls a crate's tests make, for the agreement check (WG-7256): noema/core/agree.py.
#
#   noema/core/record.sh kernel [cargo test arguments...]     (default: --lib --test kernel_it)
#
# 1. A detached worktree of HEAD is made in a temporary directory (the checkout is not touched).
# 2. noema/skeleton writes the crate's skeleton and replaces the worktree's crate with the
#    instrumented copy (--instrument): each function the skeleton holes records its calls.
# 3. The crate's tests run there with STRATA_RECORD_DIR set; they must pass, as on the original.
# 4. The records are capped (16 calls a definition, 16 KiB a call) and written, gzipped, to
#    noema/core/<crate>/corpus/<label>.jsonl.gz, with the instrumentation report beside the skeleton.
set -euo pipefail
crate="${1:?crate name under crates/, e.g. kernel}"; shift || true
# Its folder under noema/core and its module prefix spell a hyphen as an underscore (storage-api: storage_api).
nl="${crate//-/_}"
tests=("$@"); [ ${#tests[@]} -eq 0 ] && tests=(--lib --test "${crate}_it")
root="$(cd "$(dirname "$0")/../.." && pwd)"
work="$(mktemp -d)"; trap 'git -C "$root" worktree remove --force "$work/wt" >/dev/null 2>&1 || true; rm -rf "$work"' EXIT
git -C "$root" worktree add -q --detach "$work/wt" HEAD
cargo build -q --release --manifest-path "$root/noema/skeleton/Cargo.toml"
# The skeleton's other arguments for this crate (noema/core/<crate>/skeleton.args), e.g. the modules of
# other crates it reads (--with-module); paths in it are relative to the repository root.
extra=(); [ -f "$root/noema/core/$nl/skeleton.args" ] && read -r -a extra < "$root/noema/core/$nl/skeleton.args"
rm -rf "$work/wt/crates/$crate"
(cd "$root" && "$root/noema/skeleton/target/release/strata-nl-skeleton" --crate "$root/crates/$crate" --spec "$root/noema/spec" \
  --module-prefix "strata.$nl" --out "$work/skel" --crate-label "crates/$crate" --instrument "$work/wt/crates/$crate" "${extra[@]}" >/dev/null)
# The instrumented sources are written as one line a file; tests that read a source file as text
# (storage-api's conformance reads the Store trait out of lib.rs) need its usual layout back.
find "$work/wt/crates/$crate/src" -name '*.rs' -print0 | xargs -0 rustfmt --edition 2021 >/dev/null 2>&1 || true
mkdir -p "$work/rec"
(cd "$work/wt" && STRATA_RECORD_DIR="$work/rec" cargo test -p "strata-$crate" --release "${tests[@]}")
label="$(printf '%s' "${tests[*]}" | tr -c 'A-Za-z0-9_' '_' | sed 's/__*/_/g; s/^_//; s/_$//')"
mkdir -p "$root/noema/core/$nl/corpus"
python3 - "$work/rec" "$root/noema/core/$nl/corpus/$label.jsonl.gz" <<'PY'
import collections, gzip, json, pathlib, sys
keep = collections.defaultdict(list)
for f in sorted(pathlib.Path(sys.argv[1]).glob("*.jsonl")):
    for line in f.read_text(encoding="utf-8").splitlines():
        r = json.loads(line)
        if len(line) <= 16384 and len(keep[r["id"]]) < 16:
            keep[r["id"]].append(line)
data = "".join(l + "\n" for k in sorted(keep) for l in sorted(keep[k])).encode()
pathlib.Path(sys.argv[2]).write_bytes(gzip.compress(data, 9, mtime=0))
print(f"{len(keep)} definitions, {sum(map(len, keep.values()))} calls -> {sys.argv[2]}")
PY
cp "$work/skel/instrument.json" "$root/noema/core/$nl/instrument.json"
