import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Does a shorter brief go with a worse build? Join briefs.tsv (bytes at first commit) to units.tsv (the review key
named by the brief's file stem) and read, per brief: build review rounds (max_round_build_series), and P0-P2 findings
summed over the build rounds (findings_by_round, rounds of the build series only; brief/design reviews excluded).
Groups: BEFORE = brief first committed before 2026-11-10, AFTER = from 2026-11-10. Size bands: <6 KB, 6-8 KB, >8 KB.
Within each period, Spearman correlation of brief bytes with rounds and with P0-P2.
Flaws: the review prompts changed on 11-09 and 11-25, so P-counts are not comparable across periods; C176 caps build
reviews at three from 11-09; a brief's key may not match its review key (unmatched are counted and left out); a brief
can serve several builds. Run: python3 -I brief_vs_build.py > brief_vs_build.txt"""
import csv, re, os, statistics, collections
S = os.path.join(SHARED, "steps")
units = {r["key"]: r for r in csv.DictReader(open(S + "/units.tsv"), delimiter="\t")}
def p01(s):
    tot = 0
    for m in re.finditer(r"r(\d+):P0=(\d+),P1=(\d+),P2=(\d+)", s or ""): tot += int(m.group(2)) + int(m.group(3)) + int(m.group(4))
    return tot
def first_round(s):
    m = re.search(r"r1:P0=(\d+),P1=(\d+),P2=(\d+)", s or ""); return sum(map(int, m.groups())) if m else 0
rows = []; unmatched = collections.Counter()
for b in csv.DictReader(open(S + "/briefs.tsv"), delimiter="\t"):
    if not b["first_date"] or b["first_date"] < "2026-10-27" or "TEMPLATE" in b["path"] or "PROMPT" in b["path"]: continue
    stem = os.path.basename(b["path"])[:-3]
    u = units.get(stem)
    per = "before" if b["first_date"] < "2026-11-10" else "after"
    if not u or int(u["n_build"] or 0) == 0: unmatched[per] += 1; continue
    rows.append((per, stem, int(b["bytes_at_first_commit"]), int(u["max_round_build_series"] or 0), p01(u["findings_by_round"]), first_round(u["findings_by_round"]), int(u["n_build"]) + int(u["n_fixes"] or 0)))
def rank(x):
    s = sorted(range(len(x)), key=lambda i: x[i]); r = [0] * len(x); i = 0
    while i < len(s):
        j = i
        while j + 1 < len(s) and x[s[j + 1]] == x[s[i]]: j += 1
        for k in range(i, j + 1): r[s[k]] = (i + j) / 2
        i = j + 1
    return r
def spear(a, b):
    ra, rb = rank(a), rank(b); ma, mb = statistics.mean(ra), statistics.mean(rb)
    num = sum((x - ma) * (y - mb) for x, y in zip(ra, rb)); den = (sum((x - ma) ** 2 for x in ra) * sum((y - mb) ** 2 for y in rb)) ** .5
    return num / den if den else float("nan")
print("unmatched briefs (no build review under the same key):", dict(unmatched))
for per in ("before", "after"):
    R = [r for r in rows if r[0] == per]
    print(f"\n{per}: {len(R)} briefs with build reviews; spearman(bytes, rounds) = {spear([r[2] for r in R], [r[3] for r in R]):.2f}; "
          f"spearman(bytes, P0-P2) = {spear([r[2] for r in R], [r[4] for r in R]):.2f}; spearman(bytes, round-1 P0-P2) = {spear([r[2] for r in R], [r[5] for r in R]):.2f}")
    for lo, hi, lab in ((0, 6000, "<6K"), (6000, 8000, "6-8K"), (8000, 10**9, ">8K")):
        B = [r for r in R if lo <= r[2] < hi]
        if not B: continue
        print(f"  {lab}: n={len(B)} rounds mean {statistics.mean(r[3] for r in B):.2f} median {statistics.median(r[3] for r in B)}; "
              f"P0-P2 mean {statistics.mean(r[4] for r in B):.2f} median {statistics.median(r[4] for r in B)}; share with >=3 rounds {sum(r[3] >= 3 for r in B)/len(B):.2f}; round-1 P0-P2 mean {statistics.mean(r[5] for r in B):.2f}")
with open(os.path.dirname(os.path.abspath(__file__)) + "/brief_vs_build.tsv", "w") as f:
    f.write("period\tstem\tbrief_bytes\tbuild_rounds\tP0_P2_all_rounds\tP0_P2_round1\tbuild_and_fix_answers\n")
    for r in rows: f.write("\t".join(map(str, r)) + "\n")
