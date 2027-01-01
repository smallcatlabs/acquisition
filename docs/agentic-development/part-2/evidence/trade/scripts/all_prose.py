import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""All prose channels per ISO week, against product+test lines changed: tree prose (briefs, reviews, rulings, entry,
road, records; bytes, weekly_bytes.tsv net), commit-message bytes (msglen.py's rule), issue body bytes of issues
created that week (issues.tsv body_bytes) and issue comment bytes (raw/r_comments.json, by created_at week).
python3 -I all_prose.py -> all_prose.tsv. Flaws: net bytes for the tree, gross for messages and issues; comment
bytes include the owner's own and bots'; a week's product lines from commits.tsv (author week)."""
import csv, json, datetime as dt, subprocess
S = WORK; E = os.environ["ACQ_REPO"]
def wk(s):
    t = dt.datetime.fromisoformat(s.replace("Z", "+00:00")); y, w, _ = t.isocalendar(); return f"{y}-W{w:02d}"
tree = {r["iso_week"]: sum(int(r["netbytes_" + c]) for c in ("briefs", "reviews", "rulings", "entry", "road", "records")) for r in csv.DictReader(open(SHARED + "/git/weekly_bytes.tsv"), delimiter="\t")}
prod = {}
for r in csv.DictReader(open(SHARED + "/git/commits.tsv"), delimiter="\t"):
    prod[r["iso_week"]] = prod.get(r["iso_week"], 0) + sum(int(r[k + "_" + c] or 0) for k in ("add", "rem") for c in ("product", "tests"))
raw = subprocess.run(["git", "-C", E, "log", "--format=%x00%aI%x01%B", "10c40dc2..2db7dc95"], capture_output=True, text=True).stdout
msg = {}
for ch in raw.split("\x00")[1:]:
    d, b = ch.split("\x01", 1); msg[wk(d)] = msg.get(wk(d), 0) + len(b.encode())
iss = {}
for r in csv.DictReader(open(SHARED + "/github/issues.tsv"), delimiter="\t"):
    if r["created_at"] >= "2026-10-27": iss[wk(r["created_at"])] = iss.get(wk(r["created_at"]), 0) + int(r["body_bytes"] or 0)
com = {}
for c in [x for page in json.load(open(SHARED + "/github/raw/r_comments.json")) for x in (page if isinstance(page, list) else [page])]:
    if c.get("created_at", "") >= "2026-10-27": com[wk(c["created_at"])] = com.get(wk(c["created_at"]), 0) + len((c.get("body") or "").encode())
out = open(EVIDENCE + "/trade/all_prose.tsv", "w")
out.write("week\tproduct_test_lines\ttree_prose_net_kB\tcommit_msg_kB\tissue_body_kB\tissue_comment_kB\ttotal_kB\ttree_B_per_line\tall_B_per_line\n")
for w in sorted(prod):
    if w < "2026-W44": continue
    t = [tree.get(w, 0), msg.get(w, 0), iss.get(w, 0), com.get(w, 0)]; p = prod[w]
    out.write("\t".join(map(str, [w, p] + [round(x / 1000) for x in t] + [round(sum(t) / 1000), round(t[0] / p, 1), round(sum(t) / p, 1)])) + "\n")
out.close(); print(open(EVIDENCE + "/trade/all_prose.tsv").read())
