"""Rules, rulings bytes and checkers per 1,000 product lines, by week end.
usage: python3 -I ratios.py <readers folder>   (reads the readers' tables, no git)"""
import csv,sys
R=sys.argv[1]
def t(p):return {r[k]:r for r in csv.DictReader(open(R+p),delimiter='\t') for k in [('week_end' if 'week_end' in r else 'date')]}
s=t('/work/sizes.tsv');w=t('/rules/weeks.tsv');b=t('/institutions/bulk.tsv')
print('week_end product test live rulings_bytes agents_bytes | live/kloc rulings_B/line agents+rulings_B/line test/product checkers_B/line')
for d in s:
    if d not in w: continue
    p=int(s[d]['product']);te=int(s[d]['test']);l=int(w[d]['ruling']);rb=int(w[d]['decisions_bytes']);a=int(w[d]['agents_bytes'])
    c=int(b[d]['checks'])+int(b[d]['breakers']) if d in b else 0
    print(d,p,te,l,rb,a,'|',f"{l/p*1000:.2f} {rb/p:.2f} {(a+rb)/p:.2f} {te/p:.2f} {c/p:.2f}")
