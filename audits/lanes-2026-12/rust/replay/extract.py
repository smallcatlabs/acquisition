#!/usr/bin/env python3
"""Reduce real journals and captures to times, statuses, policies and counts.

    python3 -I -B extract.py <out.tsv> <dataset-id>=<kind>:<path> ...

kind: `rust` (a daemon send journal: `ts` is the exchange's end) or `qt`
(a C++ app capture: `sent` and `received`). A Rust journal may carry
`skip=<other journal>`: lines also in that journal (same pid and ts) are
left out, so an overlapping log is not counted twice.

One row per request, tab-separated, and nothing else:
  dataset, seq, lifetime, policy, method, status, lo, hi, has_start,
  hits per window (comma), periods (comma), maxes (comma), restricted (comma),
  date_skew (received minus the Date header, seconds, or empty)
`lo`/`hi` are epoch seconds: for `qt` the request's sent and received
instants; for `rust` both are the end (the fit widens `lo` by a round
trip). No route, path, URL, account, body, header value or error text is
written: the policy name, the method, the status, the times and the
counts only. A policy name is kept only if it matches [a-z0-9-]+.
"""

import json
import re
import sys
from datetime import datetime, timezone
from email.utils import parsedate_to_datetime

SAFE = re.compile(r"^[a-z0-9][a-z0-9-]{0,60}$")


def epoch(s, naive_offset=0.0):
    d = datetime.fromisoformat(s.replace("Z", "+00:00"))
    if d.tzinfo is None:
        return d.replace(tzinfo=timezone.utc).timestamp() - naive_offset
    return d.timestamp()


def windows(headers):
    rules, limits = None, None
    for k, v in headers.items():
        if k.endswith("-state"):
            rules = [p.split(":") for p in str(v).split(",")]
        elif k.startswith("x-rate-limit-") and k not in ("x-rate-limit-policy", "x-rate-limit-rules"):
            limits = [p.split(":") for p in str(v).split(",")]
    if not rules:
        return None
    try:
        hits = [int(r[0]) for r in rules]
        periods = [int(r[1]) for r in rules]
        restricted = [int(r[2]) for r in rules]
        maxes = [int(l[0]) for l in limits] if limits and len(limits) == len(rules) else [0] * len(rules)
    except (ValueError, IndexError):
        return None
    return hits, periods, maxes, restricted


def policy_of(headers):
    p = headers.get("x-rate-limit-policy")
    return p if p and SAFE.match(p) else ("" if not p else "policy?")


def rows_rust(ds, path, skip):
    skipset = set()
    if skip:
        for l in open(skip):
            if l.strip():
                o = json.loads(l)
                skipset.add((o.get("pid"), o.get("ts")))
    lifetime, seq = 0, 0
    for l in open(path):
        if not l.strip():
            continue
        o = json.loads(l)
        if (o.get("pid"), o.get("ts")) in skipset:
            continue
        if o.get("event"):
            lifetime += 1
            continue
        seq += 1
        rate = o.get("rate") or {}
        hdr = o.get("headers") or {}
        w = windows(rate) or windows(hdr)
        t = epoch(o["ts"])
        skew = ""
        if hdr.get("date"):
            try:
                skew = f"{t - parsedate_to_datetime(hdr['date']).timestamp():.3f}"
            except (TypeError, ValueError):
                pass
        yield [ds, seq, lifetime, policy_of(rate) or policy_of(hdr), o.get("method") or "?",
               o.get("status") if o.get("status") is not None else "none",
               f"{t:.3f}", f"{t:.3f}", 0, w, skew]


def rows_qt(ds, path):
    raw = [json.loads(l) for l in open(path) if l.strip()]
    # A capture with naive times: find the zone from the Date header.
    naive = any("Z" not in (o.get("received") or "Z") and "+" not in (o.get("received") or "+") for o in raw)
    offset = 0.0
    if naive:
        diffs = []
        for o in raw:
            d = (o.get("headers") or {}).get("date")
            if d and o.get("received"):
                diffs.append(epoch(o["received"]) - parsedate_to_datetime(d).timestamp())
        diffs.sort()
        offset = round(diffs[len(diffs) // 2] / 900.0) * 900.0
    seq = 0
    for o in raw:
        seq += 1
        hdr = o.get("headers") or {}
        w = windows(hdr)
        hi = epoch(o["received"], offset)
        lo = epoch(o["sent"], offset) if o.get("sent") else hi
        method = "HEAD" if o.get("kind") == "head" else "GET"
        skew = ""
        if hdr.get("date"):
            skew = f"{hi - parsedate_to_datetime(hdr['date']).timestamp():.3f}"
        yield [ds, seq, 1, policy_of(hdr), method, o.get("status"), f"{lo:.3f}", f"{hi:.3f}",
               1 if o.get("sent") else 0, w, skew]


def main(out, specs):
    with open(out, "w") as f:
        f.write("dataset\tseq\tlifetime\tpolicy\tmethod\tstatus\tlo\thi\thas_start\thits\tperiods\tmaxes\trestricted\tdate_skew\n")
        for spec in specs:
            ds, rest = spec.split("=", 1)
            kind, path = rest.split(":", 1)
            skip = None
            if kind.startswith("rust,skip="):
                skip = kind.split("=", 1)[1].replace("\x00", "")
                kind = "rust"
            rows = rows_rust(ds, path, skip) if kind == "rust" else rows_qt(ds, path)
            for r in rows:
                w = r[9]
                cols = r[:9] + ([",".join(map(str, x)) for x in w] if w else ["", "", "", ""]) + [r[10]]
                f.write("\t".join(map(str, cols)) + "\n")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:])
