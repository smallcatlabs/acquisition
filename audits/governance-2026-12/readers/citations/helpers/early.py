import pickle
c,r=pickle.load(open('/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/cites.pkl','rb'))
for x in r:
  if x[1]<'2026-09-02': print(x[:5],x[5][:120].replace('\n',' '))
