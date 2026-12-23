"""Prints the failed breaker cases of each red run that ci_failures.py listed. Usage: breaker_reds.py <scratch>
Read of 2026-12-22: 12 commits. 8756bbd91 36cc41a69 29c7574af bd6fecccd 91367c287 3298022af: an anchor line moved (#403).
b5f1be220: a line number, the same anchor and a third case that did not apply. 10d15f627 64e49ab84: the mutants list was emptied.
8bcb01fe8 ce5a8f315: rusqlite's bump; the check still refused, for another reason than the case expects.
fe8a635ba: windows-sys's bump split a feature graph; the features step was red in the same run."""
import json,subprocess,re,sys
S=sys.argv[1]
for l in open(S+"/ci-failures.tsv"):
    w,t,h,j,s=l.rstrip("\n").split("\t")
    if "breakers" not in s: continue
    r=[x for x in json.load(open(f"{S}/runs-{w}.json")) if x["createdAt"]==t and x["headSha"].startswith(h)][0]
    o=subprocess.run(["gh","run","view",str(r["databaseId"]),"--log-failed"],capture_output=True,text=True).stdout.split("\n")
    print(t[:10],h,s)
    for x in o:
        x=re.sub(r"^.*?Z ","",x)
        if re.search(r"^FAIL|anchor not found",x): print("    ",x[:230])
