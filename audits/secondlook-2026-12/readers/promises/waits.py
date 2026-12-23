# judge each "Not doing" line of the read tree (926c75fcf); every line not named here is "not fired"
import subprocess,collections
raw=[l for l in subprocess.run(['python3','-I','tools/bothy.py','list'],cwd='.',capture_output=True,text=True).stdout.splitlines() if l.startswith('not ')]
J={
'fired':[("New work on `acq web`","`acq web` goes: #582, removed on local `main` at 31e5e2925","sure"),("Type-level sync-policy filters","the owner asked for such an exclusion on 12-22 (#635); that it is one the parent rule \"cannot express\" is my reading","likely"),("A gate check that counts the reviews","#483: a fourth review on 12-07 without the owner's word","likely")],
'overtaken':[("Item counts beside `acq web`","the page is removed (31e5e2925)","sure"),("A login or a logout driven from an `acq web`","the page is removed (31e5e2925)","sure")],
'refused for good':[(k,"","sure") for k in ("A second installation","A GUI-hosted daemon","Keeping GGG's text out","A failed retention prune","A byte budget on","A ledger file of closed","A realm word inside","An injected clock")],
'no event named':[("A web listener beyond","\"a design of its own\"","likely"),("An allowlist of GGG","\"a demonstrated need\"","likely"),("Typing GGG's text","\"a need or value is identified\"","likely"),("Replacing GGG's policy","waits on the line above it","likely")],
'cannot tell':[("A totals batch","500 ms empty-query load, last read on this yardstick 2026-10-20 (`search/M3-LEDGER.md`)","-"),("A shorter mock stash window","needs a reading of what sets the suite's wall time; I found none","-"),("A test-line budget","needs each shrunk crate's size against the size before; not measured here","-"),("The plan text's stale fold","goldens and transcripts not searched","-")],
}
seen={};out=[]
for st,rs in J.items():
    for k,why,c in rs:
        m=[l for l in raw if k in l]; assert len(m)==1,(k,len(m)); assert m[0] not in seen; seen[m[0]]=st
        out.append((st,m[0][19:].split('  [')[0].strip(),m[0].split('[')[-1].rstrip(']'),why,c))
n=collections.Counter(seen.values()); n['not fired']=len(raw)-len(seen)
print(f"| State | Lines |\n| --- | ---: |"); [print(f"| {k} | {v} |") for k,v in n.items()]; print(f"| **all** | {len(raw)} |\n")
print("| State | Line | Where | Evidence | Confidence |\n| --- | --- | --- | --- | --- |")
for o in out:
    if o[0]!='refused for good': print(f"| {o[0]} | {o[1][:110]} | {o[2]} | {o[3]} | {o[4]} |")
