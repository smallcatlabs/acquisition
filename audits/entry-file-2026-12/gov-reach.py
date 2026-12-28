# How many source files would be shown each of the 18 if it moved to the area named: whole (cited) or as a headline (its area).
import sys,importlib.util,glob
sys.dont_write_bytecode=True
sp=importlib.util.spec_from_file_location("b","tools/bothy.py"); b=importlib.util.module_from_spec(sp); sp.loader.exec_module(b)
reg=b.Registry("."); 
to=dict(C1="daemon",C2="daemon",C4="daemon",C14="network",C15="daemon",C12="frontends",C46="frontends",C34="store",C35="store",C48="store",C47="store",C38="plans",C79="trade",C110="process",C120="pricing",C122="process",C153="process",C154="process")
fs=[f for f in glob.glob("crates/*/src/**/*.rs",recursive=True)]; print("files",len(fs))
A={f:reg.area_of_path(f) for f in fs}; K={f:reg.cited_by(f) for f in fs}
for i,a in to.items(): print(i,a,"cited whole",sum(i in K[f] for f in fs),"headline",sum(a in A[f] and i not in K[f] for f in fs),"neither",sum(a not in A[f] and i not in K[f] for f in fs))
n=len(reg.order); print("cross",sum(d["area"]=="cross-cutting" for d in reg.decisions.values()))
import collections; print(collections.Counter("nothing yet" if "nothing yet" in d["body"].partition("*Pinned:*")[2] else "named" for d in reg.decisions.values()))
print("cross nothing yet",[i for i in reg.order if reg.decisions[i]["area"]=="cross-cutting" and "nothing yet" in reg.decisions[i]["body"].partition("*Pinned:*")[2]])
print("process",[(i,"nothing yet" in reg.decisions[i]["body"].partition("*Pinned:*")[2]) for i in reg.order if reg.decisions[i]["area"]=="process"])
