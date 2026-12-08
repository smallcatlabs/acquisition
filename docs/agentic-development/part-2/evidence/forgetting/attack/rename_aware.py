import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Re-count product+test lines removed in 10c40dc2..2db7dc95 with git's rename detection (-M, and -C for
copies), using the evidence base's own path classifier (evidence/git/pathclass.py, imported by path).
Per commit: gross removed (as commits.tsv, no rename detection), removed with -M, and 'net let go' =
max(0, removed_M - added_M). Writes rename_aware.tsv. python3 -I rename_aware.py"""
import subprocess, os, sys, csv, importlib.util, collections
E = os.environ["ACQ_REPO"]
G = os.path.join(SHARED, "git")
D = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("pathclass", os.path.join(G, "pathclass.py"))
pc = importlib.util.module_from_spec(spec); spec.loader.exec_module(pc)
def numstat(flags):
    out = subprocess.run(["git", "-C", E, "log", "--format=@@%H", "--numstat", *flags, "10c40dc2..2db7dc95"],
                         capture_output=True, text=True).stdout
    res = collections.defaultdict(lambda: [0, 0]); h = None
    for line in out.splitlines():
        if line.startswith("@@"): h = line[2:10]; continue
        p = line.split("\t")
        if len(p) < 3 or p[0] == "-": continue
        path = p[2]
        if "=>" in path:  # rename: take destination
            if "{" in path:
                pre, rest = path.split("{", 1); mid, post = rest.split("}", 1)
                path = pre + mid.split(" => ")[1] + post
            else: path = path.split(" => ")[1]
            path = path.replace("//", "/")
        if pc.classify(path) in ("product", "tests"):
            res[h][0] += int(p[0]); res[h][1] += int(p[1])
    return res
plain = numstat(["--no-renames"]); ren = numstat(["-M"])
rows = list(csv.DictReader(open(os.path.join(G, "commits.tsv")), delimiter="\t"))
tot = collections.Counter()
with open(os.path.join(D, "rename_aware.tsv"), "w") as f:
    f.write("hash\tdate\tgross_rem_tsv\tgross_rem_plain\trem_M\tadd_M\tnet_let_go_M\tsubject\n")
    for r in rows:
        h = r["hash"][:8]; g = int(r["rem_product"]) + int(r["rem_tests"])
        a, b = plain.get(h, [0, 0]); am, rm = ren.get(h, [0, 0])
        net = max(0, rm - am)
        tot["tsv"] += g; tot["plain"] += b; tot["M"] += rm; tot["addM"] += am; tot["net"] += net
        if g or rm: f.write(f"{h}\t{r['author_date'][:10]}\t{g}\t{b}\t{rm}\t{am}\t{net}\t{r['subject'][:100]}\n")
print(dict(tot))
