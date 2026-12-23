import pickle,random,sys
c,o=pickle.load(open('/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/class.pkl','rb'))
sf,k,n,seed=sys.argv[1].split(','),sys.argv[2],int(sys.argv[3]),int(sys.argv[4])
r=[x for x in o if x[0] in sf and x[5]==k]; random.seed(seed)
for i,x in enumerate(random.sample(r,min(n,len(r)))): 
  s=x[6]; j=s.find(x[4]); print(i+1,x[4],x[2],s[max(0,j-200):j+200])
