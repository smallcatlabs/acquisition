import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""A path rule for the case's 342 untied governance-only commits: a commit that adds or changes
roadmap/briefs/<name>.md or roadmap/reviews/<name>-<hash>.md (or <name>.md) is tied to the unit whose id is <name>
or the longest unit id that <name> starts with; else by an issue number in the subject that a unit's close closes.
Prints how many are tied and to which class. Reads git in $E read-only. Output: retie_paths-output.txt."""
import csv, re, subprocess, collections
E = os.environ['ACQ_REPO']
S = WORK; C = EVIDENCE + '/delivery'
sheet = {r['unit']: r['class'] for r in csv.DictReader(open(C + '/class-sheet.tsv'), delimiter='\t')}
iss = {}
for r in csv.DictReader(open(SHARED + '/steps/steps.tsv'), delimiter='\t'):
    for n in (r['closes_issues_subject'] + ';' + r['closes_issues_body_only']).split(';'):
        if n.strip(): iss.setdefault(n.strip(), r['step_id'])
rows = [r for r in csv.DictReader(open(C + '/commit-units.tsv'), delimiter='\t') if r['class'] == '(unassigned-governance)']
ids = sorted(sheet, key=len, reverse=True)
def unit_for(name):
    name = name.lower()
    for u in ids:
        if name == u.lower() or name.startswith(u.lower() + '-'): return u
    return None
res = collections.Counter(); how = collections.Counter()
for r in rows:
    files = subprocess.run(['git', '-C', E, 'show', '--name-only', '--format=', r['hash']], capture_output=True, text=True).stdout.split()
    u = None
    for f in files:
        m = re.match(r'roadmap/(briefs|reviews)/([^/]+)\.md$', f)
        if m:
            u = unit_for(m.group(2))
            if u: how['path'] += 1; break
    if not u:
        for n in re.findall(r'#(\d+)', r['subject']):
            if n in iss and iss[n] in sheet: u = iss[n]; how['issue'] += 1; break
    res[sheet[u] if u else 'untied'] += 1
txt = 'untied governance-only commits: %d\nre-tied by class: %s\nby rule: %s\n' % (len(rows), dict(res), dict(how))
open(C + '/attack/retie_paths-output.txt', 'w').write(txt); print(txt)
