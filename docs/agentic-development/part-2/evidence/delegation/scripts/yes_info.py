# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""What his replies to asks look like, by period (P1 < 11-10T04:00Z <= P2 < 11-26T16:49Z <= P3), over every Rust ask episode with a reply.
reply class: button (kind button); plain-yes (typed, <= 60 chars, starts with yes/ok/go/approved/agreed/sure/push/start/launch/build/do it/proceed/continue/confirmed, no '?');
question-back (typed and contains '?'); other-typed (anything else: redirections, conditions, information).
Also: share of button and plain-yes replies sent within 60 s, and median seconds.
Run: python3 -I scripts/yes_info.py > yes_info.txt"""
import json, re, statistics, collections
eps = json.load(open("ask_episodes.json"))
YES = re.compile(r"^\s*(yes|yep|ok|okay|go|approved?|agreed?|i agree|sure|push|start|launch|build|do it|proceed|continue|confirmed|resume|accept)", re.I)
def period(ts): return "P1" if ts < "2026-11-10T04:00" else ("P2" if ts < "2026-11-26T16:49" else "P3")
c = collections.defaultdict(collections.Counter); fast = collections.defaultdict(list)
for e in eps:
    if e["ts"] < "2026-10-27" or not e.get("next_owner_message"): continue
    k, txt, d = e.get("next_owner_kind"), e["next_owner_message"], e.get("delay_s")
    if k == "button": cl = "button"
    elif k == "typed" and len(txt) <= 60 and YES.match(txt) and "?" not in txt: cl = "plain-yes"
    elif k == "typed" and "?" in txt: cl = "question-back"
    elif k == "typed": cl = "other-typed"
    else: cl = "other-kind"
    p = period(e["ts"]); c[p][cl] += 1
    if cl in ("button", "plain-yes") and d is not None: fast[p].append(d)
for p in sorted(c):
    n = sum(c[p].values())
    print(p, n, "  ".join(f"{k} {v} ({v/n:.0%})" for k, v in sorted(c[p].items())))
    f = fast[p]; print("   yes-like replies: n", len(f), "within 60 s:", sum(1 for x in f if x <= 60), f"({sum(1 for x in f if x <= 60)/len(f):.0%})", "median s", statistics.median(f))
