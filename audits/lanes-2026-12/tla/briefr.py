"""briefr.py <trace>: a Rev.tla trace one line per step. Closures:
scope:kind/len/rem, +T trial out, +A armed, +O outstanding on disk."""
import re, sys
txt = open(sys.argv[1]).read()
m = re.search(r'Error: (Invariant \w+ is violated|Temporal properties were violated|Action property \w+ is violated)', txt)
print(m.group(0) if m else '(no error header)')
def rec(body):
    return dict(re.findall(r'(\w+) \|-> ("[^"]*"|\w+)', body))
def cls(v):
    out = []
    for sc, body in re.findall(r'(\w+) \|-> \[([^\[\]]*)\]', v):
        d = rec(body)
        if d.get('on') == 'TRUE':
            out.append(f"{sc}:{d['kind'].strip(chr(34))}/{d['len']}/{d['rem']}" + ('+T' if d.get('trial') == 'TRUE' else '') + ('+A' if d.get('armed') == 'TRUE' else '') + ('+O' if d.get('out') == 'TRUE' else ''))
    return '{' + ' '.join(out) + '}' if out else '{-}'
def reqs(v):
    out = []
    for sc, body in re.findall(r'(\w+) \|-> \[([^\[\]]*(?:\{[^}]*\}[^\[\]]*)*)\]', v):
        d = rec(body)
        if 'job' in d:
            out.append(f"{sc}:{'HEAD' if d.get('head')=='TRUE' else d['job'].strip(chr(34))}@{d.get('age')}{'(srv answered)' if d.get('sa')=='TRUE' else ''}")
    return '{' + ', '.join(out) + '}'
def stale(v):
    return '{' + ', '.join(f"{rec(b).get('lane','?').strip(chr(34))}:{'HEAD' if rec(b).get('head')=='TRUE' else rec(b).get('job','?').strip(chr(34))}@{rec(b).get('age')}" for b in re.findall(r'\[([^\[\]]*(?:\{[^}]*\}[^\[\]]*)*)\]', v)) + '}'
def jobs(v):
    return ' '.join(f"{j}:{st}/{r}" for j, st, r in re.findall(r'(\w+) \|-> \[st \|-> "(\w+)", retries \|-> (\d+)\]', v))
prev = {}
SKIP = {'ev', 'epoch', 'pendBlock', 'opened'}
for b in re.split(r'\n(?=\d+: <|State \d+:)', txt):
    h = re.match(r'(\d+): <', b) or re.match(r'State (\d+):', b)
    if not h: continue
    cur = {vm.group(1): ' '.join(vm.group(2).split()) for vm in re.finditer(r'^/\\ (\w+) = (.*?)(?=\n/\\ |\n\n|\Z)', b, re.S | re.M)}
    evs = cur.get('ev', '?').replace('<<', '').replace('>>', '').replace('"', '')
    parts = []
    for k, v in cur.items():
        if k in SKIP or prev.get(k) == v or (not prev and k not in ('mjob',)): continue
        if k in ('cl', 'dcl', 'gcl'): v = cls(v)
        elif k == 'req': v = reqs(v)
        elif k == 'srv': v = stale(v)
        elif k in ('mjob', 'djob'): v = jobs(v)
        parts.append(f'{k}={v}')
    print(f"{h.group(1):>3} {evs:<58} " + '  '.join(parts))
    prev = cur
for x in re.findall(r'(Back to state.*|Stuttering.*)', txt): print('   ', x)
