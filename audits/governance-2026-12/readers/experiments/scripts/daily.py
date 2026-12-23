"""Last row of tables/series.tsv on or before each given day (or weekly)."""
import sys,csv,datetime as d
rows=list(csv.DictReader(open(sys.argv[1]),delimiter='\t'))
cols=sys.argv[2].split(',')
days=sys.argv[3:] or [(d.date(2026,8,18)+d.timedelta(7*i)).isoformat() for i in range(19)]
print('\t'.join(['day']+cols))
for x in days:
    r=[q for q in rows if q['time'][:10]<=x]
    if r: print('\t'.join([x]+[r[-1][c] for c in cols]))
