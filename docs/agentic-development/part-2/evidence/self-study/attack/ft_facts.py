import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""For each drawn item in ft_half.tsv: issue states for #N, whether each C<n> is a live or retired ruling at
the freeze, whether named paths exist at the freeze. Writes ft_facts.txt."""
import csv, re, subprocess
E = os.environ['ACQ_REPO']
S = WORK
C = f'{EVIDENCE}/self-study'
iss = {r['number']: r for r in csv.DictReader(open(f'{SHARED}/github/issues.tsv'), delimiter='\t')}
dec = subprocess.run(['git', '-C', E, 'grep', '-n', '-E', r'^- \*\*C[0-9]+ |^- C[0-9]+[ :]', '--', 'decisions/', 'AGENTS.md'],
                     capture_output=True, text=True).stdout
live, retired = set(), set()
for l in dec.splitlines():
    m = re.search(r'C(\d+)', l.split(':', 2)[2])
    if not m: continue
    (live if '**C' in l else retired).add(m.group(1))
out = open(f'{C}/attack/ft_facts.txt', 'w')
for r in csv.DictReader(open(f'{C}/attack/ft_half.tsv'), delimiter='\t'):
    t = r['check'] + ' ' + r['plain']
    out.write(f"### {r['n']} {r['id']}\n  {r['plain'][:300]}\n  check: {r['check'][:200]}\n")
    for n in sorted(set(re.findall(r'#(\d+)', t))):
        i = iss.get(n)
        out.write(f"  #{n}: {i['state']} {i['state_reason']} closed {i['closed_at'][:10]} | {i['title'][:90]}\n" if i else f"  #{n}: not in issues.tsv\n")
    for n in sorted(set(re.findall(r'\bC(\d+)\b', t))):
        out.write(f"  C{n}: {'live' if n in live else 'retired' if n in retired else '?'}\n")
    for p in sorted(set(re.findall(r'[\w./-]+\.(?:md|rs|sh|py|toml)|crates/[\w-]+', t))):
        ok = subprocess.run(['git', '-C', E, 'cat-file', '-e', f'HEAD:{p}'], capture_output=True).returncode == 0
        out.write(f"  path {p}: {'exists' if ok else 'absent'}\n")
