# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""For each look, print the first top-level assistant text block of >= 1500 chars after the opener
(the first answer), cut at 2200 chars, WITHOUT the investigator's table. Output: first_answers.txt.
Rule for my classing (written before reading this output): see attack.md, 'Blind re-class of the 17'."""
import json
S = WORK
LOOKS = [(1,'c28d8ab7','2026-10-26T20:44'),(2,'2544b40e','2026-10-28T12:34'),(3,'5dbc7181','2026-10-30T02:19'),
 (4,'8060322d','2026-11-01T19:57'),(5,'50800472','2026-11-09T13:36'),(7,'b037e1fd','2026-11-10T02:41'),
 (8,'66354408','2026-11-19'),(9,'1cd3b531','2026-11-25T05:14'),(10,'9e2e83d9','2026-11-25T22:30'),
 (10,'95ab3efb','2026-11-2'),(11,'a3a8b0ec','2026-11-27T03:32'),(12,'56553248','2026-11-2'),(13,'1df9ece3','2026-11-28T22:43'),
 (14,'8ecbd0e7','2026-12-03T03:14'),(15,'59f0c9e6','2026-12-05T23:28'),(16,'2e813b8f','2026-12-06T19:49'),
 (17,'f5abb5a1','2026-12-07T02:10')]
txt = [json.loads(l) for l in open(f'{os.environ['ACQ_TRANSCRIPTS']}/assistant-text.jsonl')]
out = open(f'{EVIDENCE}/self-study/attack/first_answers.txt', 'w')
for row, sess, t in LOOKS:
    c = sorted([m for m in txt if m.get('session','').startswith(sess) and not m.get('agent')
                and m['ts'] >= t and len(m.get('text','')) >= 1500], key=lambda m: m['ts'])
    out.write(f'##### row {row} {sess}\n')
    if c: out.write(c[0]['ts'][:19] + '\n' + c[0]['text'][:2200].replace('made by <a name withheld>, ', 'made by its author, ') + '\n')  # no private names
    else: out.write('(none)\n')
