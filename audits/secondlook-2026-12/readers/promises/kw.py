import re,sys
P=re.compile(sys.argv[1],re.I); w=int(sys.argv[2])
for f in sys.argv[3:]:
    for i,l in enumerate(open(f,errors='replace'),1):
        last=-1
        for m in P.finditer(l):
            if m.start()<last: continue
            last=m.end()+w
            print(f"{f}:{i}: ..{l[max(0,m.start()-w):m.end()+w].strip()}..")
