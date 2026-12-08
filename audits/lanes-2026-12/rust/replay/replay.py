#!/usr/bin/env python3
"""Replay recorded send journals against the server model's assumptions.

    python3 -I -B replay.py --verifier <tracer-verify.py> [--label mock|live] <out dir> <journal>...
    python3 -I -B replay.py --repo <repo root> <out dir>

The first form reads the journals named, from any machine, in the order
given, and indexes them J01... The second finds every `runs/**/sends.jsonl`
under the repo, in path order, and takes `tools/tracer-verify.py` from it.
A journal under a `mock` directory is labelled mock. Any other journal is
labelled `--label`, or `unlabelled` if none is given.

Lifetimes are read with `read_lifetimes`, and each report's windows with
`reported_rules` and `bucket`, from `tracer-verify.py`. That file is
loaded from its path, read-only, and no bytecode is written.

Privacy: no output carries an account, character, league, stash or item
name or id, a token, a URL path, a body or an error text. A route is cut
to its family (the part before `@`) and kept only if it is lower-case
letters, digits, `-` and `/`; otherwise it is printed as `route?`. Times
are seconds from the journal's first line.

A journal line is written at its exchange's END and carries no start
(lanes-0.md, "The replay says what it can see"), and a report is a total.
Each check in `summary.txt` says whether it is exact, bounded, or cannot
be made.
"""

import importlib.util
import json
import os
import re
import sys
from datetime import datetime

sys.dont_write_bytecode = True

SAFE_FAMILY = re.compile(r"^[a-z0-9][a-z0-9/-]{0,40}$")


