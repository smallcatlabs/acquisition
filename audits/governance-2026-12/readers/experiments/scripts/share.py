"""Weekly share of commits by path class, no merges, since 2026-10-19 (the class list of issue 220),
with audits/ added as its own column. python3 -I share.py"""
import subprocess,re,collections,datetime as d
G=re.compile(r'^(AGENTS\.md|CLAUDE\.md|decisions/|roadmap/|REVIEW-CHECKLIST\.md|TESTING-NOTES\.md|GLOSSARY\.md|HISTORY\.md|RUN-LEDGER\.md|SEAT-LEDGER\.md|SURFACES\.md|\.claude/)')
o=subprocess.run(['git','log','--since=2026-10-19','--no-merges','--format=@%h|%cs','--name-only','HEAD'],capture_output=True,text=True).stdout
W=collections.defaultdict(collections.Counter);cur=None;fs=[]
def flush():
    if not cur or not fs: return
    k=(d.date.fromisoformat(cur)-d.date(2026,10,19)).days//7
    w=(d.date(2026,10,19)+d.timedelta(7*k)).isoformat();c=W[w];c['all']+=1
    if all(G.match(f) for f in fs): c['gov']+=1
    if all(G.match(f) or f.startswith('audits/') for f in fs): c['gov+audits']+=1
    if any(re.match(r'(crates/)?acquisition-|crates/',f) for f in fs): c['crates']+=1
    if any(f.startswith('audits/') for f in fs): c['audits']+=1
    if any(f.startswith(('tools/','.githooks/','.github/')) for f in fs): c['tools']+=1
for l in o.splitlines():
    if l.startswith('@'): flush();cur=l.split('|')[1];fs=[]
    elif l: fs.append(l)
flush()
print('week_from\tall\tgov%\tgov+audits%\tcrates%\ttools%\taudits%')
T=collections.Counter()
for w in sorted(W):
    c=W[w];T.update(c);print(w,c['all'],*[f"{100*c[k]/c['all']:.0f}" for k in('gov','gov+audits','crates','tools','audits')],sep='\t')
print('total',T['all'],*[f"{100*T[k]/T['all']:.0f}" for k in('gov','gov+audits','crates','tools','audits')],sep='\t')
