exec(open(__file__.replace('bybin','split')).read())
ks=list(runs); print(' '*34+' '.join(f'{k:>18s}' for k in ks))
bins=collections.Counter()
for r in runs.values():
    for (b,_),t in r.items(): bins[b]=max(bins[b],t)
tot=lambda r,b:sum(t for (x,_),t in r.items() if b is None or x==b)
for b in [None]+sorted({b for r in runs.values() for b,_ in r},key=lambda b:-max(tot(r,b) for r in runs.values()))[:14]:
    print(f"{b or 'ALL':34s}"+' '.join(f'{tot(r,b):18.0f}' for r in runs.values()))
for pick in sys.argv[2:]:
    k=[k for r in runs.values() for k in r if pick in k[1]][0]; print(f"{pick[:34]:34s}"+' '.join(f'{r.get(k,-1):18.2f}' for r in runs.values()))
