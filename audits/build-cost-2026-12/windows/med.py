exec(open(__file__.replace('med','split')).read())
import statistics as s
bins=sorted({b for r in runs.values() for b,_ in r})
def m(v,b): return s.median(sum(t for (x,_),t in r.items() if b in(None,x)) for k,r in runs.items() if k.endswith(':'+v))
for b in sorted([None]+bins,key=lambda b:m('temp',b)-m('today',b))[:16]: print(f"{b or 'ALL':36s}{m('today',b):8.0f}{m('temp',b):8.0f}")
