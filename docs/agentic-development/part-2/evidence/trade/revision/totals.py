import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Reviser's check: the numerators and denominators behind the breaker's pooled rates, per week,
from attack/prose_rederive.tsv. Before = W44-W45, after = W46-W49. Run: python3 -I totals.py"""
import csv
S = os.path.join(EVIDENCE, "trade")
R = {r["week"]: r for r in csv.DictReader(open(S + "/attack/prose_rederive.tsv"), delimiter="\t")}
B, A = ["2026-W44", "2026-W45"], ["2026-W46", "2026-W47", "2026-W48", "2026-W49"]
f = lambda ws, c: sum(float(R[w][c]) for w in ws)
for lab, cols in [("all prose kB (tree gross+msg+issues+comments)", ["tree_gross_add_kB", "msg_kB", "issue_body_kB", "issue_comment_kB"]),
                  ("tree gross kB", ["tree_gross_add_kB"]), ("commit msg kB", ["msg_kB"]),
                  ("code lines changed, move-robust", ["prod_lines_chg_nomove"]), ("code lines changed, case rule", ["prod_lines_chg"])]:
    b = sum(f(B, c) for c in cols) / 2; a = sum(f(A, c) for c in cols) / 4
    print(f"{lab}: per week before {b:,.0f}, after {a:,.0f}, change {100*(a/b-1):+.0f}%")
