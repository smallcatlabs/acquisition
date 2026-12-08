import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Per commit, which ruling ids leave the live set and where they go (retired line, gone, other).
Run: python3 -I ruling_events.py [E]   -> ruling_events.tsv
Parse rule as counts.py (registry.py's): a bullet ^- **C<n> starts a ruling; a heading containing
"retired" or "not doing" makes the bullets under it not live. Files: decisions/*.md, AGENTS.md, CONTEXT.md.
"""
import subprocess, sys, os, re
E = sys.argv[1] if len(sys.argv) > 1 else os.environ["ACQ_REPO"]
OUT = os.path.dirname(os.path.abspath(__file__))
BUL = re.compile(r"^- \*\*C(\d+)\b")
def git(*a): return subprocess.run(["git", "-C", E, *a], capture_output=True, text=True, check=True).stdout
def state(rev):
    live, ret = set(), set()
    files = [p for p in git("ls-tree", "-r", "--name-only", rev, "--", "decisions/").split("\n") if re.fullmatch(r"decisions/[^/]+\.md", p)]
    for p in files + ["AGENTS.md", "CONTEXT.md"]:
        r = subprocess.run(["git", "-C", E, "show", f"{rev}:{p}"], capture_output=True, text=True)
        if r.returncode: continue
        sect = ""
        for line in r.stdout.split("\n"):
            if line.startswith("#"): sect = line.lower(); continue
            m = BUL.match(line)
            if m:
                i = int(m.group(1))
                if "retired" in sect: ret.add(i)
                elif "not doing" not in sect: live.add(i)
    return live, ret
hs = git("log", "--reverse", "--format=%H", "10c40dc2..2db7dc95", "--", "decisions/", "AGENTS.md", "CONTEXT.md").split()
prev = state("10c40dc2")
with open(os.path.join(OUT, "ruling_events.tsv"), "w") as f:
    f.write("hash\tdate\tsubject\tleft_live\tto_retired\tgone_or_other\tnew_live\n")
    for h in hs:
        cur = state(h)
        left = sorted(prev[0] - cur[0]); new = sorted(cur[0] - prev[0])
        if left:
            to_ret = [i for i in left if i in cur[1]]; other = [i for i in left if i not in cur[1]]
            d, s = git("log", "-1", "--format=%ad\t%s", "--date=short", h).strip().split("\t", 1)
            f.write(f"{h[:10]}\t{d}\t{s}\t{len(left)}\t{' '.join('C%d' % i for i in to_ret)}\t{' '.join('C%d' % i for i in other)}\t{' '.join('C%d' % i for i in new)}\n")
        prev = cur
print("done")
