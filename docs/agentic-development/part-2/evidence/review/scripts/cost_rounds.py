import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Cost: wall time between consecutive reviewed commits of one build series (round N to N+1:
review wait + reading + fix + checks + commit), and between a reviewed commit and the commit
that saved its answer (the review wait as the builder sees it). Author times via git."""
import csv, subprocess, collections, statistics, datetime
E = os.environ["ACQ_REPO"]
S = WORK
R = [r for r in csv.DictReader(open(f"{SHARED}/steps/reviews.tsv"), delimiter="\t")
     if r["kind"] == "answer" and r["reviews"] in ("build", "fixes") and r["named_commit_exists"] == "yes"]
hashes = sorted({r["named_commit"] for r in R} | {r["added_commit"] for r in R})
out = subprocess.run(["git", "-C", E, "show", "-s", "--format=%h %at %ct"] + [h for h in hashes],
                     capture_output=True, text=True).stdout.split("\n")
t = {}
for line in out:
    p = line.split()
    if len(p) == 3:
        t[p[0][:8]] = int(p[1])
def T(h): return t.get(h[:8])
wait = []   # reviewed commit -> answer saved
gap = []    # round N reviewed commit -> round N+1 reviewed commit
by = collections.defaultdict(list)
for r in R:
    by[r["key"]].append(r)
for k, rs in by.items():
    rs.sort(key=lambda r: int(r["round"]))
    for r in rs:
        a, b = T(r["named_commit"]), T(r["added_commit"])
        if a and b and b >= a:
            wait.append((b - a) / 60)
    for x, y in zip(rs, rs[1:]):
        a, b = T(x["named_commit"]), T(y["named_commit"])
        if a and b and b > a:
            gap.append(((b - a) / 60, y["added_date"]))
def summ(name, v):
    v = sorted(v)
    q = statistics.quantiles(v, n=4)
    print(f"{name}\tn={len(v)}\tmedian={statistics.median(v):.0f} min\tp25={q[0]:.0f}\tp75={q[2]:.0f}\tshare<=30min={sum(x<=30 for x in v)/len(v):.0%}\tshare>6h={sum(x>360 for x in v)/len(v):.0%}")
summ("reviewed commit -> answer committed", wait)
summ("round N commit -> round N+1 commit (all)", [g for g, d in gap])
summ("  ... rounds added before 11-25", [g for g, d in gap if d < "2026-11-25"])
summ("  ... rounds added from 11-25", [g for g, d in gap if d >= "2026-11-25"])
summ("  ... rounds added from 12-03", [g for g, d in gap if d >= "2026-12-03"])
