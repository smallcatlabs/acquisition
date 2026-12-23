"""The desktop window's timeline in counts, by phase. Run at the repository root."""
import subprocess,re,collections
def git(*a): return subprocess.run(['git',*a],capture_output=True,text=True).stdout
P=['crates/acquisition-desktop','crates/acquisition-window','crates/acquisition-loopback']
def phase(d): return 'spike+design to 11-28 17:00' if d<'2026-11-28 17:00' else 'read-only window to 12-02' if d<'2026-12-03' else 'between' if d<'2026-12-15' else 'refresh+sign in 12-15 to sitting' if d<'2026-12-22 19:30' else 'after'
C=collections.defaultdict(collections.Counter)
for l in git('log','--since=2026-11-27','--format=%ad','--date=format:%Y-%m-%d %H:%M','--',*P).splitlines(): C[phase(l)]['commits in the three crates']+=1
d=None;seen=set()
for l in git('log','--since=2026-11-27','--reverse','--diff-filter=A','--name-only','--format=@%ad','--date=format:%Y-%m-%d %H:%M','--','roadmap').splitlines():
    if l.startswith('@'): d=l[1:]
    elif re.search(r'/(desktop|w[1-5]|frontends-(419|430|433|480|471|408|410|412|608))',l) and l not in seen:
        seen.add(l); C[phase(d)]['reviews saved' if '/reviews/' in l else 'briefs added']+=1
for l in git('log','--since=2026-11-27','--grep=^Step: \\(desktop\\|frontends-\\(410\\|419\\|430\\|433\\|471\\|480\\|408\\|412\\|585\\|586\\|608\\)\\)','--format=%ad %h %s','--date=format:%Y-%m-%d %H:%M').splitlines():
    C[phase(l)]['closes']+=1; print(l[:150])
for k in C: print(k,dict(C[k]))
n=git('grep','-hcE',r'^\s*(async )?fn .*|#\[test\]','--','crates/acquisition-desktop/tests')
for c in P: print(c,'tests:',sum(int(x.rsplit(':',1)[1]) for x in git('grep','-cE',r'#\[(tokio::)?test','--',c).splitlines()))
