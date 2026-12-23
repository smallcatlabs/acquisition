import json,subprocess,sys,time
acq,realm,f=sys.argv[1:4]; seen=set(); ts=[]
for n,w,cnt,says,told,q,ref in json.load(open(f)):
    if not q or q in seen: continue
    seen.add(q); t=time.time()
    r=subprocess.run([acq,"search","--json","--realm",realm," "+q,"--limit","1"],capture_output=True,text=True); ts.append(time.time()-t)
    d=json.loads(r.stdout); 
    if "total" not in d: print("ERR",q,r.stdout[:200]); continue
    u=d["total"]["undecided"]["count"]
    if u or realm=="poe2" and "min" in n: print(q,"| matched",d["total"]["matched"],"und",u,json.dumps([(x.get("unread") or x.get("says") or x) for x in d["total"]["undecided_reasons"]])[:260],[(t.get("lacked"),t.get("failed")) for t in d["terms"]] if realm=="poe2" else "")
print(len(seen),"queries; median s",sorted(ts)[len(ts)//2],"max",max(ts))
