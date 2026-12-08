# An independent check of the bucket fit: no code shared with the porter's fit.
import sys, csv, math, bisect
path, policy, widx, period, bucket = sys.argv[1], sys.argv[2], int(sys.argv[3]), float(sys.argv[4]), float(sys.argv[5])
rows, seen = [], set()
for r in csv.DictReader(open(path), delimiter='\t'):
    if r['policy'] != policy or r['method'] == 'HEAD' and not r['hits']: continue
    lo, hi = float(r['lo']), float(r['hi'])
    if r['has_start'] == '0': lo = hi - 0.3
    key = (r['method'], r['lo'], r['hi'], r['hits'])
    if key in seen: continue
    seen.add(key)
    hits = int(r['hits'].split(',')[widx]) if r['hits'] else None
    rows.append((hi, lo, r['method'] != 'HEAD', hits))
rows.sort()
his = [x[0] for x in rows]
def alive(reading, ai, ar):
    if reading == 'sliding': return ar - ai < period
    if reading == 'floor':   return ar < math.floor(ai / bucket) * bucket + period
    if reading == 'up':      return ar < math.ceil(ai / bucket) * bucket + period
for reading in ('floor', 'sliding', 'up'):
    below = above = ok = 0
    for k, (hi, lo, counted, hits) in enumerate(rows):
        if hits is None: continue
        mn = mx = 1 if counted else 0
        j = bisect.bisect_left(his, lo - period - bucket - 1)
        for hi2, lo2, counted2, _ in rows[j:k]:
            if not counted2: continue
            # every corner of the two arrival intervals; alive() is monotone in each
            c = [alive(reading, a, b) for a in (lo2, hi2) for b in (lo, hi) if a <= b]
            if not c: c = [alive(reading, lo2, hi)]
            mn += all(c); mx += any(c)
        if hits < mn: below += 1
        elif hits > mx: above += 1
        else: ok += 1
    print(f"{policy} window {widx} ({period:.0f}s, bucket {bucket:.0f}s) {reading:8s}: explained {ok:6d}  below {below:5d}  above {above:5d}")
