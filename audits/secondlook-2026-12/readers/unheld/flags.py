"""For each flag no seat call passed: lines outside tests where the verb and the flag stand together, in the ledger, driver scripts, audits, and tonight's scripts."""
import subprocess,re,sys
from surface import verbs,F,names,R,O
par={n for n in names if any(m.startswith(n+' ') for m in names)}
def grep(rx,paths,cwd,git=True):
    c=['git','-C',cwd,'grep','-nIE',rx,'--',*paths] if git else ['grep','-rnIE',rx,*paths,'--exclude-dir=secondlook','--exclude-dir=store']
    return [l for l in subprocess.run(c,capture_output=True,text=True,errors='replace').stdout.split('\n') if l]
for v in sorted(names):
    if v in par: continue
    for f in sorted(verbs[v]):
        if F[v][f]: continue
        rx=re.escape(v[4:]).replace(r'\ ',' ')+r'\b[^|`]*'+f+r'\b'
        a=grep(rx,['RUN-LEDGER.md','audits','tools',':!audits/lanes-2026-12',':!audits/whole-review-2026-11'],R)
        b=grep(rx,[O+'/release',O+'/real',O+'/download',O+'/poe2'],R,False)
        print(v,f,len(a),len(b)); 
        for l in (a[:2]+[x.replace(O,'O') for x in b[:2]]): print('     ',l[:190])
