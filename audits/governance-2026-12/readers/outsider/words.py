"""Size and vocabulary of what a newcomer reads. Run from the worktree root: python3 -I <this>."""
import re,subprocess
def sh(*a): return subprocess.run(a,capture_output=True,text=True).stdout
old='db07b63de'
docs={'README (now)':open('README.md').read(),
 'README (alpha.1)':sh('git','show','v1.0.0-alpha.1:README.md'),
 'Qt README+user guide (2026-08-28)':sh('git','show',old+':README.md')+''.join(sh('git','show',f'{old}:docs/user/{f}.md') for f in 'README getting-started searching mods-and-pseudomods pricing forum-shop currency settings-and-troubleshooting'.split())}
c=open('CLI-REFERENCE.md').read()
for v in ('acq','acq search','acq refresh','acq policy set','acq price set','acq shop render'):
    m=re.search(r'^## `'+re.escape(v)+r'`\n(.*?)(?=^## |\Z)',c,re.M|re.S); docs[f'--help: {v}']=m.group(1)
docs['MCP-REFERENCE']=open('MCP-REFERENCE.md').read()
words=['daemon','policy','json','revision','envelope','realm','loopback','league','price','stash','currency','click','shop']
print(f"{'text':38}{'bytes':>7}{'words':>7}  "+' '.join(f'{w:>8}' for w in words))
for k,t in docs.items():
    l=t.lower(); print(f"{k:38}{len(t.encode()):7}{len(t.split()):7}  "+' '.join(f'{len(re.findall(chr(92)+"b"+w,l)):8}' for w in words))
