#!/usr/bin/env python3
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Seeded draw of 6 of the 17 numbered attack findings (A1.1-A1.9, A2.1-A2.8) for a blind re-class.
Run: python3 -I draw_2e.py   (seed 20261207; prints ids only, so the investigator's marks are not read)"""
import random
ids = [f"A1.{i}" for i in range(1, 10)] + [f"A2.{i}" for i in range(1, 9)]
random.seed(20261207)
print(*sorted(random.sample(ids, 6)))
