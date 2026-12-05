#!/usr/bin/env python3
"""Trial: N independent processes, one shared world, no daemon.
modes: shared (the design) | nopad (control: no bucket padding) | private (control: no shared state)"""
import subprocess, sys, time, json, os, signal, urllib.request, shutil, tempfile
BIN=os.environ.get('HINDSIGHT_DIR', os.path.expanduser('~/.cache/acq-investigation')) + '/target-poc/release/nolimit'
HERE=os.path.dirname(os.path.abspath(__file__))
mode, port, DIV = sys.argv[1], int(sys.argv[2]), 20.0
root=tempfile.mkdtemp(prefix='nolimit-', dir=os.path.dirname(HERE))
srv=subprocess.Popen([sys.executable,'-I',f'{HERE}/mock_ggg.py',str(port),str(DIV)],stdout=subprocess.PIPE,text=True)
srv.stdout.readline()
env=dict(os.environ)
if mode=='nopad': env['NOLIMIT_NO_PAD']='1'
procs={}
def start(who, route, n):
    d = f'{root}/{who}' if mode=='private' else f'{root}/world'
    procs[who]=subprocess.Popen([BIN,d,f'127.0.0.1:{port}',str(DIV),who,route,str(n)],stdout=subprocess.PIPE,text=True,env=env)
t0=time.time()
start('cli','stash',40); start('mcp','stash',40); start('gui','stash',30)
start('gui-chars','character',40); start('cli-chars','character',25)
killed=[]
time.sleep(8);  procs['mcp'].send_signal(signal.SIGKILL); killed.append(('mcp',8));  start('mcp-again','stash',30)
time.sleep(9);  procs['cli'].send_signal(signal.SIGKILL); killed.append(('cli',17)); start('cli-again','stash',20)
deadline=t0+ (150 if mode=='shared' else 60)
while time.time()<deadline and any(p.poll() is None for p in procs.values()): time.sleep(0.5)
for p in procs.values():
    if p.poll() is None: p.kill()
elapsed=time.time()-t0
st=json.load(urllib.request.urlopen(f'http://127.0.0.1:{port}/_stats'))
srv.kill()
outs={w:p.stdout.read().splitlines() for w,p in procs.items()}
done={w:sum(1 for l in o if ' 200 ' in l) for w,o in outs.items()}
refused={w:sum(1 for l in o if 'REFUSED' in l) for w,o in outs.items()}
over=[float(l.split('lock+admit ')[1].rstrip('ms')) for o in outs.values() for l in o if 'lock+admit' in l]
log=st.pop('log')
def worst(pol, period, pad):
    ts=sorted(t for t,p,_ in log if p==pol); best=0
    j=0
    for i,t in enumerate(ts):
        while ts[j] <= t-period: j+=1
        best=max(best,i-j+1)
    return best
print(f'--- mode={mode}  elapsed {elapsed:.1f}s  killed with SIGKILL: {killed}')
print('server saw      :', {k:v for k,v in st.items()})
print('200s per process:', done)
print('refusals        :', {k:v for k,v in refused.items() if v})
ts=sorted(t for t,p,_ in log if p=='stash')
if len(ts)>31:
    span=ts[-1]-ts[0]; print(f'stash: {len(ts)} served in {span:.1f}s = {len(ts)/span:.2f}/s ; a perfect padded client sustains {30/(18+1/DIV):.2f}/s after its first burst')
print(f'stash worst true 15s-window count: {worst("stash",300/DIV,0)} (limit 30); worst 0.5s-window: {worst("stash",10/DIV,0)} (limit 15)')
print(f'character worst 15s-window: {worst("character",300/DIV,0)} (limit 30); worst 0.5s-window: {worst("character",10/DIV,0)} (limit 5)')
if over:
    over.sort(); print(f'lock+admission overhead per send: median {over[len(over)//2]:.2f} ms, p95 {over[int(len(over)*.95)]:.2f} ms, max {over[-1]:.2f} ms (n={len(over)})')
shutil.rmtree(root, ignore_errors=True)
