import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Agreement among the four readers of the 4c sheet: the investigator (my_pass_4c.tsv), the
breaker (attack/breaker_marks_4c.tsv, 40 seeded items, classed blind), sonnet and codex
(classers/). Exact class, and the coarse split USER (GGG, DATA, CONV, AGENT) vs NOT (BUILDER,
RECORD, NOBODY). Cohen's kappa on each pair's shared items. Then the P2 claim per reader."""
import csv, collections, itertools
R = os.path.join(EVIDENCE, "review")
def load(p):
    return {r["item"]: r for r in csv.DictReader(open(p), delimiter="\t")}
readers = {"inv": load(f"{R}/my_pass_4c.tsv"), "brk": load(f"{R}/attack/breaker_marks_4c.tsv"),
           "sonnet": load(f"{R}/classers/sonnet.tsv"), "codex": load(f"{R}/classers/codex.tsv")}
key = load(f"{R}/classing_key_4c.tsv")
USER = {"GGG", "DATA", "CONV", "AGENT"}
def cls(r): return r["class"].strip().upper()
def coarse(r): return "USER" if cls(r) in USER else "NOT"
def kappa(a, b):
    n = len(a); po = sum(x == y for x, y in zip(a, b)) / n
    ca, cb = collections.Counter(a), collections.Counter(b)
    pe = sum(ca[k] * cb[k] for k in set(ca) | set(cb)) / n / n
    return po, (po - pe) / (1 - pe) if pe < 1 else float("nan")
print("pairwise, on shared items")
for x, y in itertools.combinations(readers, 2):
    items = sorted(set(readers[x]) & set(readers[y]))
    po, k = kappa([cls(readers[x][i]) for i in items], [cls(readers[y][i]) for i in items])
    pc, kc = kappa([coarse(readers[x][i]) for i in items], [coarse(readers[y][i]) for i in items])
    print(f"  {x:6} vs {y:6} n={len(items):3}  exact {po:.0%} k={k:.2f}   user/not {pc:.0%} k={kc:.2f}")
sub = sorted(readers["brk"])
print("\non the breaker's 40 items: classes per reader")
for name, r in readers.items():
    c = collections.Counter(cls(r[i]) for i in sub)
    print(f"  {name:6}", dict(sorted(c.items())), " USER", sum(coarse(r[i]) == "USER" for i in sub))
print("\nP2 items: BUILDER and NOT-user per reader (all items the reader classed)")
for name, r in readers.items():
    p2 = [i for i in r if key[i]["reviewer_priority"] == "P2"]
    b = sum(cls(r[i]) == "BUILDER" for i in p2); nu = sum(coarse(r[i]) == "NOT" for i in p2)
    print(f"  {name:6} P2 n={len(p2):3} BUILDER {b} ({b/len(p2):.0%})  NOT-user {nu} ({nu/len(p2):.0%})")
p2s = [i for i in sub if key[i]["reviewer_priority"] == "P2"]
print(f"\n  on the breaker's P2 items (n={len(p2s)}):")
for name, r in readers.items():
    print(f"   {name:6} BUILDER {sum(cls(r[i])=='BUILDER' for i in p2s)}  NOT {sum(coarse(r[i])=='NOT' for i in p2s)}")
print("\nitems where the breaker's coarse split differs from the investigator's")
for i in sub:
    if coarse(readers["brk"][i]) != coarse(readers["inv"][i]) or cls(readers["brk"][i]) != cls(readers["inv"][i]):
        print("  ", i, "brk", cls(readers["brk"][i]), "inv", cls(readers["inv"][i]), "sonnet", cls(readers["sonnet"][i]), "codex", cls(readers["codex"][i]), "|", readers["inv"][i]["reason"][:110])
print("\nlikely, user-class items, per reader on the breaker's 40")
for name, r in readers.items():
    print(f"  {name:6} USER&LIKELY {sum(coarse(r[i])=='USER' and r[i]['likely'].strip().upper()=='LIKELY' for i in sub)}")
