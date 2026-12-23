"""Open issues by trigger label, ages, and silence. usage: python3 -I issues.py [now, ISO UTC]   (gh, read-only)"""
import json,subprocess,datetime,statistics as st,collections,sys
now=datetime.datetime.fromisoformat(sys.argv[1]) if len(sys.argv)>1 else datetime.datetime.now(datetime.timezone.utc)
I=json.loads(subprocess.run(['gh','issue','list','--state','open','--limit','1000','--json','number,createdAt,updatedAt,labels,comments'],capture_output=True,text=True).stdout)
t=lambda s:(now-datetime.datetime.fromisoformat(s.replace('Z','+00:00'))).total_seconds()/86400
T=collections.defaultdict(list);multi=0
for i in I:
    L=[l['name'] for l in i['labels'] if l['name'].startswith('trigger:')];multi+=len(L)>1
    for l in L or ['(no trigger label)']: T[l].append(i)
print('open',len(I),'| with two trigger labels',multi)
for l,v in sorted(T.items(),key=lambda x:-len(x[1]))+[('all open',I)]:
    a=[t(i['createdAt']) for i in v];o=max(v,key=lambda i:t(i['createdAt']))
    q=[i for i in v if t(i['updatedAt'])>=30]
    c=[i for i in v if t(i['createdAt'])>=30 and all(t(x['createdAt'])>=30 for x in i['comments'])]
    print(f"{l}: {len(v)} | median age {st.median(a):.1f} d | oldest {max(a):.1f} d (#{o['number']}) | untouched 30 d by updatedAt {len(q)} | over 30 d old and no comment in 30 d {len(c)}")
