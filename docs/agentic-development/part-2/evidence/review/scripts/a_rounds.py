import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""4a: by round of the build series, share of answers with any P1/P2, any finding, zero findings.
Split at 2026-11-09 (P marks defined in the prompt from 8bd924bb) and 2026-11-25 (6062ff90)."""
import csv, collections
S = WORK
R = [r for r in csv.DictReader(open(f"{SHARED}/steps/reviews.tsv"), delimiter="\t")
     if r["kind"] == "answer" and r["reviews"] in ("build", "fixes")]
def period(d):
    return "a<11-09" if d < "2026-11-09" else ("b11-09..11-24" if d < "2026-11-25" else "c>=11-25")
tab = collections.defaultdict(lambda: collections.Counter())
for r in R:
    rnd = min(int(r["round"]), 3)
    p12 = int(r["P0"]) + int(r["P1"]) + int(r["P2"])
    anyf = p12 + int(r["P3"]) + int(r["untagged"])
    for per in (period(r["added_date"]), "all"):
        t = tab[(per, rnd)]
        t["n"] += 1
        t["p12"] += p12 > 0
        t["p1"] += int(r["P1"]) + int(r["P0"]) > 0
        t["any"] += anyf > 0
        t["only_p3"] += (p12 == 0 and int(r["P3"]) > 0)
        t["sum_p1"] += int(r["P1"]) + int(r["P0"]); t["sum_p2"] += int(r["P2"]); t["sum_p3"] += int(r["P3"])
print("period\tround(3=3+)\tn\tany_P1P2\tany_P1\tany_finding\tonly_P3\tzero\tP1\tP2\tP3\tP1P2_per_answer")
for k in sorted(tab):
    t = tab[k]
    print(f"{k[0]}\t{k[1]}\t{t['n']}\t{t['p12']} ({t['p12']/t['n']:.0%})\t{t['p1']}\t{t['any']} ({t['any']/t['n']:.0%})\t{t['only_p3']}\t{t['n']-t['any']}\t{t['sum_p1']}\t{t['sum_p2']}\t{t['sum_p3']}\t{(t['sum_p1']+t['sum_p2'])/t['n']:.2f}")
