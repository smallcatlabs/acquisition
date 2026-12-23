"""For each failed CI run: the jobs and steps that failed (gh, read-only). Writes cisteps.tsv"""
import json,subprocess,concurrent.futures as F
R=json.load(open('ci-fail.json'))
def g(r):
    p=subprocess.run(['gh','run','view',str(r['databaseId']),'--json','jobs'],capture_output=True,text=True)
    if p.returncode: return r,[('?',p.stderr.strip()[:80])]
    o=[]
    for j in json.loads(p.stdout)['jobs']:
        if j['conclusion']=='failure':
            o+= [(j['name'],s['name']) for s in j['steps'] if s['conclusion']=='failure'] or [(j['name'],'(no step)')]
    return r,o
with F.ThreadPoolExecutor(4) as x, open('cisteps.tsv','w') as f:
    for r,o in x.map(g,R):
        for j,s in o or [('-','-')]: f.write('\t'.join([r['createdAt'],str(r['databaseId']),r['workflowName'],r['headSha'][:9],j,s])+'\n')
