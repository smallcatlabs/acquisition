# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Every top-level assistant text block (rust, 2026-10-27..2026-12-07) that puts something 'before alpha.2' /
'before the release', and whether the 400 characters around it give a compatibility reason (break, breaking,
compatib, can still (simply) change, while ... cheap, migration, format, key ... change, additive, users hold).
Counts distinct sessions and blocks; prints each with its context to before_release-output.txt. Regex rule, a lead."""
import json, re, collections
T = os.environ['ACQ_TRANSCRIPTS']
OUT = os.path.join(EVIDENCE, 'delivery/attack/before_release-output.txt')
P = re.compile(r'before (`?alpha\.?2`?|the release|it ships|release)', re.I)
COMPAT = re.compile(r'break|compatib|can still (simply )?(change|go)|while (the|a) \w+ (is|can) (still )?(cheap|change)|cheap|migrat|additiv|hold[s]? users|users to it', re.I)
blocks = []; seen = set()
for l in open(T + '/assistant-text.jsonl'):
    r = json.loads(l)
    if r.get('repository') != 'rust' or r.get('agent') or not ('2026-10-27' <= r['ts'][:10] <= '2026-12-07'): continue
    t = r['text']
    for m in P.finditer(t):
        ctx = t[max(0, m.start() - 250): m.end() + 150]
        key = (r['session'][:8], ctx[:80])
        if key in seen: continue
        seen.add(key)
        blocks.append((r['ts'][:16], r['session'][:8], bool(COMPAT.search(ctx)), ctx.replace('\n', ' ')))
        break
with open(OUT, 'w') as o:
    n = len(blocks); c = sum(1 for b in blocks if b[2])
    o.write('blocks placing something before the release: %d in %d sessions; with a compatibility reason nearby: %d\n' % (n, len({b[1] for b in blocks}), c))
    wk = collections.Counter(b[0][:10] for b in blocks)
    o.write('by date: %s\n\n' % sorted(wk.items()))
    for b in blocks: o.write('%s %s compat=%s :: %s\n---\n' % b)
print(open(OUT).read()[:600])
