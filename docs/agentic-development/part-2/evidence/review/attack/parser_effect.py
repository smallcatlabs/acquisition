import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Does fixing the parser's known faults move the case's numbers?
1. Build/fix answers whose findings carry Low/Medium/High (or Critical) instead of P tags: read each
   file at the freeze, count findings by word, map High/Critical->P1-ish, Medium->P2-ish, Low->P3-ish,
   and recompute 4a's round table ('with any P1/P2', 'with any finding').
2. The P1-per-answer series of 4g, with and without 2026-12-07, and the share of P1 among P1+P2."""
import csv, subprocess, re, collections
S = WORK
E = os.environ["ACQ_REPO"]
R = [r for r in csv.DictReader(open(f"{SHARED}/steps/reviews.tsv"), delimiter="\t")
     if r["kind"] == "answer" and r["reviews"] in ("build", "fixes")]
def blob(p):
    return subprocess.run(["git", "-C", E, "show", f"2db7dc95:{p}"], capture_output=True, text=True).stdout
pat = re.compile(r"^\s*(?:[-*]|\d+\.)\s.{0,60}?\b(Critical|High|Medium|Low)\b", re.I | re.M)
fixed = {}
odd = []
for r in R:
    ptags = sum(int(r[k]) for k in ("P0", "P1", "P2", "P3"))
    if ptags == 0 and int(r["untagged"]) > 0:
        words = [m.group(1).lower() for m in pat.finditer(blob(r["path"]))]
        c = collections.Counter(words)
        fixed[r["path"]] = c
        odd.append((r["path"], r["added_date"], r["round"], int(r["untagged"]), dict(c)))
print(f"build/fix answers with no P tag but untagged findings: {len(odd)}")
for o in odd: print("  ", *o)
def period(d): return "a<11-09" if d < "2026-11-09" else ("b11-09..11-24" if d < "2026-11-25" else "c>=11-25")
tab = collections.defaultdict(collections.Counter)
for r in R:
    rnd = min(int(r["round"]), 3)
    p12 = int(r["P0"]) + int(r["P1"]) + int(r["P2"])
    anyf = p12 + int(r["P3"]) + int(r["untagged"])
    c = fixed.get(r["path"], collections.Counter())
    p12f = p12 + c["critical"] + c["high"] + c["medium"]
    for per in ("all", period(r["added_date"])):
        t = tab[(per, rnd)]; t["n"] += 1; t["p12"] += p12 > 0; t["p12f"] += p12f > 0; t["any"] += anyf > 0
print("\nperiod round n  anyP1P2(parsed)  anyP1P2(with Low/Med/High mapped)  any finding")
for k in sorted(tab):
    t = tab[k]; print(f"  {k[0]:14} {k[1]} {t['n']:4}  {t['p12']:4} ({t['p12']/t['n']:.0%})   {t['p12f']:4} ({t['p12f']/t['n']:.0%})   {t['any']/t['n']:.0%}")
# 4g series
print("\nP1 per build/fix answer")
ser = collections.defaultdict(collections.Counter)
for r in R:
    d = r["added_date"]; p1 = int(r["P0"]) + int(r["P1"]); p2 = int(r["P2"])
    for per in (period(d), period(d) + ("_no1207" if d != "2026-12-07" else "_1207only")):
        ser[per]["n"] += 1; ser[per]["p1"] += p1; ser[per]["p2"] += p2
        ser[per]["any_p_tag"] += (p1 + p2 + int(r["P3"])) > 0
for k in sorted(ser):
    s = ser[k]; print(f"  {k:24} answers {s['n']:4}  P1 {s['p1']:3}  per answer {s['p1']/s['n']:.2f}  P1 share of P1+P2 {s['p1']/max(1,s['p1']+s['p2']):.0%}  answers with any P tag {s['any_p_tag']}  P1 per P-tagged answer {s['p1']/max(1,s['any_p_tag']):.2f}")
