"""Does the work follow the loop that ran? By week: product seats and owner sittings, beside the user-facing share of
closed steps and the trigger label of the issue each step carries in its id.
usage: python3 -I loops_vs_work.py <readers> <issues.json>
Seats are product runs read by hand from SEAT-LEDGER.md (rows on the instructions, 2026-11-10, 11-26 and 12-22, left out);
sittings are late/sittings.tsv; step classes are work/step-labels.txt (A adds, B fixes)."""
import csv,sys,re,json,collections
R=sys.argv[1];I={i['number']:i for i in json.load(open(sys.argv[2]))}
cls={}
for l in open(R+'/work/step-labels.txt'):
    c,*ids=l.split()
    for i in ids: cls[i]=c
seat={'2026-W47':1,'2026-W48':2,'2026-W49':2}
sit={'2026-W46':2,'2026-W47':1,'2026-W48':3,'2026-W49':1,'2026-W52':1}
W=collections.defaultdict(collections.Counter)
for r in csv.DictReader(open(R+'/work/steps.tsv'),delimiter='\t'):
    w=W[r['week']];w['n']+=1;w['uf']+=cls.get(r['step'],'?') in 'AB'
    m=re.search(r'-(\d{2,3})(?:-|$)',r['step']);i=I.get(int(m.group(1))) if m else None
    if i:
        for l in i['labels']:
            if l['name'].startswith('trigger:'): w[l['name']]+=1
    else: w['no issue id']+=1
T=['trigger:seat','trigger:user','trigger:live','trigger:ci','trigger:ruling','trigger:gui','trigger:step','trigger:consumer','no issue id']
print('week seats sittings steps user-facing% '+' '.join(T))
for w in sorted(W):
    c=W[w];print(w,seat.get(w,0),sit.get(w,0),c['n'],round(100*c['uf']/c['n']),*[c[t] for t in T])
