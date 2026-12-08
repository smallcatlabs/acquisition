import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Seeded sample of 60 closed steps from steps.tsv, and per step: rounds (saved build+fix answers),
later-round (round>=2) P1 and P2 from reviews.tsv, and the close commit's 'Done-when' lines for hand-classing."""
import csv, random, subprocess, re
S = WORK
E = os.environ['ACQ_REPO']
steps = list(csv.DictReader(open(f'{SHARED}/steps/steps.tsv'), delimiter='\t'))
random.seed(60)
samp = random.sample(steps, 60)
if not any(s['step_id'] == 'trade-rows' for s in samp):
    samp.append(next(s for s in steps if s['step_id'] == 'trade-rows'))  # the ready counter-case, added, flagged
revs = list(csv.DictReader(open(f'{SHARED}/steps/reviews.tsv'), delimiter='\t'))
out = open(f'{EVIDENCE}/self-study/steps/drawn.tsv', 'w')
out.write('step_id\tadded\tclose_commit\tclose_date\trounds\tlater_P1\tlater_P2\tr1_P1\tr1_P2\tbrief_reviews\tsubject\n')
ctx = open(f'{EVIDENCE}/self-study/steps/context.txt', 'w')
for s in samp:
    sid = s['step_id']
    mine = [r for r in revs if r['key'] == sid and r['kind'] == 'answer' and r['reviews'] in ('build', 'fixes')]
    lp1 = sum(int(r['P1'] or 0) for r in mine if r['round'] and int(r['round']) >= 2)
    lp2 = sum(int(r['P2'] or 0) for r in mine if r['round'] and int(r['round']) >= 2)
    r1p1 = sum(int(r['P1'] or 0) for r in mine if r['round'] == '1')
    r1p2 = sum(int(r['P2'] or 0) for r in mine if r['round'] == '1')
    added = 'counter-case' if sid == 'trade-rows' and samp.index(s) == 60 else 'drawn'
    out.write('\t'.join([sid, added, s['close_commit'], s['close_date'], s['review_answers_build_and_fixes'], str(lp1), str(lp2), str(r1p1), str(r1p2), s['brief_reviews'], s['subject'][:200]]) + '\n')
    body = subprocess.run(['git', '-C', E, 'log', '-1', '--format=%B', s['close_commit']], capture_output=True, text=True).stdout
    m = re.search(r'(?is)done[- ]when.*?(?=\n\n[A-Z]|\Z)', body)
    ctx.write(f"### {sid} | {s['subject'][:160]}\n{(m.group(0) if m else body[:600])[:900]}\n\n")
print(len(samp))
