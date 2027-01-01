import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Brief sizes at first commit, before and after the brief byte rule of 2026-11-09 (C174, commit 8bd924bb,
21:53 local). Briefs from briefs.tsv first added in the range, TEMPLATE and PROMPT files left out. Prints a histogram
by 2,000-byte bins. Also the model trailer of each brief's first commit (commits.tsv), to separate model from rule.
python3 -I brief_sizes.py -> brief_sizes.txt"""
import csv, collections
S = WORK
model = {r["hash"][:8]: r["model"] for r in csv.DictReader(open(SHARED + "/git/commits.tsv"), delimiter="\t")}
rows = [r for r in csv.DictReader(open(SHARED + "/steps/briefs.tsv"), delimiter="\t")
        if r["first_date"] and r["first_date"] >= "2026-10-27" and "TEMPLATE" not in r["path"] and "PROMPT" not in r["path"]]
out = []
for label, cond in (("before 11-10", lambda r: r["first_date"] < "2026-11-10"), ("from 11-10", lambda r: r["first_date"] >= "2026-11-10")):
    rs = [r for r in rows if cond(r)]
    for mlabel in ("all", "fable", "opus"):
        sub = [r for r in rs if mlabel == "all" or mlabel in (model.get(r["first_commit"][:8], "") or "").lower()]
        if not sub: continue
        b = collections.Counter(min(int(r["bytes_at_first_commit"]) // 2000, 10) for r in sub)
        over = sum(1 for r in sub if int(r["bytes_at_first_commit"]) > 8000)
        mods = collections.Counter((model.get(r["first_commit"][:8], "") or "none") for r in sub)
        out.append(f"{label} [{mlabel}]: n={len(sub)} over 8000: {over}; bins(2KB): " + " ".join(f"{k*2}-{k*2+2}K:{b[k]}" for k in sorted(b)) + f"; models {dict(mods)}")
open(EVIDENCE + "/trade/brief_sizes.txt", "w").write("\n".join(out) + "\n"); print("\n".join(out))
