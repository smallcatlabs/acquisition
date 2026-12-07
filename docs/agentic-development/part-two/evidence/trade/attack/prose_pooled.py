import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Pooled before (W44-W45) and after (W46-W49) prose per product+test line, from prose_rederive.tsv (kB columns)
and the case's all_prose.tsv. Bytes per line. 'nomove' = the move-robust denominator of prose_rederive.py.
Run: python3 -I prose_pooled.py > prose_pooled.txt"""
import csv
S = os.path.join(EVIDENCE, "trade")
R = {r["week"]: r for r in csv.DictReader(open(S + "/attack/prose_rederive.tsv"), delimiter="\t")}
C = {r["week"]: r for r in csv.DictReader(open(S + "/all_prose.tsv"), delimiter="\t")}
B, A = ["2026-W44", "2026-W45"], ["2026-W46", "2026-W47", "2026-W48", "2026-W49"]
f = lambda ws, col, T=R: sum(float(T[w][col]) for w in ws)
def line(lab, num, den):
    b = 1000 * sum(f(B, c) for c in num) / f(B, den); a = 1000 * sum(f(A, c) for c in num) / f(A, den)
    print(f"{lab}: before {b:.1f} B/line, after {a:.1f} B/line, change {100*(a/b-1):+.0f}%")
line("tree gross / case denominator", ["tree_gross_add_kB"], "prod_lines_chg")
line("tree net / case denominator", ["tree_net_kB"], "prod_lines_chg")
line("tree gross / move-robust", ["tree_gross_add_kB"], "prod_lines_chg_nomove")
line("tree net / move-robust", ["tree_net_kB"], "prod_lines_chg_nomove")
line("commit messages / case denominator", ["msg_kB"], "prod_lines_chg")
line("commit messages / move-robust", ["msg_kB"], "prod_lines_chg_nomove")
line("issue bodies+comments / move-robust", ["issue_body_kB", "issue_comment_kB"], "prod_lines_chg_nomove")
line("all, tree gross / move-robust", ["tree_gross_add_kB", "msg_kB", "issue_body_kB", "issue_comment_kB"], "prod_lines_chg_nomove")
line("all, tree net / move-robust", ["tree_net_kB", "msg_kB", "issue_body_kB", "issue_comment_kB"], "prod_lines_chg_nomove")
line("rulings+entry written / move-robust", ["rulings_entry_add_kB"], "prod_lines_chg_nomove")
b = 1000 * f(B, "total_kB", C) / f(B, "product_test_lines", C); a = 1000 * f(A, "total_kB", C) / f(A, "product_test_lines", C)
print(f"the case's own all_prose.tsv, pooled: before {b:.1f}, after {a:.1f}, change {100*(a/b-1):+.0f}%")
