import subprocess,json,sys,time
acq=sys.argv[1]; realm=sys.argv[2]
out=open(f"items-{realm}.jsonl","w"); n=0; t=time.time()
cmd=[acq,"search","--json","--realm",realm,"--fields","item,icon","--limit","200"]
inp=None
while True:
    r=subprocess.run(cmd,input=inp,capture_output=True,text=True)
    if r.returncode: print(r.stdout[:500],r.stderr[:500]); break
    d=json.loads(r.stdout); v=d["view"]["rows"]
    for row in d["rows"]: out.write(json.dumps(row)+"\n"); n+=1
    nx=v.get("next")
    if not nx: break
    cmd=[acq,"search","--json","--request","-"]; inp=json.dumps(nx)
print(realm,n,round(time.time()-t,1),"s")
