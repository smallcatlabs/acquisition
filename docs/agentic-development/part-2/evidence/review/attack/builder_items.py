import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Write the text of every item that at least two of the three full readers (investigator, sonnet,
codex) classed BUILDER, for a sub-classing of what the faulty test, check or tool protects."""
import csv, re
R = os.path.join(EVIDENCE, "review")
def load(p): return {r["item"]: r for r in csv.DictReader(open(p), delimiter="\t")}
rs = [load(f"{R}/my_pass_4c.tsv"), load(f"{R}/classers/sonnet.tsv"), load(f"{R}/classers/codex.tsv")]
key = load(f"{R}/classing_key_4c.tsv")
items = [i for i in sorted(rs[0]) if sum(r[i]["class"].strip().upper() == "BUILDER" for r in rs) >= 2]
text = open(f"{R}/classing_sheet_4c.md").read()
parts = re.split(r"(?m)^## Item (\d{3})\n", text)
blocks = {parts[i]: parts[i+1] for i in range(1, len(parts), 2)}
with open(f"{R}/attack/builder_items.md", "w") as f:
    for i in items:
        b = blocks[i].split("*Class:*")[0]
        b = re.sub(r"\*The work under review \(its commit's subject line\):\* ", "WORK: ", b)
        f.write(f"## {i} [{key[i]['reviewer_priority']}]\n{b.strip()}\n\n")
print(len(items))
