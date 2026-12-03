#!/usr/bin/env python3
"""Tile the repo's captured real-shaped item bodies into stash responses.

Input : search/pseudo-stats/data/bodies.json (8,028 item bodies captured from
        public trade listings; committed in the repo).
Output: <out>.jsonl, one line per GGG response as the store's ingest takes it:
        {"kind":"stashes"|"stash","id":..., "body":{...}}
Mods are converted from the trade site's object form to the stash API's plain
strings; each copy gets a fresh id and jittered numbers so copies differ.
"""
import json, random, re, sys, hashlib
src, out, n_items, per_tab = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
rng = random.Random(7)
d = json.load(open(src))
base = [it for v in d['searches'].values() for it in v]
MODKEYS = [k for k in {k for i in base for k in i} if k.endswith('Mods')]
num = re.compile(r'\d+(?:\.\d+)?')
def jitter(s, k):
    if k == 0: return s
    def f(m):
        t = m.group(0)
        if '.' in t: return t
        v = int(t)
        return str(max(1, v + rng.randint(-max(1, v // 5), max(1, v // 5))))
    return num.sub(f, s)
def conv(it, k, uid, x, y, tab_n):
    o = dict(it)
    o.pop('extended', None); o.pop('verified', None)
    for mk in MODKEYS:
        if mk in o:
            keep = []
            for m in o[mk]:
                if isinstance(m, dict) and 'description' in m:
                    text = jitter(m['description'], k)
                    fl = m.get('flags') or {}
                    if fl.get('crafted'):
                        o.setdefault('craftedMods', []).append(text)
                    elif fl.get('fractured'):
                        o.setdefault('fracturedMods', []).append(text)
                    else:
                        keep.append(text)
                elif isinstance(m, str):
                    keep.append(jitter(m, k))
                else:
                    keep.append(m)   # ultimatumMods / logbookMods keep GGG's object shape
            o[mk] = keep
    if 'hybrid' in o and isinstance(o['hybrid'], dict):
        h = dict(o['hybrid'])
        for mk in list(h):
            if mk.endswith('Mods'):
                h[mk] = [m['description'] if isinstance(m, dict) and 'description' in m else m for m in h[mk]]
        o['hybrid'] = h
    o['id'] = uid
    o['x'], o['y'] = x, y
    o['inventoryId'] = f'Stash{tab_n}'
    o['icon'] = 'https://web.poecdn.com/gen/image/' + uid[:40] + '/item.png'
    return o
tabs, lines, made, tab_n = [], [], 0, 0
while made < n_items:
    tab_n += 1
    tid = hashlib.sha256(f'tab{tab_n}'.encode()).hexdigest()[:10]
    items = []
    for j in range(min(per_tab, n_items - made)):
        k, i = divmod(made, len(base))
        uid = hashlib.sha256(f'item{made}'.encode()).hexdigest()
        items.append(conv(base[i], k, uid, j % 24, j // 24, tab_n))
        made += 1
    tabs.append({'id': tid, 'name': f'Tab {tab_n}', 'type': 'QuadStash', 'index': tab_n - 1,
                 'metadata': {'colour': '7c5436', 'items': len(items)}})
    lines.append({'kind': 'stash', 'id': tid,
                  'body': {'stash': {**tabs[-1], 'items': items}}})
with open(out, 'w') as f:
    f.write(json.dumps({'kind': 'stashes', 'body': {'stashes': tabs}}, separators=(',', ':')) + '\n')
    for l in lines:
        f.write(json.dumps(l, separators=(',', ':')) + '\n')
print(f'{made} items in {tab_n} tabs -> {out}')
