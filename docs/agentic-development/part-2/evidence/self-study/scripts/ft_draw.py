import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Draw the follow-through set. Universe: every entry of kind recommendation or prediction in the
governance, whole and unbuilt ledgers. 'Summary' = in_synthesis true AND source file is the record's
top-level synthesis (listed below). All summary entries are taken; from the rest a seeded sample of 25.
Writes followthrough/drawn.tsv."""
import json, random
S = WORK
SUMMARY_FILES = {
 'audits/governance-2026-11/README.md','audits/governance-2026-12/README.md','audits/meta-2026-11/README.md',
 'audits/reading-2026-11/README.md','audits/retire-2026-11/README.md','roadmap/STATE-2026-10-26.md',
 'roadmap/STATE-2026-10-19.md','roadmap/reviews/process-460-bb1baf12.md',
 'audits/simpler-daemon-2026-12/README.md','audits/store-door-2026-12/README.md',
 'roadmap/briefs/hindsight-4-design.md','roadmap/briefs/hindsight.md','audits/hindsight-2026-12/README.md',
 'audits/assessment-6-5/README.md','audits/semantic-model-2026-11/README.md',
 'audits/whole-review-2026-11/NEXT.md','audits/whole-review-2026-11/PORTFOLIO.md','audits/whole-review-2026-11/README.md',
 'roadmap/LANGUAGE-RETROSPECTIVE-2026-11-09.md','roadmap/TEST-SHAPE.md'}
rows = []
for led in ['governance', 'whole', 'unbuilt']:
    for l in open(f'{SHARED}/claims/{led}/claims.jsonl'):
        r = json.loads(l)
        if r['kind'] in ('recommendation', 'prediction'):
            r['ledger'] = led; rows.append(r)
summ = [r for r in rows if r['in_synthesis'] and r['source'].split(':')[0] in SUMMARY_FILES]
rest = [r for r in rows if r not in summ]
random.seed(20261207)
samp = random.sample(rest, 25)
with open(f'{EVIDENCE}/self-study/followthrough/drawn.tsv', 'w') as f:
    f.write('stratum\tid\tkind\trecord\trecord_date\tsource\tcheck\tplain\n')
    for st, lst in (('summary', summ), ('sample', samp)):
        for r in lst:
            f.write('\t'.join([st, r['id'], r['kind'], r['record'], r['record_date'], r['source'],
                               r['check'].replace('\t', ' ').replace('\n', ' '), r['plain'].replace('\t', ' ').replace('\n', ' ')]) + '\n')
print('universe', len(rows), 'summary', len(summ), 'rest', len(rest), 'sampled', len(samp))
