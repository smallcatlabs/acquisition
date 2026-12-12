import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
# samples runs for job/runner detail; run: python3 -I sample_jobs.py
import json,glob,random,subprocess,collections,os
D=os.path.dirname(os.path.abspath(__file__))+'/raw'
runs={}
for f in glob.glob(D+'/runs/*.json'):
    for p in json.load(open(f)):
        for r in p['workflow_runs']: runs[r['id']]=r
random.seed(1)
g=collections.defaultdict(list)
for r in runs.values():
    wk=r['created_at'][:10]; import datetime
    y,w,_=datetime.date.fromisoformat(wk).isocalendar()
    g[(f'{y}-W{w:02d}',r['name'] if not r['event']=='dynamic' else 'dependabot')].append(r['id'])
ids=[]
for k,v in g.items(): ids+=random.sample(v,min(len(v),6 if k[1]!='dependabot' else 2))
print(len(ids))
open(D+'/jobs_sample_ids.txt','w').write('\n'.join(map(str,ids)))
