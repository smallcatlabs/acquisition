"""Live rulings and their Pinned text. usage: entries.py [unheld|partial|count]"""
import re,glob,sys,os
R='./'
def entries():
    out=[]
    for f in ['AGENTS.md']+sorted(glob.glob(R+'decisions/*.md')):
        p=f if f.startswith('/') else R+f
        for i,l in enumerate(open(p),1):
            m=re.match(r'- \*\*(C\d+) — (.*?)\*\*(.*)',l)
            if m and '*Pinned:*' in l:
                out.append(dict(id=m[1],head=m[2],text=l.strip(),pin=l.split('*Pinned:*')[1].strip(),file=os.path.relpath(p,R),line=i))
    return out
def unheld(): return [e for e in entries() if re.match(r'nothing',e['pin'])]
if __name__=='__main__':
    E=entries();U=unheld()
    print(len(E),'live entries;',len(U),'whole-unheld')
    a=sys.argv[1:] or ['unheld']
    if a[0]=='unheld':
        for e in U: print(e['file'],e['line'],e['text'],'\n')
    if a[0]=='partial':
        for e in E:
            if e not in U and ('nothing' in e['pin'] or 'stance' in e['pin'] or '`' not in e['pin']): print(e['id'],e['file'],e['pin'])
