"""The surprise detectors (b) and (c) of src/surprise.rs over the real
journals, as each client would have seen them: per dataset, per lifetime,
per policy (a lane), with only that lane's own sends in view.

Reads replay/real/events.tsv (extract.py's rows: no names, no ids, no
paths). Prints counts only.

usage: python3 -I -B surprise.py <events.tsv> [--delta 0.3] [--skew 0.25]

The grid: multiples of the fitted bucket (5 s first window, 60 s later;
the token policy's single window 5 s) of the client's clock, within
`skew` of the server's. An own send's arrival interval is [sent,
received] (Qt) or [end - delta, end] (Rust, which records the end only).
Counted: a GET or POST answered 2xx or 400 (the fit: 400s count), or with
no status (possibly). Surely counted, for (c): answered 2xx.
"""
import csv
import collections
import math
import sys


def arg(name, default):
    a = sys.argv
    return float(a[a.index(name) + 1]) if name in a else default


DELTA = arg("--delta", 0.3)
M = arg("--skew", 0.25)


def bucket(i):
    return 5.0 if i == 0 else 60.0


def detect(req, sends, hits, periods):
    """(b) above, (c) below, judged, per window. req and sends are dicts
    with start, end, counted, ok."""
    out = []
    for i, (h, p) in enumerate(zip(hits, periods)):
        b = bucket(i)
        n = round(p / b)
        early = lambda t: math.floor((t - M) / b)
        late = lambda t: math.floor((t + M) / b)
        own = 1 if req["counted"] else 0
        others = [s for s in sends if s is not req and s["counted"]]
        least = own + sum(
            1 for s in others
            if s["ok"] and s["end"] <= req["start"]
            and (early(s["start"]) + n) * b > req["end"] + M)
        most = own + sum(
            1 for s in others
            if s["start"] < req["end"]
            and (late(s["end"]) + n) * b > req["start"] - M)
        out.append((h > most, h < least, least >= 2))
    return out


def main():
    path = sys.argv[1]
    lanes = {}
    seen = set()
    # per source family and policy: reports, (b) trips, (b) trips in the
    # first longest period of the lifetime, (c) trips, judged by (c)
    tally = collections.defaultdict(lambda: collections.Counter())
    with open(path) as f:
        for r in csv.DictReader(f, delimiter="\t"):
            pol = r["policy"]
            if not pol:
                continue
            fam = "qt" if r["dataset"].startswith("Q") else "rust"
            key = (r["dataset"], r["lifetime"], pol)
            hi = float(r["hi"])
            lo = float(r["lo"]) if r["has_start"] == "1" else hi - DELTA
            st = r["status"]
            counted = r["method"] != "HEAD" and (st == "none" or st.startswith("2") or st == "400")
            ok = r["method"] != "HEAD" and st.startswith("2")
            s = {"start": lo, "end": hi, "counted": counted, "ok": ok}
            lane = lanes.setdefault(key, {"first": hi, "sends": []})
            sends = lane["sends"]
            sends.append(s)
            # keep the last 400 s of the lane
            while sends and sends[0]["end"] < hi - 400:
                sends.pop(0)
            if not r["hits"]:
                continue
            hits = [int(x) for x in r["hits"].split(",")]
            periods = [float(x) for x in r["periods"].split(",")]
            d = detect(s, sends, hits, periods)
            dk = (fam, r["hi"], r["method"], st, pol, r["hits"])
            if dk in seen:
                continue
            seen.add(dk)
            t = tally[(fam, pol)]
            t["reports"] += 1
            early_life = hi - lane["first"] < max(periods)
            for w, (above, below, judged) in enumerate(d):
                t[f"w{w} reports"] += 1
                t[f"w{w} (b) above"] += above
                t[f"w{w} (b) above, first period of the lifetime"] += above and early_life
                t[f"w{w} (c) below"] += below
                t[f"w{w} judged by (c)"] += judged
    print(f"arrival uncertainty (Rust, end only) {DELTA} s; skew {M} s")
    for (fam, pol), t in sorted(tally.items()):
        print(f"{fam:5} {pol}: {t['reports']} distinct reports")
        for w in range(2):
            if t[f"w{w} reports"] == 0:
                continue
            print(
                f"   window {w}: (c) below {t[f'w{w} (c) below']}, judged by (c) {t[f'w{w} judged by (c)']} "
                f"(cannot judge {t[f'w{w} reports'] - t[f'w{w} judged by (c)']}); "
                f"(b) above {t[f'w{w} (b) above']} "
                f"(of which in the first longest period of a lifetime {t[f'w{w} (b) above, first period of the lifetime']})")


main()
