import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""For each drawn follow-through item, print the quote, check, and the state of every issue (#N) and
ruling (C<n>) it names, from issues.tsv and the freeze tree. Aid for the hand-classing in ft_sheet.tsv."""
import csv, json, re, subprocess, sys
S = WORK
E = os.environ['ACQ_REPO']
iss = {r['number']: r for r in csv.DictReader(open(f'{SHARED}/github/issues.tsv'), delimiter='\t')}
q = {}
for led in ['governance', 'whole', 'unbuilt']:
    for l in open(f'{SHARED}/claims/{led}/claims.jsonl'):
        r = json.loads(l); q[r['id']] = r
retired = subprocess.run(['git', '-C', E, 'grep', '-h', '-E', r'^- \*?\*?C[0-9]+', '--', 'decisions/'], capture_output=True, text=True).stdout
lo, hi = int(sys.argv[1]), int(sys.argv[2])
rows = list(csv.DictReader(open(f'{EVIDENCE}/self-study/followthrough/drawn.tsv'), delimiter='\t'))
for i, d in enumerate(rows[lo:hi], lo):
    r = q[d['id']]
    txt = r['quote'] + ' ' + r['check']
    print(f"### {i} {d['stratum']} {d['id']} [{r['kind']}] {r['record_date']}")
    print('Q:', r['quote'][:420].replace('\n', ' '))
    print('CHECK:', r['check'][:300])
    for n in sorted(set(re.findall(r'#(\d{2,3})\b', txt)), key=int):
        x = iss.get(n)
        if x: print(f"  #{n} {x['state']} {x['state_reason']} {x['closed_at'][:10]} | {x['title'][:90]}")
    for c in sorted(set(re.findall(r'\bC(\d{2,3})\b', txt)), key=int):
        g = subprocess.run(['git', '-C', E, 'grep', '-c', '-E', rf'\*\*C{c} —|^- C{c}\b|C{c} —', '--', 'decisions/'], capture_output=True, text=True).stdout.strip()
        ret = 'RETIRED-LINE' if re.search(rf'^- C{c}\b', retired, re.M) else ''
        print(f'  C{c}: {g.replace(chr(10), " ")} {ret}')
