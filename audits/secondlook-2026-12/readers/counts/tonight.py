"""One journal: sends by route and status, span, longest wait. usage: python3 -I tonight.py [sends.jsonl]
(default: the download of 2026-12-23 under the main checkout's gitignored runs/)"""
import json,collections,datetime,os,subprocess,sys
J=sys.argv[1] if len(sys.argv)>1 else (os.environ.get('ACQ_MAIN') or os.path.dirname(subprocess.run(['git','rev-parse','--path-format=absolute','--git-common-dir'],capture_output=True,text=True).stdout.strip()))+'/runs/overnight-2026-12-22/download/sends.jsonl'
V=[x for x in map(json.loads,open(J)) if 'method' in x]; C=collections.Counter
t=lambda s:datetime.datetime.fromisoformat(s.replace('Z','+00:00'))
for k,n in sorted(C((x['route'].split('@')[0],x['method'],x['status']) for x in V).items()): print(*k,n)
V.sort(key=lambda x:x['start']); S=[t(x['start']) for x in V];g=[((b-a).total_seconds(),str(a)[11:19]) for a,b in zip(S,S[1:])]
print('sends',len(V),'by status',dict(C(x['status'] for x in V)),'daemons',len(C(x['pid'] for x in V)))
print('first start',S[0],'last heard',t(V[-1]['heard']),'span',t(V[-1]['heard'])-S[0])
print('longest gap between starts, s:',sorted(g,reverse=True)[:4],'| shortest',min(g))
big=V[-1]['pid'];W=[x for x in V if x['pid']==big];print('the download daemon alone: sends',len(W),'span',t(W[-1]['heard'])-t(W[0]['start']))
print('longest wait the daemon recorded, s:',max(x['wait_ms'] for x in V)/1000)
