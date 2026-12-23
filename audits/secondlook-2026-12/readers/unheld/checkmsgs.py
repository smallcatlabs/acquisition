"""Sentences in commit messages that name a check, hook, stage or breaker and a refusal word."""
import re,sys
t=open(sys.path[0]+'/log.txt').read().split('\x01')
name=sys.argv[1]; verb=sys.argv[2] if len(sys.argv)>2 else r'caught|refus|fail|red\b|found|flagg|stopped|reject|complain'
n=0
for c in t:
    c=c.strip()
    if not c: continue
    head=c.split('\n')[0]; body=re.sub(r'\s+',' ',' '.join(c.split('\n')[1:]))
    for s in re.split(r'(?<=[.;:]) ',body):
        if re.search(name,s,re.I) and re.search(verb,s,re.I):
            n+=1;print(head[:20],'|',s[:420])
print(n)
