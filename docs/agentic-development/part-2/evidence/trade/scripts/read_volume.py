# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Characters of tool results by category inside each sampled window (windows_hand.tsv, windows_qt.tsv), main
session file and its subagents (agent_filter as in split_hand.py; NONE windows skipped). What a session reads
lands in its context; this measures how much of what it read was rules and briefs, reviews, or code and output.
Categories by timeline.cat_tool. python3 -I read_volume.py -> read_volume.txt"""
import sys, json, csv, re
sys.path.insert(0, os.path.join(EVIDENCE, "trade/scripts"))
import timeline as T
C = os.path.join(EVIDENCE, "trade")
briefs = [json.loads(l) for l in open(os.path.join(os.environ["ACQ_TRANSCRIPTS"], "agent-briefs.jsonl"))]
G = {"read_rules": "rules+brief", "brief_write": "rules+brief", "read_review": "reviews", "review_wait": "reviews"}
agg = {}
for W in ("windows_hand.tsv", "windows_qt.tsv"):
    for r in csv.DictReader(open(C + "/" + W), delimiter="\t"):
        if r["agent_filter"] == "NONE": continue
        a, b = T.ts(r["start_utc"]), T.ts(r["end_utc"]); filt = r["agent_filter"]
        allowed = None
        if filt.startswith("AGENTID:"): allowed = {filt[8:]}
        elif filt:
            rx = re.compile(filt, re.I)
            allowed = {x.get("agent_id") for x in briefs if x.get("session", "").startswith(r["session"]) and x["kind"] == "subagent" and rx.search((x.get("description") or "") + " " + (x.get("prompt") or "")[:300])}
        for f in T.files_for(r["session"]):
            if f["agent"] and allowed is not None and f["agent"] not in allowed: continue
            tools = {}
            for line in open(f["path"], errors="replace"):
                try: rec = json.loads(line)
                except Exception: continue
                t = T.ts(rec.get("timestamp"))
                if t is None or t < a or t > b: continue
                if not f["agent"] and rec.get("sessionId") != f["sid"]: continue
                c = (rec.get("message") or {}).get("content")
                if not isinstance(c, list): continue
                for blk in c:
                    if not isinstance(blk, dict): continue
                    if blk.get("type") == "tool_use": tools[blk.get("id")] = T.cat_tool(blk.get("name"), blk.get("input"))
                    elif blk.get("type") == "tool_result":
                        cat = G.get(tools.get(blk.get("tool_use_id"), ""), "code, output, other")
                        side = "cpp" if r["side"] == "cpp" else r["side"]
                        agg.setdefault(side, {}); agg[side][cat] = agg[side].get(cat, 0) + len(json.dumps(blk.get("content")))
out = []
for s, d in agg.items():
    T_ = sum(d.values()); out.append(f"{s}: {T_/1e6:.2f} M chars of tool results; " + "; ".join(f"{k} {100*v/T_:.1f}%" for k, v in sorted(d.items())))
open(C + "/read_volume.txt", "w").write("\n".join(out) + "\n"); print("\n".join(out))
