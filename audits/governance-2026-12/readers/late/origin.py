"""Which loop an issue says found it, by the first origin phrase in its body (keyword; ordered by position). trigger:ruling issues are left out.
origin.py [seed] prints the table, trigger:user's split, and a sample of 40 to check by hand."""
import json,re,collections,random,sys
I=json.load(open('/tmp/claude-1001/s/144213572588/scratchpad/issues/issues.json'))
P=[('owner',r"(?i)the owner's (sitting|feedback|report|morning|request|refresh)|the owner reported|owner, sitting|from the owner|owner's word at|the owner's words"),
('site sitting',r'(?i)the sittings? of 2026|sitting of 2026-\d\d-\d\d'),
('seat',r'(?i)(page|league|release|trade|answer-facts|readiness|blind|web|rerun)[ -](page )?seat|#228.s sitting|seat runs?\b'),
('cold review',r"(?i)found by (the|codex|this).{0,40}review|cold review|outside review|codex.s review|raised by .{0,30}review"),
('audit',r"(?i)meta review|whole-project review|registry census|audit|assessment|issue triage|cleanup sweep|investigation|re-measure"),
('build',r"(?i)found (by|while|building|in|when) .{0,40}(build|worker|builder|session|step|brief|fix|clos|design|diagnos|confirm)|raised by the|found building|met (while|in|at) "),
('CI or gate',r'(?i)gate \((linux|windows)\)|\bCI\b|weekly (mutation|mutants)|run \d{9,}|full gate|flake'),
('live run',r'(?i)run-ledger|live run|tracer')]
def origin(i):
    b=i['body']; best=None
    for n,r in P:
        m=re.search(r,b)
        if m and (best is None or m.start()<best[0]): best=(m.start(),n)
    return best[1] if best else 'says none'
X=[i for i in I if not any(l['name']=='trigger:ruling' for l in i['labels'])]
C=collections.Counter(map(origin,X)); print(len(X),C.most_common())
U=[i for i in X if any(l['name']=='trigger:user' for l in i['labels'])]
print('trigger:user',len(U),collections.Counter(map(origin,U)).most_common())
if len(sys.argv)>1:
    random.seed(int(sys.argv[1]))
    for i in random.sample(X,40): print(i['number'],origin(i),'|',i['title'][:90],'|',i['body'][:160].replace('\n',' '))
