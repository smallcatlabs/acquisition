#!/usr/bin/env python3
"""A synthetic journal that reaches the branches the mock journals do not,
replayed and checked:

    python3 -I -B selftest.py <tracer-verify.py>

Lines are invented (route `stash@A#1`, no real value). One lifetime on
stash-request-limit (15:10:60, 30:300:300):
  - a HEAD (0), three GETs (1, 2, 3): post-increment;
  - a HEAD 14 s after the first GET: 2, one hit left the 10 s window;
  - a GET answered 503 without headers, then a GET reporting 5 in the
    300 s window (4 sent and counted, so the 503 was counted);
  - a GET on a second family reporting the same policy (shared counter);
  - a HEAD reporting one more than our sends (a foreign hit);
  - a 429 whose report shows the restriction.
"""

import json
import os
import subprocess
import sys
import tempfile
from datetime import datetime, timedelta

BASE = datetime.fromisoformat("2026-01-01T00:00:00+00:00")


def at(s):
    return (BASE + timedelta(seconds=s)).strftime("%Y-%m-%dT%H:%M:%S.%f")[:-3] + "Z"


def line(t, m, route, st, state=None, counted=True, restricted=0):
    rate = {}
    if state is not None:
        rate = {"x-rate-limit-policy": "stash-request-limit", "x-rate-limit-rules": "Account",
                "x-rate-limit-account": "15:10:60,30:300:300",
                "x-rate-limit-account-state": f"{state[0]}:10:{restricted},{state[1]}:300:{restricted}"}
    return {"ts": at(t), "pid": 1, "method": m, "route": route, "path": "/x", "status": st,
            "error": None, "ok": 200 <= st < 300, "counted": counted, "rate": rate, "wait_ms": 0}


def main(verifier):
    lines = [{"event": "open", "pid": 1, "contract": "x", "daemon": "y", "clock": "system", "ts": at(0)},
             line(0.1, "HEAD", "stash@A#1", 204, (0, 0), counted=False),
             line(1.0, "GET", "stash@A#1", 200, (1, 1)),
             line(2.0, "GET", "stash@A#1", 200, (2, 2)),
             line(8.0, "GET", "stash@A#1", 200, (3, 3)),
             line(15.0, "HEAD", "stash@A#1", 204, (2, 3), counted=False),
             line(15.5, "GET", "stash@A#1", 503, None),
             line(16.0, "GET", "stash@A#1", 200, (4, 5)),
             line(16.5, "GET", "stash-other@A#1", 200, (5, 6)),
             line(17.0, "HEAD", "stash@A#1", 204, (6, 7), counted=False),
             line(17.5, "GET", "stash@A#1", 429, (7, 8), restricted=60)]
    want = ["3 step by exactly one", "lines 9->10 stash-request-limit: [5, 6] -> HEAD [6, 7]", "falls within a lifetime: \n    J01 lines 5->6",
            "line 7 (503, no report) between lines 6 and 8", "reported by ['stash', 'stash-other']",
            "J01 line 10 stash-request-limit window 0: reported 6", "lines 10->11 stash-request-limit: a 429 reported [6, 7] -> [7, 8]", "restricted [60, 60]"]
    with tempfile.TemporaryDirectory() as d:
        j = os.path.join(d, "sends.jsonl")
        with open(j, "w") as f:
            f.write("\n".join(json.dumps(x) for x in lines) + "\n")
        out = os.path.join(d, "out")
        here = os.path.dirname(os.path.abspath(__file__))
        r = subprocess.run([sys.executable, "-I", "-B", os.path.join(here, "replay.py"), "--verifier", verifier,
                            "--label", "live", out, j], capture_output=True, text=True)
        text = r.stdout + open(os.path.join(out, "J01.txt")).read()
        print(text)
        missing = [w for w in want if w not in text]
        print("self-test", "green" if r.returncode == 0 and not missing else f"RED, missing {missing}")
        return not missing and r.returncode == 0


if __name__ == "__main__":
    sys.exit(0 if main(sys.argv[1]) else 1)
