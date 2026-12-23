import re,random,collections
t=open('/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/msgs.txt',errors='replace').read()
c=[x.split('\x02') for x in re.findall(r'\x01(.*?)\x03',t,re.S)]
print(len(c))
rx=re.compile(r'\bC\d{1,3}\b')
mon=collections.Counter();cit=collections.Counter()
for h,ad,cd,an,p,b in c:
  mon[ad[:7]]+=1
  if rx.search(b): cit[ad[:7]]+=1
print(mon,cit)
random.seed(3)
r=[x for x in c if rx.search(x[5])]
for x in random.sample(r,14):
  print('=====',x[0][:9],x[1][:10]);print(x[5][:1500])
