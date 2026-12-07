import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Baseline for 4d's survival figure. The case: of code lines a fix round added, 69% are still in the
same file 30 days later, against 79% for builds. What is the rate for every commit in the same weeks?
Rule copied from scripts/d_growth.py: code paths (crates/**, tools/**, .githooks/**, not .md, not
roadmap/audits/decisions/docs), added lines stripped and >= 8 chars, present as a whole line in the same
path at the last first-parent commit 30 days after the commit. Unit: each non-merge commit in
10c40dc2..2db7dc95 whose date is 30+ days before the freeze, diffed against its first parent.
Also split: product vs test lines; and the commit's lines whose file a later commit touched within
7 days (hot files) vs not."""
import subprocess, collections
E = os.environ["ACQ_REPO"]
def git(*a): return subprocess.run(["git", "-C", E, *a], capture_output=True, text=True).stdout
def cls(p):
    if p.endswith(".md") or p.split("/")[0] in ("roadmap", "audits", "decisions", "docs"): return None
    if p.startswith("crates/"):
        return "test" if ("/tests/" in p or p.endswith("tests.rs")) else "product"
    if p.startswith("tools/") or p.startswith(".githooks/"): return "tool"
    return None
freeze_t = int(git("show", "-s", "--format=%ct", "HEAD").strip())
commits = [l.split() for l in git("rev-list", "--first-parent", "--no-merges", "--format=%H %ct", "10c40dc2..HEAD").split("\n") if l and not l.startswith("commit")]
tot = collections.Counter(); surv = collections.Counter(); cache = {}
def at(t):
    k = t // 3600
    if k not in cache: cache[k] = git("rev-list", "-1", "--first-parent", f"--before={t}", "HEAD").strip()
    return cache[k]
n_commits = 0
for h, t in commits:
    t = int(t)
    if t + 30 * 86400 > freeze_t: continue
    out = git("diff", "--no-renames", "-U0", h + "^", h)
    added = collections.defaultdict(list); path = None
    for ln in out.split("\n"):
        if ln.startswith("+++ "): path = ln[6:] if ln.startswith("+++ b/") else None
        elif path and cls(path) and ln.startswith("+") and not ln.startswith("+++"):
            s = ln[1:].strip()
            if len(s) >= 8: added[path].append(s)
    if not added: continue
    n_commits += 1
    later = at(t + 30 * 86400)
    for p, lines in added.items():
        have = {x.strip() for x in git("show", f"{later}:{p}").split("\n")}
        c = cls(p)
        for x in lines:
            tot[c] += 1; tot["all"] += 1
            if x in have: surv[c] += 1; surv["all"] += 1
print(f"commits with code lines, 30+ days before freeze: {n_commits}")
for k in ("all", "product", "test", "tool"):
    print(f"  {k:8} lines {tot[k]:6}  still there at +30d {surv[k]:6} ({surv[k]/max(1,tot[k]):.0%})")
