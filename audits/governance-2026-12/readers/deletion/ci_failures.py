"""Reads runs-<workflow>.json (gh run list --limit 1000) in the scratch folder, asks gh for the
jobs of each failed run, and tallies the failed steps. Usage: ci_failures.py <scratch>"""
import json,subprocess,sys,collections
S=sys.argv[1]; out=[]
for w in ["gate-linux.yml","gate-windows.yml","breakers.yml","weekly.yml"]:
    c=collections.Counter()
    for r in json.load(open(f"{S}/runs-{w}.json")):
        if r["conclusion"]!="failure": continue
        p=subprocess.run(["gh","run","view",str(r["databaseId"]),"--json","jobs"],capture_output=True,text=True)
        if p.returncode: out.append((w,r["createdAt"],r["headSha"][:9],"?",p.stderr[:80])); continue
        for j in json.loads(p.stdout)["jobs"]:
            if j["conclusion"]!="failure": continue
            st=[s["name"] for s in j["steps"] if s["conclusion"]=="failure"] or ["(no step)"]
            for s in st:
                c[(j["name"],s)]+=1; out.append((w,r["createdAt"],r["headSha"][:9],j["name"],s))
    print("==",w)
    for k,v in c.most_common(): print(v,*k,sep="\t")
open(f"{S}/ci-failures.tsv","w").write("\n".join("\t".join(x) for x in out))
