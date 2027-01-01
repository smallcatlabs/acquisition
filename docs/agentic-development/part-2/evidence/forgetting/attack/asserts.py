import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Per commit in 10c40dc2..2db7dc95: assertion lines added and removed in .rs files of the 'tests' path class
(evidence/git/pathclass.py) and in product .rs files inside the diff (inline test modules are product by
that rule; counted separately). An assertion line: matches \bassert(_eq|_ne)?!|prop_assert|assert_matches!
outside a // comment. Rename detection on (-M), so a moved file counts nothing.
Also: golden/fixture files changed per commit (paths containing /goldens/ or /fixtures/).
Writes asserts.tsv. python3 -I asserts.py"""
import subprocess, os, re, importlib.util, collections
E = os.environ["ACQ_REPO"]
G = os.path.join(SHARED, "git")
D = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("pathclass", os.path.join(G, "pathclass.py"))
pc = importlib.util.module_from_spec(spec); spec.loader.exec_module(pc)
A = re.compile(r"\b(assert(_eq|_ne|_matches)?!|prop_assert(_eq|_ne)?!)")
p = subprocess.Popen(["git", "-C", E, "log", "-p", "-M", "--format=@@%H %ad %s", "--date=short", "10c40dc2..2db7dc95", "--", "crates/"],
                     stdout=subprocess.PIPE, text=True, errors="replace")
rows = []; cur = None; cls = None; path = None
def flush():
    if cur: rows.append(cur)
for line in p.stdout:
    if line.startswith("@@") and not line.startswith("@@ "):
        flush(); h, d, *s = line[2:].rstrip("\n").split(" ", 2)
        cur = dict(hash=h[:8], date=d, subj=(s[0] if s else ""), t_add=0, t_rem=0, p_add=0, p_rem=0, goldens=set())
        continue
    if line.startswith("+++ "):
        path = line[6:].rstrip("\n") if line.startswith("+++ b/") else None
        cls = pc.classify(path) if path else None
        if path and ("/goldens/" in path or "/fixtures/" in path): cur["goldens"].add(path)
        continue
    if line.startswith("--- "):
        continue
    if not path or not path.endswith(".rs"): continue
    if line[:1] in "+-" and A.search(line) and not line[1:].lstrip().startswith("//"):
        k = ("t_" if cls == "tests" else "p_" if cls == "product" else None)
        if k: cur[k + ("add" if line[0] == "+" else "rem")] += 1
flush()
with open(os.path.join(D, "asserts.tsv"), "w") as f:
    f.write("hash\tdate\ttest_assert_add\ttest_assert_rem\tsrc_assert_add\tsrc_assert_rem\tnet_all\tgolden_files\tsubject\n")
    for r in reversed(rows):
        net = r["t_add"] + r["p_add"] - r["t_rem"] - r["p_rem"]
        f.write(f"{r['hash']}\t{r['date']}\t{r['t_add']}\t{r['t_rem']}\t{r['p_add']}\t{r['p_rem']}\t{net}\t{len(r['goldens'])}\t{r['subj'][:110]}\n")
neg = [r for r in rows if r["t_add"] + r["p_add"] < r["t_rem"] + r["p_rem"]]
tot_add = sum(r["t_add"] + r["p_add"] for r in rows); tot_rem = sum(r["t_rem"] + r["p_rem"] for r in rows)
print("commits touching crates/:", len(rows), "assert lines added", tot_add, "removed", tot_rem)
print("commits with net fewer assertion lines:", len(neg), "net lost in them:", sum(r["t_rem"] + r["p_rem"] - r["t_add"] - r["p_add"] for r in neg))
big = [r for r in rows if len(r["goldens"]) >= 10]
print("commits changing >=10 golden/fixture files:", len(big))
