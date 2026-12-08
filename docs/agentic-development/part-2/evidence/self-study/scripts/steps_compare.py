import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Compare review rounds and later-round P1/P2 across judge classes of the step sample.
O = an outside measurement judged it; T = tests (written in the step, or existing); R = readings only; X = decision close (excluded)."""
import csv, statistics as st
D = os.path.join(EVIDENCE, 'self-study/steps')
dr = {r['step_id']: r for r in csv.DictReader(open(f'{D}/drawn.tsv'), delimiter='\t')}
sh = list(csv.DictReader(open(f'{D}/sheet.tsv'), delimiter='\t'))
assert set(dr) == {s['step_id'] for s in sh}, set(dr) ^ {s['step_id'] for s in sh}
for drop_counter in (False, True):
    print('== excluding trade-rows (counter-case added by hand)' if drop_counter else '== all 61')
    for c in 'OTRX':
        rows = [dr[s['step_id']] for s in sh if s['class'] == c and not (drop_counter and s['step_id'] == 'trade-rows')]
        if not rows: continue
        rd = [int(r['rounds']) for r in rows]
        lp = [int(r['later_P1']) + int(r['later_P2']) for r in rows]
        r1 = [int(r['r1_P1']) + int(r['r1_P2']) for r in rows]
        print(f"{c} n={len(rows)} rounds mean={st.mean(rd):.2f} median={st.median(rd)} 3+={sum(x>=3 for x in rd)} "
              f"0={sum(x==0 for x in rd)} | r1 P1+P2 mean={st.mean(r1):.2f} | later P1+P2 total={sum(lp)} steps_with_any={sum(x>0 for x in lp)}")
