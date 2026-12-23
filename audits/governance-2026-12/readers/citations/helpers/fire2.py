import pickle,re,json
c,o=pickle.load(open('/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/class.pkl','rb'))
U=[(x['ad'][:10],h[:9],x['body']) for h,x in c.items() if x['ad']>='2026-09-02']
for i in json.load(open('/tmp/claude-1001/s/144213572588/scratchpad/issues/issues.json')):
    U.append((i['createdAt'][:10],'#%d'%i['number'],i['body'] or '')); U+=[(k['createdAt'][:10],'#%dc'%i['number'],k['body']) for k in i['comments']]
A=r"arch-check|architecture check|arch stage|`arch`|docs-check|docs check|`docs` stage|docs stage|bothy(?:\.py)? check|registry check|trade-check|trade check|pre-push|commit-msg|commit hook|pre-commit"
B=r"refused (?:it|the|my|this|a|two|`|its)|had refused|has refused|refused by|refuses this|refuses it|caught (?:it|the|a|this|two)|went red|was red|is red|failed on|failed at|fails today|first (?:run|commit|draft|attempt)|stopped (?:it|the|this)|found (?:it|the|two|a)|failing"
seen=set();n=0
for d,h,b in sorted(U):
    for s in re.split(r'(?<=[.;:])\s+(?=[A-Z`(-])',re.sub(r'\s+',' ',b)):
        m=re.search(A,s); 
        if not m or not re.search(B,s): continue
        if re.search(r'\b\d+ ok\b|breakers|staged|case[s ]',s): continue
        k=s[:70]
        if k in seen: continue
        seen.add(k); i=m.start(); print(d[5:],h,s[max(0,i-150):i+200]); n+=1
print(n)