def load_verifier(path):
    spec = importlib.util.spec_from_file_location("tracer_verify", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def family(route):
    fam = (route or "").split("@", 1)[0]
    return fam if SAFE_FAMILY.match(fam) else "route?"


def safe_policy(name):
    return name if name and SAFE_FAMILY.match(name) else "policy?"


def repo_journals(root):
    found = []
    for d, _, files in os.walk(os.path.join(root, "runs")):
        if "sends.jsonl" in files:
            found.append(os.path.join(d, "sends.jsonl"))
    return sorted(found)


class Report:
    def __init__(self, n, t, method, status, counted, rules):
        self.n, self.t, self.method, self.status, self.counted = n, t, method, status, counted
        self.rules = rules  # [(hits, period, restricted, index)]

    def hits(self):
        return [h for h, _, _, _ in self.rules]


def new_summary():
    return {
        "lines": {"mock": 0, "live": 0, "unlabelled": 0},
        "journals": {"mock": 0, "live": 0, "unlabelled": 0},
        "sends": 0, "lifetimes": 0, "counted": {}, "heads": {}, "statuses": {},
        "policies": {}, "longest": (0.0, "-"),
        "c1_pairs": 0, "c1_ok": 0, "c1_bad": [],
        "c2_pairs": 0, "c2_ok": 0, "c2_bad": [], "c2_after": 0, "c2_after_ok": 0, "c2_after_bad": [],
        "c3_falls": [], "c3_gap": (0.0, "-"), "c3_resets": [],
        "c4_shared": [],
        "c5_non2xx": [], "c5_no_report": [], "c5_after": [],
        "c6_checked": 0, "c6_above": [],
        "c7_sends": 0, "c7_under": [], "c7_over": {},
    }


def replay(tv, jid, path, label, out_dir, S):
    with open(path) as f:
        raw = [json.loads(x) for x in f if x.strip()]
    S["lines"][label] += len(raw)
    S["journals"][label] += 1
    t0 = datetime.fromisoformat(raw[0]["ts"].replace("Z", "+00:00"))

    def rel(o):
        return (datetime.fromisoformat(o["ts"].replace("Z", "+00:00")) - t0).total_seconds()

    sends_numbered = iter([(n, o) for n, o in enumerate(raw, 1) if o.get("event") != "open"])
    lifetimes = tv.read_lifetimes(path, 0)
    S["lifetimes"] += len(lifetimes)
    out = [f"{jid} [{label} traffic]: {len(raw)} lines, {len(lifetimes)} lifetimes"]
    prev_lifetime_last = {}
    for li, lt in enumerate(lifetimes, 1):
        sends = [next(sends_numbered) for _ in lt["sends"]]
        if sends:
            span = rel(sends[-1][1]) - rel(sends[0][1])
            if span > S["longest"][0]:
                S["longest"] = (span, f"{jid} lifetime {li}")
        out.append(f"  lifetime {li}: {len(sends)} sends")
        last, pending, own, fams, fam_policy = {}, {}, {}, {}, {}
        unreported_since = {}  # policy -> list of (line, status) answered without a report since `last`
        for n, o in sends:
            S["sends"] += 1
            m, fam, st = o.get("method"), family(o.get("route")), o.get("status")
            key = f"{m} {st}"
            S["statuses"][key] = S["statuses"].get(key, 0) + 1
            t = rel(o)
            rate = o.get("rate") or {}
            rules = tv.reported_rules(rate)
            policy = safe_policy(rate.get("x-rate-limit-policy")) if rate.get("x-rate-limit-policy") else None
            counted = bool(o.get("counted")) and m != "HEAD"
            ok2xx = st is not None and 200 <= st < 300 and not o.get("error")
            tag = f"line {n:4d} t={t:9.3f} {m or '?':4s} {fam:15s} {st} counted={int(bool(o.get('counted')))}"
            if not ok2xx:
                S["c5_non2xx"].append(f"{jid} line {n}: {m} {fam} status {st}{' (transport error)' if o.get('error') else ''}")
            if not policy or not rules:
                p = fam_policy.get(fam)
                if counted and p:
                    pending[p] = pending.get(p, 0) + 1
                    unreported_since.setdefault(p, []).append((n, st))
                    own.setdefault(p, []).append(t)
                if counted:
                    S["c5_no_report"].append(f"{jid} line {n}: {m} {fam} status {st}, no usable state header"
                                             + (f" (route known as {p})" if p else " (no policy known for the route)"))
                out.append(f"    {tag}  no report")
                continue
            fam_policy[fam] = policy
            rep = Report(n, t, m, st, counted, rules)
            S["policies"].setdefault(policy, set()).add(fam)
            fams.setdefault(policy, set()).add(fam)
            if counted:
                S["counted"][policy] = S["counted"].get(policy, 0) + 1
            if m == "HEAD":
                S["heads"][policy] = S["heads"].get(policy, 0) + 1
            note = ""
            prev = last.get(policy)
            if prev is not None and len(prev.hits()) == len(rep.hits()):
                ph, h = prev.hits(), rep.hits()
                gap = t - prev.t
                if gap > S["c3_gap"][0]:
                    S["c3_gap"] = (gap, f"{jid} lines {prev.n}->{n} ({policy})")
                quiet = not pending.get(policy)
                step = [b - a for a, b in zip(ph, h)]
                if counted and prev.method != "HEAD" and quiet:
                    S["c1_pairs"] += 1
                    if all(x == 1 for x in step):
                        S["c1_ok"] += 1
                    else:
                        S["c1_bad"].append(f"{jid} lines {prev.n}->{n} {policy}: {ph} -> {h} after {gap:.3f} s")
                if counted and prev.method == "HEAD" and quiet:
                    S["c2_pairs"] += 1
                    if all(x == 1 for x in step):
                        S["c2_ok"] += 1
                    else:
                        S["c2_bad"].append(f"{jid} lines {prev.n}->{n} {policy}: HEAD {ph} -> {h} after {gap:.3f} s")
                if m == "HEAD" and quiet:
                    S["c2_after"] += 1
                    if all(x <= 0 for x in step):
                        S["c2_after_ok"] += 1
                    else:
                        S["c2_after_bad"].append(f"{jid} lines {prev.n}->{n} {policy}: {ph} -> HEAD {h} after {gap:.3f} s")
                if not (200 <= (prev.status or 0) < 300):
                    S["c5_after"].append(f"{jid} lines {prev.n}->{n} {policy}: after a {prev.status} the count went {ph} -> {h} ({m} {st})")
                if not (200 <= (st or 0) < 300):
                    S["c5_after"].append(f"{jid} lines {prev.n}->{n} {policy}: a {st} reported {ph} -> {h} (a step of one reads: it counted itself)")
                for p_line, p_st in unreported_since.get(policy, []):
                    S["c5_after"].append(f"{jid} line {p_line} ({p_st}, no report) between lines {prev.n} and {n} on {policy}: {ph} -> {h} ({m} {st})")
                # Check 3: a fall, with the ages (from the ends) of the own
                # hits that may have left: oldest first, as many as fell.
                for w, (a, b) in enumerate(zip(ph, h)):
                    expected = a + (1 if counted else 0) + pending.get(policy, 0)
                    if b < expected:
                        gone = expected - b
                        mine = sorted(own.get(policy, []))[:gone]
                        ages = ", ".join(f"({prev.t - s:.3f}, {t - s:.3f}]" for s in mine) or "none of ours"
                        S["c3_falls"].append(f"{jid} lines {prev.n}->{n} {policy} window {w} (period {rules[w][1]} s): "
                                             f"{gone} left; age at leaving, from the send's end: {ages}")
                # Check 7: rule 1's count before this send vs the server's.
                if counted:
                    model = [x + pending.get(policy, 0) for x in ph]
                    S["c7_sends"] += 1
                    for w in range(len(h)):
                        d = model[w] - (h[w] - 1)
                        if d < 0:
                            S["c7_under"].append(f"{jid} line {n} {policy} window {w}: count {model[w]} < server {h[w] - 1}")
                        else:
                            S["c7_over"][d] = S["c7_over"].get(d, 0) + 1
                note = f"  {ph} -> {h}"
            else:
                old = prev_lifetime_last.get(policy)
                note = f"  first in lifetime: {rep.hits()}"
                if old is not None and any(a > b for a, b in zip(old.hits(), rep.hits())):
                    S["c3_resets"].append(f"{jid} line {n} {policy}: {old.hits()} at line {old.n} -> {rep.hits()} after {t - old.t:.3f} s, across a restart")
            if counted:
                own.setdefault(policy, []).append(t)
            S["c6_checked"] += 1
            for hits, period, _, w in rules:
                mine = sum(1 for s in own.get(policy, []) if t - s <= period + tv.bucket(w))
                if hits > mine:
                    S["c6_above"].append(f"{jid} line {n} {policy} window {w}: reported {hits}, own counted sends within {period}+{tv.bucket(w)} s: {mine}")
            restricted = [r for _, _, r, _ in rules if r]
            if restricted:
                note += f"  restricted {restricted}"
            out.append(f"    {tag}  {policy}{note}")
            last[policy] = rep
            pending[policy] = 0
            unreported_since[policy] = []
        for p, fs in fams.items():
            if len(fs) > 1:
                S["c4_shared"].append(f"{jid} lifetime {li}: {p} reported by {sorted(fs)}")
        prev_lifetime_last.update(last)
    with open(os.path.join(out_dir, f"{jid}.txt"), "w") as f:
        f.write("\n".join(out) + "\n")


def lst(x):
    return "none" if not x else "\n    " + "\n    ".join(x)


def write_summary(S, out_dir):
    real = S["lines"]["live"]
    lines = [
        f"traffic: mock {S['journals']['mock']} journals / {S['lines']['mock']} lines; "
        f"live {S['journals']['live']} / {S['lines']['live']}; unlabelled {S['journals']['unlabelled']} / {S['lines']['unlabelled']}",
        ("COVERAGE OF REAL (GGG) TRAFFIC: ZERO LINES. Every verdict below is the mock's: a mock journal "
         "agreeing with an assumption shows only that the mock was written to it." if real == 0 and S["lines"]["unlabelled"] == 0
         else f"real-traffic lines: {real} (unlabelled: {S['lines']['unlabelled']}, read as unknown provenance)"),
        f"sends {S['sends']}; lifetimes {S['lifetimes']}; longest lifetime, first to last send: {S['longest'][0]:.3f} s ({S['longest'][1]})",
        f"counted sends by policy: {dict(sorted(S['counted'].items()))}",
        f"HEADs by policy: {dict(sorted(S['heads'].items()))}",
        f"statuses: {dict(sorted(S['statuses'].items()))}",
        f"route families reporting each policy: { {k: sorted(v) for k, v in sorted(S['policies'].items())} }",
        "",
        f"1 post-increment (N25/S7) [bounded: no start in a line]: {S['c1_pairs']} counted->counted pairs with nothing between on the policy, "
        f"{S['c1_ok']} step by exactly one in every window; not: {lst(S['c1_bad'])}",
        f"2 HEAD uncounted (N24/S8) [bounded]: HEAD->counted {S['c2_pairs']} pairs, {S['c2_ok']} step by one; not: {lst(S['c2_bad'])}",
        f"  any->HEAD {S['c2_after']} pairs, {S['c2_after_ok']} not higher (lower is a hit leaving, check 3); higher (a counted HEAD, or a foreign hit: these lines cannot tell): {lst(S['c2_after_bad'])}",
        f"3 expiry (S3/S4/S5) [bounded by the gap between reports and the unknown start]: falls within a lifetime: {lst(S['c3_falls'])}",
        f"  longest gap between two reports on one policy in a lifetime: {S['c3_gap'][0]:.3f} s ({S['c3_gap'][1]})",
        f"  counts lower across a restart: {lst(S['c3_resets'])}",
        f"4 shared counter (N6/S1) [exact if two families interleave]: {lst(S['c4_shared'])}",
        f"5 not 2xx: {lst(S['c5_non2xx'])}",
        f"  counted without a usable report: {lst(S['c5_no_report'])}",
        f"  the count across a non-2xx or an unreported answer (S10/S11) [bounded: a hit may leave meanwhile]: {lst(S['c5_after'])}",
        f"6 foreign (N23) [bounded: own sends dated at their end]: {S['c6_checked']} reports; above own sends in window+bucket (a foreign hit, a counted HEAD, or a hit outliving period+bucket, which would contradict S5): {lst(S['c6_above'])}",
        f"7 rule 1's count [bounded: start order taken as journal order]: {S['c7_sends']} counted sends after a report on their policy; "
        f"under-counts: {lst(S['c7_under'])}; over-count per window (count - server's count before the send), histogram {dict(sorted(S['c7_over'].items()))}",
    ]
    with open(os.path.join(out_dir, "summary.txt"), "w") as f:
        f.write("\n".join(lines) + "\n")
    print("\n".join(lines))


def main(argv):
    args = list(argv)
    verifier, label, repo = None, None, None
    while args and args[0].startswith("--"):
        flag = args.pop(0)
        if flag == "--verifier":
            verifier = args.pop(0)
        elif flag == "--label":
            label = args.pop(0)
            if label not in ("mock", "live"):
                sys.exit("--label is mock or live")
        elif flag == "--repo":
            repo = args.pop(0)
        else:
            sys.exit(__doc__)
    if not args:
        sys.exit(__doc__)
    out_dir, paths = args[0], args[1:]
    if repo:
        verifier = verifier or os.path.join(repo, "tools", "tracer-verify.py")
        paths = paths or repo_journals(repo)
    if not verifier or not paths:
        sys.exit(__doc__)
    tv = load_verifier(verifier)
    os.makedirs(out_dir, exist_ok=True)
    S = new_summary()
    index = ["journal\ttraffic\trun directory (relative to the repo, or the file's directory name)"]
    for j, path in enumerate(paths, 1):
        jid = f"J{j:02d}"
        parts = os.path.normpath(path).split(os.sep)
        kind = "mock" if "mock" in parts[:-1] else (label or "unlabelled")
        where = os.path.relpath(os.path.dirname(path), repo) if repo else os.path.basename(os.path.dirname(os.path.abspath(path)))
        index.append(f"{jid}\t{kind}\t{where}")
        replay(tv, jid, path, kind, out_dir, S)
    with open(os.path.join(out_dir, "index.tsv"), "w") as f:
        f.write("\n".join(index) + "\n")
    write_summary(S, out_dir)


if __name__ == "__main__":
    main(sys.argv[1:])
