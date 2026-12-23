import pickle,random,sys,re
c,r=pickle.load(open('/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/cites.pkl','rb'))
sf,n,seed=sys.argv[1],int(sys.argv[2]),int(sys.argv[3])
r=[x for x in r if x[0]==sf and x[1]>='2026-09-02']
random.seed(seed)
for x in random.sample(r,n): 
  t=x[5]; i=re.search(r'\b[Cc]'+x[4][1:]+r'(\b|_)',t).start()
  print('##',x[4],x[1],x[2],x[3][-50:],'|',t[max(0,i-220):i+260].replace('\n',' '))
