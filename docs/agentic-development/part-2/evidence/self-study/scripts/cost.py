# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Cost per study. Owner clock hours = distinct UTC clock hours (YYYY-MM-DDTHH) holding at least one owner message
(typed, button or slash) in the study's sessions. Agent activity = sessions.tsv active_min_A (sum of gaps under
5 minutes in the top-level session) and active_min_A_with_subagents (union with its subagents' activity).
A session that also built things is counted whole and flagged."""
import csv, json, collections
S = WORK
STUDIES = [
 ('STATE-2026-10-26', ['c28d8ab7'], ''),
 ('roadmap growth + sweep', ['f65d62e6', '2544b40e'], 'sweep also wrote briefs'),
 ('TEST-SHAPE', ['5dbc7181'], ''),
 ('time-seam retrospective', ['8060322d'], ''),
 ('language retrospective', ['50800472'], ''),
 ('governance-2026-11', ['6683054c', 'b037e1fd'], 'b037e1fd also built governance tools'),
 ('assessment-6-5', ['d91a1af3', '8411ea53', '66354408'], 'd91a1af3 and 8411ea53 also did other work'),
 ('whole-project review', ['1cd3b531', 'ccff3a7d'], ''),
 ('meta (method) review', ['9e2e83d9', '95ab3efb'], '9e2e83d9 is the programme lead too'),
 ('reading audit', ['a3a8b0ec'], 'also built the trial changes'),
 ('retirement census', ['56553248'], ''),
 ('road cleanup', ['1df9ece3'], ''),
 ('hindsight', ['8ecbd0e7', 'bea9b5a0'], 'bea9b5a0 also built stages 0-2'),
 ('simpler-daemon-0', ['59f0c9e6'], ''),
 ('Faber / store as the door', ['2e813b8f'], ''),
 ('governance-2026-12', ['f5abb5a1'], 'also built process-470'),
]
sess = {r['session_id']: r for r in csv.DictReader(open(f'{os.environ['ACQ_TRANSCRIPTS']}/sessions.tsv'), delimiter='\t')}
msgs = [json.loads(l) for l in open(f'{os.environ['ACQ_TRANSCRIPTS']}/owner-messages.jsonl')]
# messages typed while a turn ran (queued_command, origin human), missing from the first corpus; from cases/rebuilds/queued.py
Q = [ln.split('|') for ln in open(f'{EVIDENCE}/self-study/cost/queued_ts.txt') if '|' in ln]
for ts, sid in Q:
    full_id = next(k for k in sess if k.startswith(sid.strip()))
    msgs.append({'session': full_id, 'ts': ts.strip(), 'kind': 'queued', 'repository': sess[full_id]['repository']})
def full(p):
    m = [k for k in sess if k.startswith(p)]
    return m
out = open(f'{EVIDENCE}/self-study/cost/cost.tsv', 'w')
out.write('study\tsessions\towner_clock_hours\towner_msgs_typed\towner_msgs_all_incl_queued\tactive_min_A\tactive_min_A_with_subagents\tsubagents_spawned\tmodels\tnote\n')
tot = collections.Counter()
allhours = set()
for name, prefs, note in STUDIES:
    ids = [k for p in prefs for k in full(p)]
    missing = [p for p in prefs if not full(p)]
    hrs = {m['ts'][:13] for m in msgs if m['session'] in ids}
    allhours |= hrs
    typed = sum(1 for m in msgs if m['session'] in ids and m['kind'] == 'typed')
    alln = sum(1 for m in msgs if m['session'] in ids)
    a = sum(float(sess[i]['active_min_A'] or 0) for i in ids)
    aw = sum(float(sess[i]['active_min_A_with_subagents'] or 0) for i in ids)
    sub = sum(int(sess[i]['subagents_spawned'] or 0) for i in ids)
    models = ';'.join(sorted({x for i in ids for x in sess[i]['models'].split(';') if x}))
    out.write(f"{name}\t{' '.join(i[:8] for i in ids)}{' MISSING:'+','.join(missing) if missing else ''}\t{len(hrs)}\t{typed}\t{alln}\t{a:.1f}\t{aw:.1f}\t{sub}\t{models}\t{note}\n")
    tot['hours'] += len(hrs); tot['A'] += a; tot['AW'] += aw; tot['typed'] += typed
out.write(f"TOTAL\t\t{tot['hours']} (distinct across studies {len(allhours)})\t{tot['typed']}\t\t{tot['A']:.1f}\t{tot['AW']:.1f}\t\t\t\n")
out.close()
# the owner's total clock hours over the same span, for scale
span = {m['ts'][:13] for m in msgs if m.get('repository') == 'rust' and '2026-10-26' <= m['ts'][:10] <= '2026-12-07'}
print('owner rust clock hours 2026-10-26..12-07:', len(span), '; study share', f"{len(allhours)/len(span):.0%}")
