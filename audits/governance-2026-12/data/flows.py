#!/usr/bin/env python3
"""Per-commit byte deltas by container (first-parent, Rust project paths only)."""
import subprocess, json, os, sys, re, importlib.util, collections, datetime
REPO = "."  # run from the tree's root
OUT = "out"  # a scratch directory outside the tree
SPIKE = "spikes/rust-playground/"
GT = ("docs/design/network-ground-truth.md", "docs/design/trade-ground-truth.md")
spec = importlib.util.spec_from_file_location("s", os.path.join(OUT, "sample_lib.py"))
s = importlib.util.module_from_spec(spec); spec.loader.exec_module(s)

raw = subprocess.run(["git", "-C", REPO, "log", "--first-parent", "--diff-merges=first-parent", "--since=2026-08-10",
                      "main", "--raw", "--no-abbrev", "--no-renames", "--format=%x1e%H%x1f%ad%x1f%s", "--date=short"],
                     capture_output=True, text=True, check=True).stdout
cat = subprocess.Popen(["git", "-C", REPO, "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
def blob(sha):
    cat.stdin.write((sha + "\n").encode()); cat.stdin.flush()
    hdr = cat.stdout.readline().split(); n = int(hdr[2]); d = cat.stdout.read(n); cat.stdout.read(1)
    return d.decode("utf-8", "replace")
cache = {}
Z = "0" * 40
def measure(rel, sha):
    """Return dict of container->bytes for one blob at rel path."""
    if sha == Z: return {}
    if (rel, sha) in cache: return cache[(rel, sha)]
    out = {}
    if rel.endswith(".md"):
        out["md_" + s.bucket(rel)] = len(blob(sha).encode())
    elif rel.endswith(".rs"):
        segs = rel.split("/")
        is_test = any(x in ("tests", "unit", "benches") for x in segs[:-1]) or segs[-1] == "tests.rs"
        r = s.rust_analyse(blob(sha), is_test)
        out["rs_code_prod"] = r["code_b"] - r["t_code_b"]; out["rs_code_test"] = r["t_code_b"]
        out["rs_doc_prod"] = r["doc_b"] - r["t_doc_b"]; out["rs_doc_test"] = r["t_doc_b"]
        out["rs_cmt_prod"] = r["cmt_b"] - r["t_cmt_b"]; out["rs_cmt_test"] = r["t_cmt_b"]
    elif rel.startswith("tools/") and rel.count("/") == 1 and rel.endswith((".sh", ".py")):
        r = s.script_analyse(blob(sha), rel.endswith(".py"))
        out["tools_code"] = r["code_b"]; out["tools_cmt"] = r["cmt_b"]
    cache[(rel, sha)] = out
    return out

rows = []
for rec in raw.split("\x1e")[1:]:
    lines = rec.strip("\n").split("\n")
    h, d, subj = lines[0].split("\x1f")
    delta = collections.Counter()
    for l in lines[1:]:
        if not l.startswith(":"): continue
        meta, path = l.split("\t", 1)
        _, _, a, b, st = meta.split()
        if path.startswith(SPIKE): rel = path[len(SPIKE):]
        elif path in GT: rel = path
        elif d >= "2026-10-12": rel = path
        else: continue
        if rel.startswith("target/"): continue
        for k, v in measure(rel, b).items(): delta[k] += v
        for k, v in measure(rel, a).items(): delta[k] -= v
    if h.startswith("e7b813b8"): delta = collections.Counter()  # root swap: layout change, C++ tree removed
    rows.append((h[:8], d, subj, dict(delta)))
rows.reverse()
keys = sorted({k for r in rows for k in r[3]})
with open(os.path.join(OUT, "commit_deltas.tsv"), "w") as f:
    f.write("hash\tdate\t" + "\t".join(keys) + "\tsubject\n")
    for h, d, subj, dl in rows:
        f.write(f"{h}\t{d}\t" + "\t".join(str(dl.get(k, 0)) for k in keys) + "\t" + subj.replace("\t", " ") + "\n")
# weekly flows
wk = collections.defaultdict(collections.Counter)
for h, d, subj, dl in rows:
    dt = datetime.date.fromisoformat(d); w = str(dt - datetime.timedelta(days=dt.weekday()))
    for k, v in dl.items(): wk[w][k] += v
with open(os.path.join(OUT, "weekly_flows.tsv"), "w") as f:
    f.write("week\t" + "\t".join(keys) + "\n")
    for w in sorted(wk):
        f.write(w + "\t" + "\t".join(str(wk[w].get(k, 0)) for k in keys) + "\n")
print(len(rows), keys)
