import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""1f: lines of tests changed per line of product changed, by week, over commits that touch product.
Run: python3 -I tax.py [E]  -> tax_weekly.tsv, tax_commits.tsv
Classes by path (same as evidence/git/pathclass.py, simplified to what this needs):
  product = crates/<c>/src/** not a test path (inline #[cfg(test)] modules count as product: a blind spot)
  test_code = crates/<c>/tests/**.rs, crates/<c>/unit/**.rs, src test paths (.rs)
  test_data = everything else under tests/ or unit/ (goldens, fixtures, .txt/.json)
Changed = added + removed lines (numstat, --no-renames). Ratio1 = sum(test)/sum(product) per week;
Ratio2 = median over commits of test/product (commits with product changed >= 10 lines).
Also the stock: product and test .rs lines at each week's last commit (from density.tsv, not recomputed).
"""
import subprocess, sys, os, re, datetime, statistics, collections
E = sys.argv[1] if len(sys.argv) > 1 else os.environ["ACQ_REPO"]
OUT = os.path.dirname(os.path.abspath(__file__))
def cls(p):
    m = re.match(r"crates/[^/]+/(src|tests|unit)/(.*)", p)
    if not m: return None
    top, rest = m.groups()
    srctest = top == "src" and (re.search(r"(^|/)tests(/|\.rs$)", rest) or re.search(r"(_tests?|^tests_[^/]*)\.rs$", os.path.basename(rest)) or rest.endswith("mock-items.json"))
    if top == "src" and not srctest: return "product"
    return "test_code" if p.endswith(".rs") else "test_data"
out = subprocess.run(["git", "-C", E, "log", "--reverse", "--no-renames", "--numstat", "--format=\x1e%H\t%aI\t%s", "10c40dc2..2db7dc95"], capture_output=True, text=True).stdout
rows = []
for blk in out.split("\x1e")[1:]:
    ls = blk.strip("\n").split("\n"); h, ad, s = ls[0].split("\t", 2)
    c = collections.Counter()
    for l in ls[1:]:
        if not l.strip(): continue
        a, r, p = l.split("\t", 2)
        if a == "-": continue
        k = cls(p)
        if k: c[k] += int(a) + int(r)
    if c["product"] > 0:
        y, w, _ = datetime.date.fromisoformat(ad[:10]).isocalendar()
        rows.append((f"{y}-W{w:02d}", h[:10], s, c["product"], c["test_code"], c["test_data"]))
with open(os.path.join(OUT, "tax_commits.tsv"), "w") as f:
    f.write("week\thash\tsubject\tproduct_changed\ttest_code_changed\ttest_data_changed\n")
    for r in rows: f.write("\t".join(map(str, r)) + "\n")
wk = collections.defaultdict(list)
for r in rows: wk[r[0]].append(r)
with open(os.path.join(OUT, "tax_weekly.tsv"), "w") as f:
    f.write("week\tcommits_touching_product\tproduct_changed\ttest_code_changed\ttest_data_changed\tratio_code\tratio_code_plus_data\tmedian_commit_ratio_code_plus_data\tcommits_ge10\n")
    for w in sorted(wk):
        rs = wk[w]; P = sum(r[3] for r in rs); T = sum(r[4] for r in rs); D = sum(r[5] for r in rs)
        per = [(r[4] + r[5]) / r[3] for r in rs if r[3] >= 10]
        f.write(f"{w}\t{len(rs)}\t{P}\t{T}\t{D}\t{T/P:.2f}\t{(T+D)/P:.2f}\t{statistics.median(per):.2f}\t{len(per)}\n")
print(open(os.path.join(OUT, "tax_weekly.tsv")).read())
