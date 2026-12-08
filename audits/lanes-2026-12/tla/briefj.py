"""briefj.py <trace>: a Join.tla trace, one line per step."""
import re, sys
txt = open(sys.argv[1]).read()
m = re.search(r'Error: Invariant \w+ is violated', txt); print(m.group(0) if m else '?')
prev = {}
for b in re.split(r'\n(?=\d+: <|State \d+:)', txt):
    h = re.match(r'(\d+): <', b) or re.match(r'State (\d+):', b)
    if not h: continue
    cur = {vm.group(1): ' '.join(vm.group(2).split()) for vm in re.finditer(r'^/\\ (\w+) = (.*?)(?=\n/\\ |\n\n|\Z)', b, re.S | re.M)}
    ev = cur.get('ev', '?').replace('<<', '').replace('>>', '').replace('"', '')
    def c(v):
        return ' '.join(f"{k}:{'T' if 'trial |-> TRUE' in body else ''}{re.search(r'rem \|-> (\d)', body).group(1)}" for k, body in re.findall(r'(\w+) \|-> \[([^\[\]]*)\]', v) if 'on |-> TRUE' in body) or '-'
    keep = []
    for k in ('lane', 'cl', 'gcl', 'vUnder', 'vGet'):
        if k in cur and prev.get(k) != cur[k]:
            v = cur[k]
            if k == 'cl': v = c(v)
            if k == 'gcl': v = ('closed' if 'on |-> TRUE' in v else '-') + (' rem' + re.search(r'rem \|-> (\d)', v).group(1))
            keep.append(f'{k}={v}')
    print(f"{h.group(1):>3} {ev:<40} " + '  '.join(keep)); prev = cur
