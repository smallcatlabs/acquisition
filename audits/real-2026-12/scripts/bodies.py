import json,collections as C,sqlite3,os
import glob
c=sqlite3.connect('file:'+[f for f in glob.glob(os.environ['ACQ_STORE_DIR']+'/ggg/*.db') if 'daemon' not in f and 'annotations' not in f][0]+'?mode=ro',uri=True)
bodies={r[0]:json.loads(r[1]) for r in c.execute('select id,json from items')}
def paths(v,p=""):
    if isinstance(v,dict):
        for k,x in v.items(): yield from paths(x,p+"."+k)
    elif isinstance(v,list):
        for x in v: yield from paths(x,p+"[]")
        if not v: yield p+"[]empty"
    else: yield p+":"+type(v).__name__
for realm in("pc","poe2"):
    I=[json.loads(l) for l in open(f"items-{realm}.jsonl")]
    top=C.Counter(); 
    for i in I: top.update(i.keys())
    print("=====",realm,dict(top))
    lk=C.Counter(); src=C.Counter(); untr=C.Counter(); flags=C.Counter()
    for i in I:
        flags.update(i["item"]["flags"])
        for l in i.get("lines",[]):
            lk.update(l.keys()); src[l.get("source"),l.get("kind")]+=1
    print("flags",flags); print("linekeys",lk); print("src",src)
    P=C.Counter(); 
    for i in I:
        P.update(set(paths(bodies[i["id"]])))
    pat=[p for p in P if any(w in p for w in("eiled","flags","image","orge","reach","theme","squire","null","incubated","Mods"))]
    for p in sorted(pat): print("   ",P[p],p)
    json.dump(P,open(f"paths-{realm}.json","w"))
