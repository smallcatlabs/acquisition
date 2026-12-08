#!/usr/bin/env python3
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Build claims.jsonl from the entry modules e*.py (this folder).
Each entry gives a file and a verbatim fragment; this script finds the line,
builds the quote from that line onward, and writes the JSONL. Run: python3 -I build_claims.py
"""
import importlib.util, glob, json, os, re, sys
E_ROOT = os.environ["ACQ_REPO"]
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "claims.jsonl")

def rec_of(path):
    m = [("audits/whole-review-2026-11/","whole-review-2026-11"),
         ("audits/assessment-6-5/","assessment-6-5"),
         ("audits/semantic-model-2026-11/","semantic-model-2026-11"),
         ("audits/answer-facts-2026-11/","answer-facts-2026-11"),
         ("audits/league-2026-11/","league-2026-11"),
         ("audits/readiness-2026-10/","readiness-2026-10"),
         ("roadmap/LANGUAGE-RETROSPECTIVE","language-retrospective-2026-11-09"),
         ("roadmap/TEST-SHAPE","test-shape-2026-10-29"),
         ("roadmap/TIME-SEAM","time-seam-2026-10-24")]
    for p,r in m:
        if path.startswith(p): return r
    raise SystemExit("no record for "+path)

DATES = {"whole-review-2026-11":"2026-11-25","assessment-6-5":"2026-11-20","semantic-model-2026-11":"2026-11-09",
 "answer-facts-2026-11":"2026-11-04","league-2026-11":"2026-11-01","readiness-2026-10":"2026-10-27",
 "language-retrospective-2026-11-09":"2026-11-09","test-shape-2026-10-29":"2026-10-29","time-seam-2026-10-24":"2026-10-24"}
def date_of(path, rec):
    if rec=="whole-review-2026-11":
        b=path.split("whole-review-2026-11/")[1]
        if b in ("README.md","BRIEF.md","INVESTIGATOR.md") or b.startswith("reports/"): return "2026-11-24"
    return DATES[rec]

CMD = re.compile(r"^(git |grep |select |cat |acq |EXPLORE_DEPTH|/usr/bin|python|gh |ls |wc |cargo |<scratch>|tools/)")
cache={}
def lines(path):
    if path not in cache:
        cache[path]=open(os.path.join(E_ROOT,path),encoding="utf-8").read().split("\n")
    return cache[path]

def make_quote(path, i):
    L=lines(path); first=L[i]
    if first.lstrip().startswith("|"): return first.strip()[:500]
    parts=[first.strip()]; j=i
    while len(" ".join(parts))<400 and not re.search(r"[.?!:]\s*(\*\*)?$", parts[-1]) and j+1<len(L):
        nxt=L[j+1]
        if not nxt.strip() or re.match(r"^\s*([-*] |\d+\. |#|\|)", nxt): break
        j+=1; parts.append(nxt.strip())
    return " ".join(parts)[:500]

def load(): 
    ents=[]
    for f in sorted(glob.glob(os.path.join(HERE,"e[0-9]*.py"))):
        spec=importlib.util.spec_from_file_location(os.path.basename(f)[:-3],f)
        m=importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
        for t in m.E: ents.append((os.path.basename(f),t))
    return ents

def main():
    ents=load(); counters={}; out=[]; problems=[]
    for fn,t in ents:
        t=list(t)
        if not (t[0].startswith("audits/") or t[0].startswith("roadmap/")): t=t[1:]  # leading record name
        path,frag,kind,plain,who,topics=t[:6]
        topics=list(dict.fromkeys("other" if x=="open" else x for x in topics))
        extra=t[6:]
        check=extra[0] if len(extra)>0 else ""
        command=extra[1] if len(extra)>1 else ""
        syn=extra[2] if len(extra)>2 else True
        if check and CMD.match(check) and kind in ("measurement","diagnosis","open"):
            command=command or check; check=""
        if kind not in ("recommendation","decision","prediction","not-built"): 
            if check and not command and CMD.match(check): command=check
        if "/next/reports/" in path:
            syn = any(k in frag for k in ("## 1. History: 40 of the 96","Before review, the goldens caught none","So about 2 of the 15","- **Seed counts.** 23 named","come to about 20,000 lines"))
        L=lines(path)
        hits=[i for i,l in enumerate(L) if frag in l]
        if not hits:
            problems.append(("NOTFOUND",fn,path,frag)); continue
        if len(hits)>1: problems.append(("MULTI %s"%[h+1 for h in hits],fn,path,frag))
        i=hits[0]
        rec=rec_of(path)
        counters[rec]=counters.get(rec,0)+1
        out.append({"id":"%s/%03d"%(rec,counters[rec]),"source":"%s:%d"%(path,i+1),"record":rec,
          "record_date":date_of(path,rec),"kind":kind,"quote":make_quote(path,i),"plain":plain,
          "command":command,"who":who,"topics":topics,"check":check,"in_synthesis":bool(syn)})
    for p in problems: print(*p)
    if "--write" in sys.argv or not problems:
        with open(OUT,"w",encoding="utf-8") as f:
            for o in out: f.write(json.dumps(o,ensure_ascii=False)+"\n")
        print("wrote",len(out))
main()
