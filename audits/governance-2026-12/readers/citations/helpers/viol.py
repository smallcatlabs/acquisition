import pickle,re,json
c,o=pickle.load(open('/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/class.pkl','rb'))
seen=set();n=0
rx=r"(?:against|contrary to|contradict\w*|violat\w*|broke|breaks|broken|breach\w*|unmet|not held|does not hold|did not hold|in breach|forgot\w*|slipped|skipped|unasked|without (?:asking|a review)|stood in a refusal|leaked|past the one)"
for sf,d,src,path,r,k,s,u in sorted(o,key=lambda x:x[1]):
    if sf not in('msg','msg-subject','issue','comment') or k in('list','name'): continue
    if len(set(re.findall(r'\bC\d{1,3}\b',s)))>4: continue
    i=s.find(r); w=s[max(0,i-150):i+150]
    if not re.search(rx,w,re.I): continue
    if re.search(r'checked against|read against|against (?:its|the) (?:brief|tree|code|issue)|against C\d+ and could|breakers',w): continue
    kk=(r,w[:60])
    if kk in seen: continue
    seen.add(kk); n+=1; print(r,d[5:],src[:8],w)
print(n)
