"""brief.py <trace>: prints a TLC error trace one line per step: the event
(the ev variable), then the variables it changed, closures written compactly
as scope:kind/rung/rem(+T when a trial is out), '-' for none."""
import re, sys
txt = open(sys.argv[1]).read()
m = re.search(r'Error: (Invariant \w+ is violated|Temporal properties were violated|Action property \w+ is violated)', txt)
print(m.group(0) if m else '(no error header)')
def cls(v):
    out = []
    for sc, body in re.findall(r'(\w+) \|-> \[([^\[\]]*\bon \|->[^\[\]]*)\]', v):
        d = dict(re.findall(r'(\w+) \|-> ("?[\w]+"?)', body))
        if d['on'] == 'TRUE':
            out.append(f"{sc}:{d['kind'].strip(chr(34))}/r{d['rung']}/{d['rem']}" + ('+T' if d['trial'] == 'TRUE' else ''))
    return '{' + ' '.join(out) + '}' if out else '{-}'
def reqs(v):
    out = []
    for body in re.findall(r'\[([^\[\]]*?lane[^\[\]]*?)\]', v):
        d = dict(re.findall(r'(\w+) \|-> ("[^"]*"|\{[^}]*\}|\w+)', body))
        t = d.get('trialOf', '{}'); g = d.get('gtrialOf', '{}')
        out.append(f"{d['lane'].strip(chr(34))}:{'HEAD' if d.get('head')=='TRUE' else d['job'].strip(chr(34))}"
                   f"{'/'+d['st'].strip(chr(34)) if 'st' in d else ''}"
                   f"{' trial'+t if t!='{}' else ''}{' gtrial'+g if g!='{}' else ''}")
    return '{' + ', '.join(out) + '}'
def jobs(v):
    return ' '.join(f"{j}:{st}/{r}" for j, st, r in re.findall(r'(\w+) \|-> \[st \|-> "(\w+)", retries \|-> (\d+)\]', v))
blocks = re.split(r'\n(?=\d+: <|State \d+:)', txt)
prev = {}
SKIP = {'ev', 'run', 'grun', 'lastQ', 'unans', 'bad'}
for b in blocks:
    h = re.match(r'(\d+): <', b) or re.match(r'State (\d+):', b)
    if not h: continue
    cur = {}
    for vm in re.finditer(r'^/\\ (\w+) = (.*?)(?=\n/\\ |\n\n|\Z)', b, re.S | re.M):
        cur[vm.group(1)] = ' '.join(vm.group(2).split())
    evs = cur.get('ev', '?').replace('<<', '').replace('>>', '').replace('"', '')
    parts = []
    for k, v in cur.items():
        if k in SKIP or prev.get(k) == v: continue
        if not prev and k not in ('mjob',): continue
        if k in ('cl', 'dcl', 'gcl'): v = cls(v)
        elif k in ('fl', 'srv'): v = reqs(v)
        elif k in ('mjob', 'djob'): v = jobs(v)
        parts.append(f'{k}={v}')
    print(f"{h.group(1):>3} {evs:<44} " + '  '.join(parts))
    prev = cur
for x in re.findall(r'(Back to state.*|Stuttering.*)', txt): print('   ', x)
