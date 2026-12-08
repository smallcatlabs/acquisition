import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Class the C++ app's merged PRs, weeks W46-W50 (from 2026-11-09), by title prefix.
Rule: title starting fix/feat (with or without scope) -> 'fix/feat'; ci/build/docs/refactor/chore/test/deps/Bump -> 'internal';
other titles -> 'unprefixed' (read by hand: listed). This is a mechanical rule: a 'fix:' may be invisible to a player and an
unprefixed title may be a feature."""
import csv, re, collections
S = WORK
rows = [r for r in csv.DictReader(open(SHARED + '/github/qt-prs.tsv'), delimiter='\t') if r['merged_at'] and r['merged_at'] >= '2026-11-09']
c = collections.Counter(); un = []
for r in rows:
    t = r['title']
    if re.match(r'(fix|feat)(\(|:|!)', t, re.I): k = 'fix/feat'
    elif re.match(r'(ci|build|docs?|refactor|chore|test|tests|deps|bump|style|perf)(\(|:|\b)', t, re.I): k = 'internal'
    else: k = 'unprefixed'; un.append(t)
    c[k] += 1
print('merged PRs from 2026-11-09:', len(rows), dict(c))
for t in un: print('  U', t[:110])
