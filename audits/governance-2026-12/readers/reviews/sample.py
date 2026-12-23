#!/usr/bin/env python3
"""Stratified sample: per ISO week of author date, 2 brief reviews, 2 first build reviews, 2 fix-round reviews
(or as many as exist), random.seed(20261222). -> sample.tsv"""
import csv,random,datetime,os,collections
here=os.path.dirname(os.path.abspath(__file__)); random.seed(20261222)
R=[r for r in csv.DictReader(open(here+"/reviews.tsv"),delimiter="\t") if r["prompt"]=="0" and r["kind"]!="odd"]
B=collections.defaultdict(list)
for r in R:
    w=datetime.date.fromisoformat(r["added"][:10]).strftime("%G-W%V")
    B[w,("brief" if r["kind"]=="brief" else "fix" if r["fix"]=="1" else "build")].append(r)
w=csv.writer(open(here+"/sample.tsv","w"),delimiter="\t",lineterminator="\n"); w.writerow("week stratum pool file commit bytes".split())
for k in sorted(B):
    for r in random.sample(B[k],min(2,len(B[k]))): w.writerow([*k,len(B[k]),r["file"],r["commit"],r["bytes"]])
