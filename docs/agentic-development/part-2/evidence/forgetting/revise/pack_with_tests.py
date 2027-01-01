import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""The pack's reach of the 52 rulings retired 11-26/27, before and after, when a builder names the changed
file together with tests (AGENTS.md: `pack --path <file> <its tests>`), beside the file named alone (the
breaker's attack/pack_reach.py, same 166 files, same freeze bothy run read-only from inside $E, --root
attack/oldtree for the tree at 51f2e4f9b7^). "Its tests" has no mechanical rule, so this passes every test
file of the file's crate (path class 'tests', .rs) present in that tree: an upper bound on what naming
tests adds. python3 -I pack_with_tests.py"""
import subprocess, os, re, csv, importlib.util, collections
E = os.environ["ACQ_REPO"]
F = os.path.join(EVIDENCE, "forgetting")
G = os.path.join(SHARED, "git")
spec = importlib.util.spec_from_file_location("pathclass", os.path.join(G, "pathclass.py"))
pc = importlib.util.module_from_spec(spec); spec.loader.exec_module(pc)
OLD = os.path.join(F, "attack", "oldtree")
ev = list(csv.DictReader(open(os.path.join(F, "ruling_events.tsv")), delimiter="\t"))
ids = [i for e in ev if e["date"] in ("2026-11-26", "2026-11-27") for i in e["to_retired"].split()]
files = subprocess.run(["git", "-C", E, "ls-files", "crates/*/src/*.rs", "crates/*/src/**/*.rs"], capture_output=True, text=True).stdout.split()
files = [f for f in files if os.path.exists(os.path.join(OLD, f))]
new_all = subprocess.run(["git", "-C", E, "ls-files", "crates/"], capture_output=True, text=True).stdout.split()
old_all = [os.path.relpath(os.path.join(dp, n), OLD) for dp, _, ns in os.walk(os.path.join(OLD, "crates")) for n in ns]
def tests_by_crate(paths):
    t = collections.defaultdict(list)
    for p in paths:
        if p.endswith(".rs") and pc.classify(p) == "tests": t[p.split("/")[1]].append(p)
    return t
tn, to = tests_by_crate(new_all), tests_by_crate(old_all)
def reach(args, root=None):
    cmd = ["python3", "-I", "tools/bothy.py"] + (["--root", root] if root else []) + ["pack", "--path", *args]
    out = subprocess.run(cmd, cwd=E, capture_output=True, text=True).stdout
    return sum(bool(re.search(rf"\b{i}\b", out)) for i in ids)
c = collections.Counter()
for f in files:
    cr = f.split("/")[1]
    c["old alone"] += reach([f], OLD); c["new alone"] += reach([f])
    c["old with tests"] += reach([f] + [t for t in to[cr] if t != f], OLD)
    c["new with tests"] += reach([f] + [t for t in tn[cr] if t != f])
print(f"files {len(files)}; ids {len(ids)}; file-ruling pairs reached: {dict(c)}")
