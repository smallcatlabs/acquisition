"""For each governance layer, commits since the root swap (dc410581a..HEAD) that touch it, that touch
nothing else, and the lines added+deleted in it. Usage: layer_commits.py [rev-range]"""
import subprocess,sys,collections,re
R=sys.argv[1] if len(sys.argv)>1 else "dc410581a..HEAD"
L=[("AGENTS.md",r"^AGENTS\.md$"),("decisions/process",r"^decisions/process\.md$"),("decisions/areas",r"^decisions/(?!process)"),
("road file",r"^roadmap/README\.md$"),("roadmap/LEDGER",r"^roadmap/LEDGER\.md$"),("STATE files",r"^roadmap/STATE"),
("briefs",r"^roadmap/briefs/(?!TEMPLATE|REVIEW-P|BRIEF-R)"),("brief template+prompts",r"^roadmap/briefs/(TEMPLATE|REVIEW-P|BRIEF-R)"),("saved reviews",r"^roadmap/reviews/"),
("HISTORY",r"^HISTORY\.md$"),("GLOSSARY",r"^GLOSSARY\.md$"),("TESTING-NOTES",r"^TESTING-NOTES\.md$"),("REVIEW-CHECKLIST",r"^REVIEW-CHECKLIST\.md$"),
("RUN/SEAT ledgers",r"^(RUN|SEAT)-LEDGER\.md$"),("SURFACES",r"^SURFACES\.md$"),("skills",r"^\.claude/skills/"),("hooks",r"^\.githooks/|^tools/githooks-breakers|^tools/committer"),
("gate.sh",r"^tools/gate\.sh$"),("docs-check",r"^tools/(docs-check\.sh|road\.py)$"),("arch-check",r"^tools/arch-check\.sh$"),("bothy",r"^tools/bothy\.py$"),("trade-check",r"^tools/trade-check\.sh$"),
("breakers",r"^tools/.*breakers\.sh$"),("workflows",r"^\.github/workflows/"),("mutants",r"^\.cargo/mutants|^tools/mutants"),("audits",r"^audits/")]
L=[(n,re.compile(r)) for n,r in L]
o=subprocess.run(["git","log","--no-merges","--format=%x01%h","--numstat",R],capture_output=True,text=True).stdout.split("\x01")[1:]
t=collections.Counter();only=collections.Counter();ch=collections.Counter()
allgov=0
for c in o:
    fs=[x.split("\t",2) for x in c.strip().split("\n")[1:] if x.strip()]
    hit=[]
    for a,b,p in fs:
        m=[n for n,r in L if r.match(p)]; hit.append(m[0] if m else None)
        if m and a!="-": ch[m[0]]+=int(a)+int(b)
    s=set(hit)
    for n in s-{None}: t[n]+=1
    if len(s)==1 and None not in s: only[next(iter(s))]+=1
    if s and None not in s: allgov+=1
print("commits",len(o),"touching governance alone",allgov)
print("layer\ttouch\tonly\tlines churned")
for n,_ in L: print(n,t[n],only[n],ch[n],sep="\t")
