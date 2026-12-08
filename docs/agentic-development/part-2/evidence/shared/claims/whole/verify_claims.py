#!/usr/bin/env python3
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Verify claims.jsonl against the frozen checkout: at each cited line, the first 60
characters of the quote (or the whole line, if shorter) must be on that line (whitespace-normalised), and the whole quote
must appear in the 10 lines from there (wrapped lines are joined by one space in the quote).
Also checks schema fields and kinds.  python3 -I verify_claims.py"""
import json, os, re
E=os.environ["ACQ_REPO"]
HERE=os.path.dirname(os.path.abspath(__file__))
KINDS={"measurement","diagnosis","recommendation","decision","prediction","not-built","open","dissent"}
TOPICS={"forgetting","unbuilt","delegation","review","delivery","human-face","method","product-design","other"}
WHO={"owner","session","reviewer","skeptic","unstated"}
norm=lambda s: re.sub(r"\s+"," ",s).strip()
rows=[json.loads(l) for l in open(os.path.join(HERE,"claims.jsonl"),encoding="utf-8")]
ok=0; bad=[]; ids=set()
for r in rows:
    problems=[]
    if r["id"] in ids: problems.append("dup id")
    ids.add(r["id"])
    if r["kind"] not in KINDS: problems.append("kind "+r["kind"])
    if r["who"] not in WHO: problems.append("who "+r["who"])
    if not set(r["topics"])<=TOPICS or not r["topics"]: problems.append("topics")
    if len(r["quote"])>500: problems.append("quote>500")
    path,line=r["source"].rsplit(":",1); line=int(line)
    L=open(os.path.join(E,path),encoding="utf-8").read().split("\n")
    here=norm(L[line-1]); q=norm(r["quote"])
    if not (q[:60] in here or q.startswith(here)): problems.append("first60 not at line")
    window=norm(" ".join(L[line-1:line+9]))
    if q not in window: problems.append("quote not in 10-line window")
    if problems: bad.append((r["id"],r["source"],problems))
    else: ok+=1
print("rows",len(rows),"pass",ok,"fail",len(bad),"rate %.1f%%"%(100*ok/len(rows)))
for b in bad[:40]: print(b)
