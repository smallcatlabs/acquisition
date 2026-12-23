"""Governance-only commits since the root swap, less those touching only briefs, saved reviews, audits or the road.
Prints the population size and a seeded sample of N (default 60): hash, date, files, subject."""
import subprocess,re,random,sys
sys.argv+= ["60"] if len(sys.argv)<2 else []
G=re.compile(r"^(AGENTS|CLAUDE|REVIEW-CHECKLIST|HISTORY|GLOSSARY|TESTING-NOTES|SURFACES|CONTRIBUTING|RUN-LEDGER|SEAT-LEDGER)\.md$|^(decisions|roadmap|\.claude|\.githooks|\.github|audits)/|^\.cargo/mutants|^tools/(gate|docs-check|arch-check|bothy|road|trade-check|githooks|committer|mutants-compare|.*breakers)")
W=re.compile(r"^roadmap/(reviews/|briefs/|README|LEDGER)|^audits/")
o=subprocess.run(["git","log","--no-merges","--format=%x01%h%x02%ad%x02%s","--date=short","--name-only","dc410581a..HEAD"],capture_output=True,text=True).stdout.split("\x01")[1:]
P=[]
for c in o:
    h,*f=[x for x in c.split("\n") if x.strip()]
    if f and all(G.match(x) for x in f) and not all(W.match(x) for x in f): P.append((h.split("\x02"),f))
print("population",len(P))
random.seed(20261222)
for (h,d,s),f in sorted(random.sample(P,int(sys.argv[1])),key=lambda x:x[0][1]): print(h,d,",".join(sorted({x.split("/")[-1] for x in f}))[:70],"|",s[:140])
