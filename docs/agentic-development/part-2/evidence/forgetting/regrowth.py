import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""What grew in decisions/ after the retirement wave: live ruling bytes per id at 6e37a5e4 (last retirement of
11-27) and at the freeze; new ids vs grown ids vs shrunk; plus Retired and Not-doing lines' bytes and other files.
python3 -I regrowth.py -> regrowth.txt"""
import subprocess, re, os, collections
E = os.environ["ACQ_REPO"]
BUL = re.compile(r"^- \*\*C(\d+)\b")
def git(*a): return subprocess.run(["git", "-C", E, *a], capture_output=True, text=True).stdout
def state(rev):
    live = {}; other = collections.Counter(); files = {}
    for l in git("ls-tree", "-r", "-l", rev, "--", "decisions/").split("\n"):
        if not l.strip(): continue
        meta, p = l.split("\t"); files[p] = int(meta.split()[3])
        if not p.endswith(".md"): continue
        sect = ""; cur = None
        for line in git("show", f"{rev}:{p}").split("\n"):
            if line.startswith("#"): sect = line.lower(); cur = None; other["headings"] += len(line) + 1; continue
            m = BUL.match(line)
            kind = "retired" if "retired" in sect else "notdoing" if "not doing" in sect else "live"
            if m and kind == "live": cur = int(m.group(1)); live[cur] = len(line.encode()) + 1; continue
            if line.startswith(" ") and line.strip() and cur is not None and kind == "live": live[cur] += len(line.encode()) + 1; continue
            cur = None
            if kind == "live" and not line.startswith("- **C"): other["prose_outside_bullets"] += len(line.encode()) + 1
            else: other[kind] += len(line.encode()) + 1
    return live, other, files
a = state("6e37a5e4"); b = state("2db7dc95")
new = {i: b[0][i] for i in b[0] if i not in a[0]}
grown = {i: b[0][i] - a[0][i] for i in b[0] if i in a[0] and b[0][i] > a[0][i]}
shrunk = {i: b[0][i] - a[0][i] for i in b[0] if i in a[0] and b[0][i] < a[0][i]}
gone = [i for i in a[0] if i not in b[0]]
o = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "regrowth.txt"), "w")
o.write(f"decisions/ bytes: 6e37a5e4 {sum(a[2].values())}  freeze {sum(b[2].values())}\n")
o.write(f"live bullets: {len(a[0])} ({sum(a[0].values())} B) -> {len(b[0])} ({sum(b[0].values())} B)\n")
o.write(f"new ids: {len(new)} = {sorted(new)} adding {sum(new.values())} B\n")
o.write(f"grown existing: {len(grown)} adding {sum(grown.values())} B; largest {sorted(grown.items(), key=lambda x: -x[1])[:8]}\n")
o.write(f"shrunk existing: {len(shrunk)} removing {-sum(shrunk.values())} B\nleft live set: {gone}\n")
o.write(f"other text (headings, retired lines, not-doing, prose): {dict(a[1])} -> {dict(b[1])}\n")
for p in sorted(set(a[2]) | set(b[2])): o.write(f"  {p}: {a[2].get(p, 0)} -> {b[2].get(p, 0)}\n")
o.close(); print(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "regrowth.txt")).read())
