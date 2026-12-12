import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Build the blind classing sheet for 4c from sample_4c.tsv: each finding's whole text, the
subject line of the commit it reviewed (what the work was), and the classes. No marks, no
reviewer priority (the classers compare with it afterwards), no step names beyond the commit subject."""
import csv, subprocess, sys
sys.path.insert(0, os.path.join(EVIDENCE, "review/scripts"))
from fulltext import full, E
import re
S = os.path.join(EVIDENCE, "review")
rows = list(csv.DictReader(open(f"{S}/sample_4c.tsv"), delimiter="\t"))
def subj(h):
    r = subprocess.run(["git", "-C", E, "show", "-s", "--format=%s", h], capture_output=True, text=True)
    return r.stdout.strip() or "(commit no longer in history)"
HEAD = open(f"{S}/sheet_header.md").read()
out = [HEAD]
key = ["item\tfid\treviewer_priority"]
for i, r in enumerate(rows, 1):
    t = full(r["fid"], r["review_path"])
    t = re.sub(r"\*\*\[?P[0-3]\]?[^*]{0,40}?\*\*", "**[mark removed]**", t, count=1)
    t = re.sub(r"\bP[0-3]\b", "P?", t)
    t = re.sub(r"\]\((/Users|/home)[^)]*\)", "]", t)
    out.append(f"## Item {i:03d}\n\n*The work under review (its commit's subject line):* {subj(r['named_commit'])}\n\n*Round:* {'first review of this piece of work' if r['round']=='1' else 'a later review, after a fix'}\n\n*The finding:*\n\n{t}\n\n*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______\n")
    key.append(f"{i:03d}\t{r['fid']}\t{r['priority']}")
open(f"{S}/classing_sheet_4c.md", "w").write("\n".join(out))
open(f"{S}/classing_key_4c.tsv", "w").write("\n".join(key) + "\n")
