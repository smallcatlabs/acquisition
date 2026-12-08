import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Draw a seeded sub-sample of 20 of the 40 blind units for the breaker's own blind pass.
Reads only blind-sample.tsv (no marks). Output: my-blind-sheet.tsv (unit, date, text, blank columns)."""
import csv, random
C = os.path.join(EVIDENCE, 'delivery')
rows = list(csv.DictReader(open(C + '/blind-sample.tsv'), delimiter='\t'))
random.seed(20261207)
s = sorted(random.sample(rows, 20), key=lambda r: r['date'])
with open(C + '/attack/my-blind-sheet.tsv', 'w') as f:
    f.write('unit\tdate\ttext_for_reader\n')
    for r in s:
        f.write('%s\t%s\t%s\n' % (r['unit'], r['date'], r['text_for_reader']))
print(len(s))
