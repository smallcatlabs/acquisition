import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Draw 40 units (seed 5) from class-sheet.tsv for a second, blind reader; write the sheet without my class.
Output: blind-sample.tsv (unit, date, source, the close subject or ledger text) for the reader;
blind-key.tsv (unit, my class, my meets) kept apart for the comparison."""
import csv, random, re
C = os.path.join(EVIDENCE, 'delivery')
E = os.environ['ACQ_REPO']
rows = list(csv.DictReader(open(C + '/class-sheet.tsv'), delimiter='\t'))
random.seed(5)
s = random.sample(rows, 40)
msgs = open(C + '/close-messages.txt').read().split('=====')[1:]
led = open(E + '/roadmap/LEDGER.md').read().split('\n')
with open(C + '/blind-sample.tsv', 'w') as f, open(C + '/blind-key.tsv', 'w') as k:
    f.write('unit\tdate\ttext_for_reader\tyour_class\tyour_meets\tyour_reason\n')
    k.write('unit\tclass\tmeets\n')
    for r in s:
        if r['source'] == 'step':
            b = [m for m in msgs if re.search(r'^Step: ' + re.escape(r['unit']) + r'\s*$', m, re.M)][0]
            text = ' '.join(b.split('\n', 2)[1:2])
        else:
            ln = int(r['source'].split(':')[1]); text = led[ln - 1].split('|')[1].strip()[:400]
        f.write('%s\t%s\t%s\t\t\t\n' % (r['unit'], r['date'], text.replace('\t', ' ')))
        k.write('%s\t%s\t%s\n' % (r['unit'], r['class'], r['meets']))
print('drawn', len(s))
