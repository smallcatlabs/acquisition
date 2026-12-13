"""Vocabulary growth of displayed strings over the synthetic world's 8,028 bodies.
Usage: git -C <repo> cat-file blob 7c87... | python3 -I vocab.py   (or pass a path)
Template = deriver approximation: numbers (\\d+(?:\\.\\d+)?, sign kept outside) -> '#'."""
import json, math, random, re, sys
SEED = 7
data = json.load(open(sys.argv[1]) if len(sys.argv) > 1 else sys.stdin)
bodies = [b for name in data["searches"] for b in data["searches"][name]]
random.Random(SEED).shuffle(bodies)
NUM = re.compile(r"\d+(?:\.\d+)?")
ROLES = ["mod line text", "mod line template", "name rare(2)", "name unique(3)", "name other",
         "typeLine", "baseType", "icon", "property names", "property values", "id"]
def mods_of(o):
    for k, v in o.items():
        if k.endswith("Mods") and isinstance(v, list):
            for m in v:
                if isinstance(m, dict):
                    if isinstance(m.get("description"), str): yield m["description"]
                elif isinstance(m, str): yield m
    h = o.get("hybrid")
    if isinstance(h, dict):
        yield from mods_of(h)
def strings(o):
    out = {r: [] for r in ROLES}
    for t in mods_of(o):
        out["mod line text"].append(t); out["mod line template"].append(NUM.sub("#", t))
    n = o.get("name")
    if n:
        f = o.get("frameType")
        out["name rare(2)" if f == 2 else "name unique(3)" if f == 3 else "name other"].append(n)
    for k in ("typeLine", "baseType", "icon", "id"):
        if isinstance(o.get(k), str) and o[k]: out[k].append(o[k])
    for k in ("properties", "requirements", "additionalProperties"):
        for p in o.get(k) or []:
            if isinstance(p, dict):
                if isinstance(p.get("name"), str) and p["name"]: out["property names"].append(p["name"])
                for v in p.get("values") or []:
                    if isinstance(v, list) and v and isinstance(v[0], str): out["property values"].append(v[0])
    return out
N = len(bodies); CK = [c for c in (500, 1000, 2000, 4000, 8028) if c <= N] or [N]
if N not in CK: CK.append(N)
seen = {r: {} for r in ROLES}; occ = dict.fromkeys(ROLES, 0); byt = dict.fromkeys(ROLES, 0)
dby = dict.fromkeys(ROLES, 0); curve = {r: [] for r in ROLES}; nmods = 0
for i, b in enumerate(bodies, 1):
    s = strings(b); nmods += len(s["mod line text"])
    for r, L in s.items():
        for t in L:
            occ[r] += 1; byt[r] += len(t.encode())
            if t not in seen[r]: seen[r][t] = 0; dby[r] += len(t.encode())
            seen[r][t] += 1
    if i in CK:
        for r in ROLES: curve[r].append(len(seen[r]))
print(f"items {N}; checkpoints {CK}; mean mod lines/item {nmods/N:.2f}")
print(f"{'role':20}{'occ':>8}{'bytes':>10}{'distinct':>9}{'dbytes':>9}{'repeat%':>8}  distinct@checkpoints")
for r in ROLES:
    d = len(seen[r]); rep = 100 * (occ[r] - d) / occ[r] if occ[r] else 0
    print(f"{r:20}{occ[r]:>8}{byt[r]:>10}{d:>9}{dby[r]:>9}{rep:>8.1f}  {curve[r]}")
def fit(ys):
    xs = [math.log(c) for c in CK]; ly = [math.log(y) for y in ys]; n = len(xs)
    mx, my = sum(xs)/n, sum(ly)/n
    b = sum((x-mx)*(y-my) for x, y in zip(xs, ly)) / sum((x-mx)**2 for x in xs)
    return math.exp(my - b*mx), b
for r in ROLES:
    if curve[r][-1] > 1:
        K, b = fit(curve[r]); once = sum(1 for c in seen[r].values() if c == 1)
        tag = "  <-- templates" if r == "mod line template" else ""
        print(f"fit {r:20} K={K:.2f} beta={b:.3f} seen-once={once} ({100*once/len(seen[r]):.1f}% of distinct){tag}")
tot = sum(byt.values())
print(f"mean string bytes/item {tot/N:.0f}")
for r in ROLES:
    print(f"  share of bytes {r:20}{100*byt[r]/tot:6.1f}%  ({byt[r]/N:.0f} B/item)")
print("note: mod text and template bytes overlap (same lines); share is of the sum of all roles")
print("raw bodies with id:", sum(1 for b in bodies if "id" in b), "; with icon:", sum(1 for b in bodies if "icon" in b))
print("distinct whole bodies:", len({json.dumps(b, sort_keys=True) for b in bodies}))
