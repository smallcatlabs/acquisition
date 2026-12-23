import pickle,re
c,o=pickle.load(open('/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/class.pkl','rb'))
Z=[2,4,5,7,8,9,10,12,13,15,17,18,19,20,21,22,27,29,30,32,33,34,36,37,41,42,43,49,51,52,55,56,57,58,60,62,63,64,66,67,68,69,71,72,73,74,75,77,78,79,80,81,82,83,89,90,91,92,95,97,101,102,103,104,105,106,107,109,112,114,117,119,123,126,128,130,131,132,136,139,140,142,147,150,152,155,161,162,163,166,181,188,194,197,198,199,200,203,204,205,207,208,209,210,211,212,215,217,220,221,222,223,224,225,230,231,237]
F=r"\bfault|finding|wrong|\bP[123]\b|broke|leak|dropped|missed|instead of|refuse|not taken|declin|kept because|so no|never |stood|slip|rather than|would have|fixed|out of scope|turned down"
pr={'review':0,'issue':1,'comment':1,'msg':2,'msg-subject':2}
for n in Z:
    r='C%d'%n; seen=set(); v=[]
    for sf,d,src,path,rr,k,s,u in o:
        if rr!=r or sf not in pr or k in('name','list'): continue
        if len(set(re.findall(r'\bC\d{1,3}\b',s)))>3: continue
        i=s.find(r); w=s[max(0,i-130):i+100]
        sc=pr[sf]*2 + (0 if re.search(F,w,re.I) else 1) + (3 if k=='keep' else 0)
        key=re.sub(r'\W','',w)[:60]
        if key in seen: continue
        seen.add(key); v.append((sc,d,src,sf[0],w))
    v.sort(key=lambda x:(x[0],x[1]))
    print('\n%s [%d]'%(r,len(v)))
    for x in v[:4]: print(' %s%d %s %s| %s'%(x[3],x[0],x[1][2:],x[2][:8],x[4]))
