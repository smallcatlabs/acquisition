# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Breaker: draw a seeded half (130) of the 260-ask reading file for blind re-classing.
Seed 9157. Reads ../asks_sample_read.txt only (never the sheet). Writes half_read.txt.
Run: python3 -I draw_half.py  (from this folder)"""
import random, re, os
here = os.path.dirname(os.path.abspath(__file__))
txt = open(os.path.join(here, "..", "asks_sample_read.txt")).read()
blocks = [b.strip() for b in re.split(r"\n(?=A\d{3} 2026-)", "\n"+txt) if b.strip()]
assert len(blocks) == 260, len(blocks)
rng = random.Random(9157)
pick = sorted(rng.sample(range(260), 130))
with open(os.path.join(here, "half_read.txt"), "w") as f:
    for i in pick:
        f.write(blocks[i] + "\n\n")
open(os.path.join(here, "half_ids.txt"), "w").write("\n".join(blocks[i].split()[0] for i in pick) + "\n")
print(len(pick))
