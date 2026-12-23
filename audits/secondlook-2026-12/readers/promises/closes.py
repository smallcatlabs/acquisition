# per close since each rule: does the message say it?
import subprocess,re,collections
raw=subprocess.run(['git','log','--reverse','--grep=^Step: ','--format=%h%x00%cI%x00%B%x01'],capture_output=True,text=True).stdout
rows=[r.strip('\n').split('\x00') for r in raw.split('\x01') if r.strip()]
tests={
 'open-count (C179)': r'trigger:ruling|(\b(no|none|one|two|three|four|five|six|\d+)\b[^.\n]{0,60}(ruling|owner.s decision|decision)s?[^.\n]{0,40}(open|wait))|ruling (issues?|queue)|waits? (on|for) (him|the owner)',
 'retired named': r'\bretire[ds]?\b|nothing (is |was )?retired',
 'player/agent can now (C171)': r'(can now|what (a|an) (player|agent|person|user)|(player|agent|person|user)[^.\n]{0,40}(now|can))',
 'comes down': r'comes? down|taken down|scaffold|put up to prove|proof (cop|test)|stays? (until|because)',
}
import sys
for name,p in tests.items():
    by=collections.OrderedDict()
    for h,d,b in rows:
        k=d[:7]; y=by.setdefault(k,[0,0]); y[1]+=1; y[0]+=bool(re.search(p,b,re.I))
    print(name,{k:f'{a}/{n}' for k,(a,n) in by.items()})
