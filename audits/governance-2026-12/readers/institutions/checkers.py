#!/usr/bin/env python3
"""What the checkers guard, by bytes at HEAD (checker + its breakers). python3 -I checkers.py"""
import os
G={"text about the work (docs-check, bothy, road, hooks, committer)":"docs-check.sh docs-check-breakers.sh bothy.py bothy-breakers.sh road.py githooks-breakers.sh committer-check.sh".split(),
"the code's shape (arch-check)":"arch-check.sh arch-check-breakers.sh".split(),"the gate itself":"gate.sh gate-breakers.sh".split(),"the trade tables":"trade-check.sh trade-check-breakers.sh".split()}
T={k:sum(os.path.getsize("tools/"+f) for f in v) for k,v in G.items()}
T["text about the work (docs-check, bothy, road, hooks, committer)"]+=sum(os.path.getsize(".githooks/"+f) for f in os.listdir(".githooks"))
s=sum(T.values()); [print(f"{v}\t{100*v/s:.0f}%\t{k}") for k,v in T.items()]; print(s)
