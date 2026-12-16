#!/usr/bin/env python3
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""The case's "shrank about seven times" and "[words withheld]", in matched units.

Run: python3 -I ratios.py
Every figure is a constant with its source (session and UTC time, or file); none is re-measured here.
  hindsight first answer   <session> 2026-12-03  "roughly 10k production lines and about 12k test lines"
  lead's sum               <session> 2026-12-03  "[words withheld]"
  lead's file total        <session> 2026-12-04  7,207 prod in files that go; "[words withheld]"
  engine/shell reading     <session> 2026-12-04  5,600 prod deleted, 5,700 test deleted, 1,700-3,100 to write
  simpler daemon           audits/simpler-daemon-2026-12/README.md P3: predicted at least a third of 22,617;
                           goes 1,080 (a floor: "[words withheld]"); goes + may-stay 4,417
  Faber / store as door    case table: about 9,500 "the socket door" (file totals, the size of a part);
                           1,431 prod deleted by the store-as-door design, rewrites counted apart
"""
rows = [
    ("case's 'about seven times': 22,000 prod+test vs net prod midpoint", 22000, (2500 + 3900) / 2),
    ("hindsight, prod vs prod gross", 10000, 5600),
    ("hindsight, prod vs prod net (low/high)", 10000, 3900),
    ("", 10000, 2500),
    ("hindsight, prod+test vs prod+test gross", 22000, 5600 + 5700),
    ("hindsight, scope-matched: 10,000 less the kept queue (2,000) vs file total", 8000, 7207),
    ("simpler daemon, a third vs goes (floor)", 22617 / 3, 1080),
    ("simpler daemon, a third vs goes + may-stay (ceiling)", 22617 / 3, 4417),
    ("Faber, size of a part vs what one design deletes", 9500, 1431),
]
for name, a, b in rows:
    print(f"{name:78} {a:8.0f} / {b:6.0f} = {a / b:4.1f}")
