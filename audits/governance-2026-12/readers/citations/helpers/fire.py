import pickle,re
c,o=pickle.load(open('/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/class.pkl','rb'))
rx=re.compile(r"(arch(?:-check|itecture check|'s| stage)|docs-check|docs check|bothy(?:\.py)?(?: check)?|trade-check|the gate|gate's|pre-push|commit-msg|the hook|committer check|clippy|no_ids|the breakers|preflight|CI )[^.;]{0,60}\b(refused|caught|failed|found|went red|was red|stopped|rejected|flagged)\b|\b(refused|caught|stopped|flagged|rejected) by (?:the |tools/)?(arch|docs-check|docs check|bothy|gate|hook|pre-push|commit-msg|clippy|registry check|architecture)",re.I)
n=0
for h,x in sorted(c.items(),key=lambda t:t[1]['ad']):
    if x['ad']<'2026-09-02': continue
    for s in re.split(r'(?<=[.;:])\s+',re.sub(r'\s+',' ',x['body'])):
        m=rx.search(s)
        if m:
            i=m.start(); print(x['ad'][5:10],h[:8],s[max(0,i-110):i+170]); n+=1; break
print(n)
