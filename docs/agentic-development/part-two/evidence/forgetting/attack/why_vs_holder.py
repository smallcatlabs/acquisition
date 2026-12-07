import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""For each retired id given, print the *Why:* of its last live text (the file at the parent of its retiring
commit) and the comment block under the id at each holder line `bothy.py show` names (run inside $E).
python3 -I why_vs_holder.py C29 C94 ... > why_vs_holder.txt"""
import subprocess, os, re, csv, sys
E = os.environ["ACQ_REPO"]
D = os.path.dirname(os.path.abspath(__file__))
G = os.path.join(SHARED, "git")
ev = list(csv.DictReader(open(os.path.join(D, "..", "ruling_events.tsv")), delimiter="\t"))
files = {r["id"]: r["file_at_freeze"] for r in csv.DictReader(open(os.path.join(G, "rulings.tsv")), delimiter="\t")}
def git(*a): return subprocess.run(["git", "-C", E, *a], capture_output=True, text=True).stdout
for i in sys.argv[1:]:
    h = next(e["hash"] for e in ev if i in e["to_retired"].split())
    t = git("show", f"{h}^:{files[i]}")
    m = re.search(r"^- \*\*" + i + r"\b.*?(?=\n- |\n#|\n\n|\Z)", t, re.M | re.S)
    live = m.group(0) if m else "?"
    why = re.search(r"\*Why:\*(.*?)(\*Pinned:\*|$)", live, re.S)
    print("=" * 90); print(i, "retired at", h[:8]); print("HEADLINE:", re.sub(r"\s+", " ", live.split("**")[1])[:300] if "**" in live else "?")
    print("WHY:", re.sub(r"\s+", " ", why.group(1)).strip() if why else "(no Why)")
    sh = subprocess.run(["python3", "-I", "tools/bothy.py", "show", i], cwd=E, capture_output=True, text=True).stdout
    for line in sh.splitlines():
        mm = re.match(r"Held by (\S+): (.*)", line)
        if not mm: continue
        path = mm.group(1); lns = [int(x) for x in re.findall(r"line (\d+)", mm.group(2))]
        src = git("show", f"2db7dc95:{path}").split("\n")
        for ln in lns[:1]:
            k = ln - 1; j = k
            while j + 1 < len(src) and re.match(r"\s*(//|#)", src[j + 1]) and j - k < 25: j += 1
            print(f"  HOLDER {path}:{ln}:"); print("\n".join("    " + s.strip() for s in src[k:j + 1]))
