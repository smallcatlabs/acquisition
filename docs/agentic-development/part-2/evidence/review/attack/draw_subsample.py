import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Draw a seeded sub-sample of 40 of the 100 items on classing_sheet_4c.md, before reading any.
Writes attack/subsample_items.txt and attack/subsample_sheet.md (those items' text only)."""
import random, re
S = os.path.join(EVIDENCE, "review")
random.seed(20261207)
items = sorted(random.sample(range(1, 101), 40))
open(f"{S}/attack/subsample_items.txt", "w").write("\n".join(f"{i:03d}" for i in items) + "\n")
text = open(f"{S}/classing_sheet_4c.md").read()
parts = re.split(r"(?m)^## Item (\d{3})\n", text)
blocks = {parts[i]: parts[i+1] for i in range(1, len(parts), 2)}
with open(f"{S}/attack/subsample_sheet.md", "w") as f:
    for i in items:
        f.write(f"## Item {i:03d}\n{blocks[f'{i:03d}']}\n")
print(len(items), items)
