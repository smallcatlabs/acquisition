#!/usr/bin/env python3
"""churn.py: one row per (commit, class) with lines added and removed.
usage: churn.py <out.tsv>   (run in the worktree)
Non-merge commits since 2026-08-16, renames followed (-M), so the root swap and
moved files count only what changed in them. Rust lines are split product/test by
path and by #[cfg(test)] items (rustfmt indent), and code/comment+blank by line."""
import subprocess,re,sys,collections
START='2026-08-16T00:00'
def cat_proc(): return subprocess.Popen(['git','cat-file','--batch'],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
P=cat_proc(); cache={}
def blob(sha):
    P.stdin.write((sha+'\n').encode());P.stdin.flush()
    h=P.stdout.readline().split()
    if h[1]==b'missing': return ''
    n=int(h[2]);d=P.stdout.read(n);P.stdout.read(1);return d.decode('utf8','replace')
CFG=re.compile(r'^(\s*)#\[cfg\((test\b|all\(test\b)')
def testmask(sha):
    if set(sha)=={'0'}: return set()
    if sha in cache: return cache[sha]
    L=blob(sha).split('\n');m=set();i=0
    if any(l.startswith('#![cfg(test)]') for l in L[:80]): m=set(range(1,len(L)+1))
    else:
        while i<len(L):
            g=CFG.match(L[i])
            if g:
                ind=g.group(1);j=i
                while j<len(L):
                    if j>i and L[j].startswith(ind+'}') : break
                    if j>i and not L[j].lstrip().startswith(('#','//')) and L[j].rstrip().endswith((';',',')) and L[j].startswith(ind) and not L[j].startswith(ind+' '): break
                    j+=1
                m.update(range(i+1,j+2));i=j+1
            else:i+=1
    if len(cache)>4000: cache.clear()
    cache[sha]=m;return m
SPIKE='spikes/rust-playground/'
def norm(p): return p[len(SPIKE):] if p.startswith(SPIKE) else p
def klass(p,spike):
    """class of a path; for .rs under src 'rs?' means decide per line"""
    b=p.split('/')[-1]
    if p.startswith('crates/'):
        parts=p.split('/')
        if '/reference/' in p: return 'data'
        if len(parts)>3 and parts[2] in('tests','unit','proptest-regressions','examples','benches'): return 'test'
        if '/tests/' in p or b in('tests.rs','spec.rs','testing.rs') or b.endswith(('_tests.rs','_fixture.rs','_fixtures.rs')) or b=='test_kinds.rs': return 'test'
        if b=='mockggg.rs' or '/mockggg/' in p: return 'mock'
        if b.endswith('.rs'): return 'rs?'
        if '/src/' in p and b.endswith('.json') : return 'test'   # daemon mock catalogue
        if '/src/' in p: return 'product'
        return 'manifest'
    if p in('Cargo.lock','Cargo.toml','rust-toolchain.toml','.gitignore','.gitattributes','LICENSE-MIT','LICENSE-APACHE','about.toml','about.hbs') : return 'manifest'
    if p.startswith(('tools/','.githooks/','.github/','.config/','.cargo/')) or p in('deny.toml','clippy.toml'): return 'tools'
    if p.startswith(('audits/','roadmap/reviews/','roadmap/briefs/','roadmap/governance/')) or b in('HISTORY.md','RUN-LEDGER.md','SEAT-LEDGER.md') or p=='roadmap/LEDGER.md' or p.startswith(('roadmap/STATE','roadmap/LANG','brainstorming-notes/')): return 'record'
    if p.startswith('search/') or p.startswith('docs/design'): return 'research'
    if b in('README.md','CLI-REFERENCE.md','MCP-REFERENCE.md','SECURITY.md','CONTRIBUTING.md') and '/' not in p: return 'userdoc'
    if p.startswith(('decisions/','roadmap/','.claude/')) or p.endswith('.md'): return 'rules'
    return 'other'
def walk():
    fmt='\x01%H\t%ct\t%cd'
    c=['git','log','--no-merges','--reverse','--since='+START,'-p','-U0','-M','-l3000','--full-index','--no-color','--no-ext-diff','--date=format:%G-W%V','--format='+fmt]
    pr=subprocess.Popen(c,stdout=subprocess.PIPE,bufsize=1<<20)
    cur=None;st=None
    for raw in pr.stdout:
        l=raw.decode('utf8','replace').rstrip('\n')
        if l.startswith('\x01'):
            if cur: yield cur
            h,ct,w=l[1:].split('\t');cur=dict(h=h,w=w,ct=ct,rustroot=h in SWAP,k=collections.defaultdict(lambda:[0,0,0,0]),paths=set());st='h';continue
        if l.startswith('diff --git '):
            st='h';old=new=None;ob=nb='0'*40;m=re.match(r'diff --git a/(.*) b/(.*)$',l)
            path=m.group(2) if m else '?';cur['paths'].add(path);k=None;continue
        if st=='h':
            if l.startswith('index '): ob,nb=l.split()[1].split('..')
            elif l.startswith('@@'):
                st='b'
        if st=='b' or l.startswith('@@'):
            if l.startswith('@@'):
                g=re.match(r'@@ -(\d+)(?:,\d+)? \+(\d+)',l)
                if not g: continue
                o,n=int(g.group(1)),int(g.group(2))
                if k is None:
                    spike=path.startswith(SPIKE);q=norm(path)
                    rusty=spike or cur['rustroot']
                    k=klass(q,spike) if rusty else ('cpp' if not q.startswith('docs/design') else 'research')
                    if k=='rs?': om,nm=testmask(ob),testmask(nb)
                continue
            if l[:1] in '+-' and l[:1]:
                add=l[0]=='+'
                kk=k
                if k=='rs?':
                    kk='test' if (n in nm if add else o in om) else 'product'
                t=l[1:].strip();code=not(t=='' or (path.endswith('.rs') and t.startswith('//')))
                r=cur['k'][kk]; r[0 if add else 1]+=1
                if code: r[2 if add else 3]+=1
                if add:n+=1
                else:o+=1
    if cur: yield cur
if __name__=='__main__':
    # commits after the tag have the Rust tree at the root; before it, the root is the C++ app
    SWAP=set(subprocess.run(['git','log','--format=%H','playground-end..HEAD'],capture_output=True,text=True).stdout.split())
    out=open(sys.argv[1],'w');out.write('commit\tweek\tepoch\tclass\tadd\tdel\tcode_add\tcode_del\n')
    for c in walk():
        if not c['k']: out.write(f"{c['h']}\t{c['w']}\t{c['ct']}\tnone\t0\t0\t0\t0\n")
        for k,r in sorted(c['k'].items()): out.write('\t'.join(map(str,[c['h'],c['w'],c['ct'],k]+r))+'\n')
