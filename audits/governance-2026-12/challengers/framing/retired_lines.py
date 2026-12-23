"""Distinct 'retired X; held by Y' lines in commit messages, by week, and how many commits and Step issues carry them.
Rulings (retired C<n>) are counted apart. A line seen before (a replayed commit) counts once.
usage: python3 -I retired_lines.py"""
import subprocess,re,collections
o=subprocess.run(['git','log','--reverse','--no-merges','--since=2026-10-26','--format=%x01%h%x02%cs%x02%s%x02%B'],capture_output=True,text=True).stdout
seen=set();W=collections.defaultdict(lambda:[0,0,set(),0]);import datetime as d
steps=collections.Counter()
for r in o.split('\x01')[1:]:
    h,day,s,b=r.split('\x02',3)
    y=d.date.fromisoformat(day);wk=(y-d.timedelta(days=y.weekday())).isoformat()
    for l in b.split('\n'):
        l=l.strip()
        if re.match(r'^[-*]?\s*retired .*;',l) and l not in seen:
            seen.add(l);rul=bool(re.match(r'^[-*]?\s*retired (the )?C\d+\b',l))
            W[wk][1 if rul else 0]+=1;W[wk][2].add(h)
            if not rul:
                m=re.findall(r'#(\d+)',s);steps[m[-1] if m else s[:40]]+=1
print('week_from tests/checks rulings commits')
for w in sorted(W):print(w,W[w][0],W[w][1],len(W[w][2]))
print('steps (by the issue in the subject) that carry such lines:',len(steps));print(steps.most_common(25))
