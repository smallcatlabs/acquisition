import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Find repeated diagnoses across the four claims ledgers by topic regex. Prints, per topic, every entry
(any kind except recommendation) whose quote or plain matches, with record and date. Hand-reading follows."""
import json, re, sys
S = WORK
TOPICS = {
 'cap': r'(to the (byte|cap|wall|limit)|written to|at the cap|budget|byte (limit|cap)|within \d+ bytes|7,9\d\d|5,999|8,000)',
 'retire': r'(nothing (ever )?retire|never retired|none (ever )?retired|no(thing)? .{0,20}(apoptosis|drain)|only (ever )?(gain|grow)|none ever removed|only grows|grow(s|n)? back)',
 'review_adds': r'(review (can )?only add|only adds|loop only adds|more mechanism|guards grow guards)',
 'owner_removes': r'(only removal|removal (came|comes) (only )?from|from outside the loop|owner.{0,30}(only|sole).{0,20}remov)',
 'no_users': r'(no (outside )?users?\b|user base is one|nobody (but|outside)|no one outside|no outside (signal|use)|users? (it|we) do(es)? not have)',
 'gov_share': r'(touch(ed|es)? only (governance|markdown)|only governance|governance-only|governance documents)',
 'reading': r'(read(ing)? before .{0,20}(first )?edit|required reading|reading (path|list|bill)|KB .{0,20}before)',
}
rows = []
for led in ['governance', 'whole', 'unbuilt', 'part-one']:
    for l in open(f'{SHARED}/claims/{led}/claims.jsonl'):
        r = json.loads(l); r['ledger'] = led; r.setdefault('record', 'part-one'); r.setdefault('record_date', '2026-10-27'); rows.append(r)
for t, pat in TOPICS.items():
    p = re.compile(pat, re.I)
    hits = [r for r in rows if r['kind'] != 'recommendation' and (p.search(r['quote']) or p.search(r.get('plain', '')))]
    hits.sort(key=lambda r: (r.get('record_date') or '', r['id']))
    print(f'\n##### {t}: {len(hits)} entries, {len(set(h["record"] for h in hits))} records')
    for h in hits:
        print(f"{(h.get('record_date') or '')[:10]} {h['id']} [{h['kind']}] {h.get('plain','')[:170]}")
