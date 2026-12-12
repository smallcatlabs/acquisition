import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Seeded samples from asserts.tsv: 12 of the commits with net fewer assertion lines (weighted by net loss,
seed 99), and 5 of the commits that change >= 10 golden/fixture files (uniform, seed 100).
python3 -I asserts_sample.py > asserts_sample.txt"""
import csv, os, random
D = os.path.dirname(os.path.abspath(__file__))
rows = list(csv.DictReader(open(os.path.join(D, "asserts.tsv")), delimiter="\t"))
neg = [r for r in rows if int(r["net_all"]) < 0]
rng = random.Random(99)
pick = sorted(neg, key=lambda r: rng.random() ** (1.0 / -int(r["net_all"])), reverse=True)[:12]
print("ASSERT-LOSING (all, by net):"); [print(r["hash"], r["date"], r["net_all"], r["test_assert_add"], r["test_assert_rem"], r["src_assert_add"], r["src_assert_rem"], r["subject"]) for r in sorted(neg, key=lambda r: int(r["net_all"]))]
print("\nSAMPLE:"); [print(r["hash"]) for r in pick]
big = [r for r in rows if int(r["golden_files"]) >= 10]
rng2 = random.Random(100)
print("\nGOLDEN BULK (all):"); [print(r["hash"], r["date"], r["golden_files"], r["net_all"], r["subject"]) for r in big]
print("\nGOLDEN SAMPLE:"); [print(r["hash"]) for r in rng2.sample(big, 5)]
