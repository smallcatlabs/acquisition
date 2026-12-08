import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""How far a ruling reaches an agent before and after retirement, by the project's own reader.
For every product .rs file under crates/*/src present both at the freeze and at 51f2e4f9b7^ (the tree just
before the first batch of the 11-26/27 retirements, exported to ./oldtree by `git archive`), run
`tools/bothy.py pack --path FILE` (the freeze's bothy, run from inside $E, read-only; --root ./oldtree for
the old tree) and record, for each of the 52 ids retired on 11-26/27, whether the id appears in the output.
Old: the id's entry or its headline is printed. New: pack prints a pointer line naming the id only for a
file that cites it. Writes pack_reach.tsv. python3 -I pack_reach.py"""
import subprocess, os, re, csv, collections
E = os.environ["ACQ_REPO"]
D = os.path.dirname(os.path.abspath(__file__)); OLD = os.path.join(D, "oldtree")
ev = list(csv.DictReader(open(os.path.join(D, "..", "ruling_events.tsv")), delimiter="\t"))
ids = [i for e in ev if e["date"] in ("2026-11-26", "2026-11-27") for i in e["to_retired"].split()]
files = subprocess.run(["git", "-C", E, "ls-files", "crates/*/src/*.rs", "crates/*/src/**/*.rs"], capture_output=True, text=True).stdout.split()
files = [f for f in files if os.path.exists(os.path.join(OLD, f))]
def pack(f, root=None):
    cmd = ["python3", "-I", "tools/bothy.py"] + (["--root", root] if root else []) + ["pack", "--path", f]
    return subprocess.run(cmd, cwd=E, capture_output=True, text=True).stdout
res = collections.Counter(); per = collections.defaultdict(lambda: [0, 0])
oldsz = newsz = 0
for f in files:
    o = pack(f, OLD); n = pack(f)
    oldsz += len(o.encode()); newsz += len(n.encode())
    for i in ids:
        a = bool(re.search(rf"\b{i}\b", o)); b = bool(re.search(rf"\b{i}\b", n))
        per[i][0] += a; per[i][1] += b
with open(os.path.join(D, "pack_reach.tsv"), "w") as w:
    w.write("id\tfiles_reached_before\tfiles_reached_after\n")
    for i in ids: w.write(f"{i}\t{per[i][0]}\t{per[i][1]}\n")
tb = sum(v[0] for v in per.values()); ta = sum(v[1] for v in per.values())
print(f"files {len(files)}; ids {len(ids)}; file-id reaches before {tb}, after {ta}; mean pack bytes before {oldsz//len(files)}, after {newsz//len(files)}")
