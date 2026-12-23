"""Do the rules grow by themselves, or when the product does? Weekly change in rulings bytes, checkers and tests against
the weekly change in product lines; the weeks a clean-up cut the rulings (to 10-25, to 11-29) are left out of the fit.
usage: python3 -I lull.py <readers>"""
import csv,sys
R=sys.argv[1]
f=lambda p,k:{r[k]:r for r in csv.DictReader(open(R+p),delimiter='\t')}
s=f('/work/sizes.tsv','week_end');w=f('/rules/weeks.tsv','week_end');b=f('/institutions/bulk.tsv','week_end')
D=[d for d in s if d in b and d>='2026-09-13'];rows=[]
print('week_end d_product d_test d_rulings+agents d_checks+breakers')
for a,c in zip(D,D[1:]):
    g=lambda t,k:int(t[c][k])-int(t[a][k])
    r=(c,g(s,'product'),g(s,'test'),g(w,'decisions_bytes')+g(w,'agents_bytes'),g(b,'checks')+g(b,'breakers'));rows.append(r);print(*r)
def rank(v):
    o=sorted(v);return [o.index(x)+(o.count(x)-1)/2 for x in v]
def corr(x,y):
    n=len(x);mx=sum(x)/n;my=sum(y)/n
    return sum((p-mx)*(q-my) for p,q in zip(x,y))/(sum((p-mx)**2 for p in x)*sum((q-my)**2 for q in y))**.5
k=[r for r in rows if r[0] not in('2026-10-25','2026-11-29')]
for i,n in((2,'tests'),(3,'rulings+entry'),(4,'checkers')):
    q=k if i==3 else rows
    x=[r[1] for r in q];y=[r[i] for r in q];print(n,'n',len(q),'pearson %.2f rank %.2f'%(corr(x,y),corr(rank(x),rank(y))))
