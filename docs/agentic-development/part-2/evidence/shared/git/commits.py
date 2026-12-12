import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""commits.tsv and weekly.tsv.  Run: python3 -I commits.py [E]"""
import subprocess, sys, re, datetime, collections, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pathclass import classify, CLASSES
E = sys.argv[1] if len(sys.argv) > 1 else os.environ["ACQ_REPO"]
OUT = os.path.dirname(os.path.abspath(__file__))
RANGE = "10c40dc2..2db7dc95"
GOV = {"rulings", "entry", "road", "briefs", "reviews", "audits", "records"}
REV = {"reviews", "road", "briefs"}

raw = subprocess.run(["git", "-C", E, "log", "--no-renames", "--numstat", "--reverse", "--topo-order",
                      "--format=%x1e%H%x1f%aI%x1f%s%x1f%b%x1f", RANGE],
                     capture_output=True, text=True, check=True).stdout
rows = []
for rec in raw.split("\x1e")[1:]:
    h, ad, subj, body, rest = rec.split("\x1f")
    add = collections.Counter(); rem = collections.Counter(); nbin = 0; classes = set(); nfiles = 0
    for l in rest.strip("\n").split("\n"):
        if not l.strip(): continue
        a, r, p = l.split("\t", 2)
        nfiles += 1
        c = classify(p); classes.add(c)
        if a == "-":
            nbin += 1; continue
        add[c] += int(a); rem[c] += int(r)
    models = []; coauth = []
    for l in body.split("\n"):
        m = re.match(r"(?i)assisted-by:\s*([^<;]+?)\s*<[^>]*>\s*$", l)
        if m: models.append(m.group(1))
        m = re.match(r"(?i)co-authored-by:\s*(Claude[^<]*?)\s*<[^>]*>\s*$", l)
        if m: coauth.append(m.group(1))
    step = ""
    for l in body.split("\n"):
        if l.startswith("Step: "): step = l[6:].strip(); break
    closes = re.findall(r"(?i)closes\s+#(\d+)", subj + "\n" + body)
    retired = [l for l in body.split("\n") if re.search(r"retired .*; held by", l)]
    d = ad[:10]
    y, w, _ = datetime.date.fromisoformat(d).isocalendar()
    pt = add["product"] + add["tests"]; rt = rem["product"] + rem["tests"]
    rows.append(dict(
        hash=h, author_date=ad, iso_week=f"{y}-W{w:02d}", subject=subj.replace("\t", " "),
        model=";".join(models), coauthor_claude=";".join(coauth), step=step,
        closes=";".join(dict.fromkeys(closes)),
        **{f"add_{c}": add[c] for c in CLASSES}, **{f"rem_{c}": rem[c] for c in CLASSES},
        n_binary_files=nbin, n_files=nfiles,
        only_governance=int(bool(classes) and classes <= GOV),
        only_reviews_or_road=int(bool(classes) and classes <= REV),
        touches_product=int("product" in classes), touches_tests=int("tests" in classes),
        net_deletion_product_tests=int(rt > pt),
        has_retired_line=int(bool(retired)), n_retired_lines=len(retired),
        body=body))
cols = ["hash", "author_date", "iso_week", "subject", "model", "coauthor_claude", "step", "closes"] + \
       [f"add_{c}" for c in CLASSES] + [f"rem_{c}" for c in CLASSES] + \
       ["n_binary_files", "n_files", "only_governance", "only_reviews_or_road", "touches_product",
        "touches_tests", "net_deletion_product_tests", "has_retired_line", "n_retired_lines"]
with open(os.path.join(OUT, "commits.tsv"), "w") as f:
    f.write("\t".join(cols) + "\n")
    for r in rows: f.write("\t".join(str(r[c]) for c in cols) + "\n")

# weekly
wk = collections.OrderedDict()
for r in rows:
    wk.setdefault(r["iso_week"], []).append(r)
models = sorted({r["model"] for r in rows if r["model"]} | ({"(none)"} if any(not r["model"] for r in rows) else set()))
flags = ["only_governance", "only_reviews_or_road", "touches_product", "touches_tests",
         "net_deletion_product_tests", "has_retired_line"]
hdr = ["iso_week", "first_date", "last_date", "commits"] + [f"commits_model[{m}]" for m in models] + \
      [f"commits_{x}" for x in flags] + [f"add_{c}" for c in CLASSES] + [f"rem_{c}" for c in CLASSES] + \
      ["distinct_steps_closed", "commits_with_step", "commits_with_closes"]
with open(os.path.join(OUT, "weekly.tsv"), "w") as f:
    f.write("\t".join(hdr) + "\n")
    for w, rs in wk.items():
        v = [w, min(r["author_date"][:10] for r in rs), max(r["author_date"][:10] for r in rs), len(rs)]
        for m in models:
            v.append(sum(1 for r in rs if (r["model"] or "(none)") == m))
        v += [sum(r[x] for r in rs) for x in flags]
        v += [sum(r[f"add_{c}"] for r in rs) for c in CLASSES]
        v += [sum(r[f"rem_{c}"] for r in rs) for c in CLASSES]
        v += [len({r["step"] for r in rs if r["step"]}), sum(1 for r in rs if r["step"]), sum(1 for r in rs if r["closes"])]
        f.write("\t".join(map(str, v)) + "\n")

# reconcile
tot_a = sum(r[f"add_{c}"] for r in rows for c in CLASSES); tot_r = sum(r[f"rem_{c}"] for r in rows for c in CLASSES)
ss = subprocess.run(["git", "-C", E, "diff", "--shortstat", "10c40dc2", "2db7dc95"], capture_output=True, text=True).stdout.strip()
ss2 = subprocess.run(["git", "-C", E, "diff", "--shortstat", "--no-renames", "10c40dc2", "2db7dc95"], capture_output=True, text=True).stdout.strip()
n = subprocess.run(["git", "-C", E, "rev-list", "--count", RANGE], capture_output=True, text=True).stdout.strip()
with open(os.path.join(OUT, "reconcile_commits.txt"), "w") as f:
    f.write(f"rows in commits.tsv: {len(rows)}\nrev-list --count: {n}\n")
    f.write(f"sum of per-commit added: {tot_a}\nsum of per-commit removed: {tot_r}\nsum net: {tot_a-tot_r}\n")
    f.write(f"git diff --shortstat 10c40dc2 2db7dc95: {ss}\n(with --no-renames): {ss2}\n")
    f.write(f"commits with a binary file: {sum(1 for r in rows if r['n_binary_files'])}; binary file entries: {sum(r['n_binary_files'] for r in rows)}\n")
    f.write(f"commits with no model: {sum(1 for r in rows if not r['model'])}; with no touched files: {sum(1 for r in rows if not r['n_files'])}\n")
    f.write("models: " + str(collections.Counter(r['model'] or '(none)' for r in rows)) + "\n")
print(open(os.path.join(OUT, "reconcile_commits.txt")).read())
