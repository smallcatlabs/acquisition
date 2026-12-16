#!/usr/bin/env python3
"""The tracer rung's journal verifier (RUN-LEDGER.md, the tracer rows),
called by tools/tracer-rung.sh after the wire phases:

    tracer-verify.py <journal> <byte offset> <cycles.tsv> <login lifetimes 0|1>
                     <closed cycle or 0> <live|mock> [realm] [brief]

`brief` prints one line per lifetime (send totals, probe verdicts, the
limiter holds seen per route) instead of one line per send — the
terminal form; the driver keeps the per-send form in summary.txt.

    tracer-verify.py --cycle <journal> <byte offset> <row>

judges one cycle as it ends, the driver's question (`judge_one`): the
journal from the byte offset where the cycle began, its last daemon
lifetime the cycle's, against the row the driver built (one line of
cycles.tsv, tab-separated), by the function the whole run is judged
with. Prints the cycle's line and what failed; exit 0 where it passed.

Checks, per daemon lifetime in this run's slice of the journal: every
send answered 2xx, nothing else; every probe carries at least one
parseable `*-state` window (a HEAD without rules teaches its route
nothing — standing rule) with no active restriction, and its reported
hits, per window, are at most this run's own GETs on that exact route
inside that window plus GGG's timing bucket for the window's position
(N11/N12: 5 s on a rule's first window, 60 s on the later ones —
`bucket_for` in ratelimit/limiter.rs), so the run's first probe on a
route must report 0 and a later probe may carry only the run's own
earlier hits; each cycle's lifetime is judged against its row by
`judge_cycle` (C234: every request and every send accounted for, a
skipped fetch being a request that sent nothing): its plan's GETs less
the skipped (the stash route's held to the stash fetches, where the
row names them), its probes, and the token POSTs the driver planned
for it (C135: a lifetime refreshes only at its access token's expiry,
so 0 or 1), a row with a count out of range refused; in every lifetime,
every exact route's (account-qualified) first send is its probe
(declared no-probe routes and the token endpoint excepted); a lifetime
that is neither the login's nor a cycle's is a token read, the daemon
the driver stopped once it had reported its token's expiry, and must
have sent nothing.
Exit 0 with a draft ledger row, or 1 listing what failed.

    tracer-verify.py --self-test

runs the synthetic journals that pin the branches mock mode cannot
reach (the mock's counters die with each daemon, and it never misbehaves):
own hits inside a window pass; hits beyond ours in either window fail;
the stash-list policy's second (60 s) window gets the 60 s bucket; and
the mutations that must fail — a 3xx answer, a probe on one account
covering a GET on another, a probe with no state header, an active
restriction; a token read and a restored token pass, a token read that
sent something and a refresh the driver did not plan fail; and the
cycles with skipped fetches, which `judge_cycle` passes only where each
send and each request is accounted for; and the driver's question at a
cycle's end, which reads past the cycle's offset and holds a token read
before it to nothing sent.
"""

import json
import sys
import tempfile
from datetime import datetime

# Routes taught by their first GET rather than a probe (declared route
# knowledge in daemon/routes.rs), plus the token endpoint, which has no probe.
NO_PROBE = {"oauth-token", "profile", "league"}


def when(send):
    return datetime.fromisoformat(send["ts"].replace("Z", "+00:00"))


def reported_rules(rate):
    """Every (hits, period_seconds, restricted_seconds, window index) in
    every *-state header, index counted within its header — the position
    decides the timing bucket."""
    rules = []
    for key, value in (rate or {}).items():
        if key.endswith("-state"):
            for index, rule in enumerate(str(value).split(",")):
                parts = rule.split(":")
                if len(parts) >= 3 and all(x.isdigit() for x in parts[:3]):
                    rules.append((int(parts[0]), int(parts[1]), int(parts[2]), index))
    return rules


def bucket(index):
    """GGG's timing bucket past a window (N11/N12): 5 s on a rule's first
    window, 60 s on the sustained ones — a send that old may still be
    counted, so it is still 'ours'. Mirrors ratelimit/limiter.rs `bucket_for`."""
    return 5 if index == 0 else 60


def read_lifetimes(journal, offset):
    lifetimes, cur = [], None
    with open(journal) as f:
        f.seek(int(offset))
        for raw in f:
            if not raw.strip():
                continue
            line = json.loads(raw)
            if line.get("event") == "open":
                # `contract` + `daemon` (C84); an older bundle's header says
                # `runtime` (C10) or `build`.
                cur = {"pid": line["pid"], "build": line.get("contract", line.get("runtime", line.get("build"))),
                       "daemon": (line.get("daemon") or "-")[:12], "clock": line["clock"], "sends": []}
                lifetimes.append(cur)
                continue
            if cur is None or line.get("pid") != cur["pid"]:
                # A send with no open header of its own pid before it: a
                # daemon that never said who it was (C84). Recorded as a
                # lifetime that fails, never as an anonymous one.
                cur = {"pid": line.get("pid"), "build": "?", "daemon": "?", "clock": "?", "sends": [],
                       "headerless": True}
                lifetimes.append(cur)
            cur["sends"].append(line)
    return lifetimes


def read_row(line):
    """A row: cycle, lifetime, requests, probes, ceiling, token POSTs,
    skipped, stash fetches planned (tabs and substashes), quote. An older
    row names neither of the last two counts: its stash fetches are None,
    not 0, so the check it had is the check it keeps."""
    fields = line.rstrip("\n").split("\t")
    if len(fields) == 6:
        # A bundle with no C135 field in its rows: every lifetime refreshed.
        fields.insert(5, "1")
    if len(fields) == 7:
        # A bundle with no C234 fields in its rows: nothing skipped.
        fields[6:6] = ["0", None]
    c, lt, logical, probes, ceiling, posts, skipped, stash, quote = fields
    return {"cycle": int(c), "lifetime": int(lt), "logical": int(logical),
            "probes": int(probes), "ceiling": int(ceiling), "posts": int(posts),
            "skipped": int(skipped), "stash": None if stash is None else int(stash),
            "quote": quote}


def read_cycles(path):
    """The rows of a bundle's cycles.tsv (`read_row`)."""
    with open(path) as f:
        return [read_row(line) for line in f if line.strip()]


def family(route):
    """`stash/xbox@A#1` -> `stash`: the route with its realm and account dropped."""
    return route.split("@", 1)[0].partition("/")[0]


def sent(sends, method, route_family=None):
    return sum(1 for s in sends if s["method"] == method
               and route_family in (None, family(s["route"])))


def unprobed(sends):
    """Every exact route whose first send was not its probe (declared
    no-probe routes and the token endpoint excepted). Keyed by the exact
    route: the account is part of it, and a probe on one account teaches
    nothing about another's counters."""
    first = {}
    for s in sends:
        first.setdefault(s["route"], s["method"])
    return [f"first send on {route} was {method}, not the probe" for route, method in first.items()
            if route.split("@", 1)[0] not in NO_PROBE and method != "HEAD"]


def head_unsent(row, sends):
    """1 where every stash fetch was skipped and the stash route's opening
    HEAD went unsent, else 0: a stash job is judged before its token or
    its lane is asked, so that HEAD went only if a fetch reached its send
    before it was skipped."""
    s, t = row["skipped"], row["stash"]
    return 1 if s > 0 and s == t and sent(sends, "HEAD", "stash") == 0 else 0


def sends_sum(row, sends):
    """The sends a cycle's row expects, with the arithmetic that gives
    them: `3 = ceiling 7 (1 token POST(s) + 2 probe(s) + 4 request(s))
    less 3 skipped less the stash route's opening HEAD`. The ceiling's
    parts are named only where they sum to it; where not, the verdict
    says so."""
    r, p, k, c = row["logical"], row["probes"], row["posts"], row["ceiling"]
    h = head_unsent(row, sends)
    return (f"{c - row['skipped'] - h} = ceiling {c}"
            + (f" ({k} token POST(s) + {p} probe(s) + {r} request(s))" if c == k + p + r else "")
            + (f" less {row['skipped']} skipped" if row["skipped"] else "")
            + (" less the stash route's opening HEAD" if h else ""))


def row_refused(row):
    """What makes a row's counts unusable, naming the field, or nothing."""
    refused = [f"{name} {row[key]} is below 0" for key, name in
               (("logical", "requests"), ("probes", "probes"), ("ceiling", "ceiling"),
                ("posts", "token POSTs"), ("skipped", "skipped"), ("stash", "stash fetches"))
               if row[key] is not None and row[key] < 0]
    if row["stash"] is not None and not refused:
        if row["skipped"] > row["stash"]:
            refused.append(f"skipped {row['skipped']} is above the {row['stash']} stash fetches")
        if row["stash"] > row["logical"]:
            refused.append(f"stash fetches {row['stash']} are above the {row['logical']} requests")
    return refused


def judge_cycle(row, sends):
    """C234, a cycle passes where every request and every send is
    accounted for: what failed, in the row's words, or nothing.

    A skipped fetch is a request that sent nothing, and where every
    stash fetch was skipped the stash route's opening HEAD may be absent
    too (`head_unsent`). With nothing skipped this is the plan exactly."""
    refused = row_refused(row)
    if refused:
        return [f"the row is refused: {x}" for x in refused]
    r, p, k, c = row["logical"], row["probes"], row["posts"], row["ceiling"]
    skipped, stash, h = row["skipped"], row["stash"], head_unsent(row, sends)
    less = f" less {skipped} skipped" if skipped else ""
    posts, heads, gets = sent(sends, "POST"), sent(sends, "HEAD"), sent(sends, "GET")
    failed = []
    if c != k + p + r:
        failed.append(f"ceiling {c} is not {k} token POST(s) + {p} probe(s) + {r} request(s)")
    if posts != k:
        failed.append(f"{posts} POST(s) sent, not the {k} token POST(s) planned")
    if gets != r - skipped:
        failed.append(f"{gets} GET(s) sent, not the {r} request(s){less}")
    # Which GETs were the stash route's: a row that names its stash
    # fetches is held to them, skipped or not; an older row names none,
    # and the GETs above are its whole check, as they were.
    if stash is not None and sent(sends, "GET", "stash") != stash - skipped:
        failed.append(f"{sent(sends, 'GET', 'stash')} stash GET(s) sent, not the {stash} stash fetch(es){less}")
    if heads != p - h:
        failed.append(f"{heads} HEAD(s) sent, not the {p} probe(s)"
                      + (" less the stash route's opening HEAD" if h else ""))
    if len(sends) != c - skipped - h:
        failed.append(f"{len(sends)} send(s), not {sends_sum(row, sends)}")
    return failed + unprobed(sends)


def cycle_line(row, sends, failed):
    """A cycle's line: its plan, what its journal holds, the sum expected."""
    counted = " / ".join(f"{sent(sends, m)} {m}" for m in ("POST", "HEAD", "GET"))
    skipped = f" ({row['skipped']} skipped)" if row["skipped"] else ""
    return (f"  cycle {row['cycle']}: plan {row['logical']} request(s){skipped} + {row['probes']} probe(s)"
            f" + {row['posts']} token POST -> observed {len(sends)} send(s) ({counted});"
            f" expected {sends_sum(row, sends)}; {row['quote']}" + ("" if not failed else "  <-- MISMATCH"))


def judge_one(journal, offset, line, out=print):
    """The driver's question at a cycle's end, asked of `judge_cycle`:
    the journal from the byte offset where the cycle began, against the
    row the driver built for it (`read_row`'s form). The slice's last
    daemon lifetime is the cycle's; one before it is a token read, which
    must have sent nothing. Prints the cycle's line and what failed."""
    try:
        row = read_row(line)
    except ValueError:
        out(f"the row is refused: {line!r} is not a cycle's row (cycle, lifetime, requests, probes, ceiling,"
            " token POSTs, skipped, stash fetches, quote; tab-separated, the counts whole numbers)")
        return False
    lifetimes = read_lifetimes(journal, offset)
    if not lifetimes:
        out(f"  cycle {row['cycle']}: no daemon lifetime in the journal past byte {offset}  <-- MISMATCH")
        return False
    sends = lifetimes[-1]["sends"]
    failed = judge_cycle(row, sends)
    failed += [f"a send by pid {lt['pid']} with no open header before it" for lt in lifetimes if lt.get("headerless")]
    failed += [f"a token read (pid {lt['pid']}) before the cycle's daemon sent {len(lt['sends'])} request(s); it must send nothing"
               for lt in lifetimes[:-1] if lt["sends"]]
    out(cycle_line(row, sends, failed))
    for x in failed:
        out(f"  - {x}")
    return not failed


# Routes whose label carries the realm: `<family>[/<realm>]@<account>`;
# pc adds nothing (C58: pc is expressed by omission).
REALM_ROUTES = {"stash-list", "stash", "character-list", "character"}


def route_realm_ok(route, realm):
    """Whether a journal route is on the run's realm: a data route's label
    must carry `/<realm>` exactly when the realm is not pc, and nothing
    when it is — a send that went to another realm's URL shape is the
    failure this catches (the daemon rendered the wrong path)."""
    family, _, suffix = route.split("@", 1)[0].partition("/")
    if family not in REALM_ROUTES:
        return True
    return suffix == ("" if realm == "pc" else realm)


def verify(journal, offset, rows_path, login_lifetime, closed, mode, out=print, realm="pc", brief=False):
    lifetimes = read_lifetimes(journal, offset)
    cycles = read_cycles(rows_path)
    fail, totals = [], []
    by_lifetime = {c["lifetime"]: f"cycle {c['cycle']}" for c in cycles}
    # The last cycle's lifetime counts the token reads before it.
    expected = cycles[-1]["lifetime"] if cycles else login_lifetime
    if mode == "mock" and len(lifetimes) == expected + 1 and not lifetimes[-1]["sends"]:
        # Mock mode ends with a throwaway daemon for the logout; it sends nothing.
        lifetimes.pop()
        out("(the mock-mode logout daemon, 0 sends, is left out of the count)")

    # This run's own counted GETs per exact route (account included), with
    # their times, so a probe's reported hits per window can be bounded by
    # what we ourselves sent inside that window (plus its bucket) — never by
    # the run's cumulative total, which would let outside traffic hide
    # behind aged-out sends of ours.
    ours = {}
    if not lifetimes or all(lt.get("headerless") for lt in lifetimes):
        fail.append("no open header in this run's journal: no daemon said which contract and acqd it was (C84)")
    for i, lt in enumerate(lifetimes, 1):
        label = "login" if (login_lifetime and i == 1) else by_lifetime.get(i, "token read")
        if lt.get("headerless"):
            fail.append(f"lifetime {i}: {len(lt['sends'])} send(s) by pid {lt['pid']} with no open header before them (C84)")
        if not brief:
            out(f"lifetime {i} ({label}): pid {lt['pid']}  contract {lt['build']}  acqd {lt['daemon']}  clock {lt['clock']}")
        counts, routes = {}, set()
        # Brief form: probe verdicts and limiter holds per short route
        # (the account stripped), instead of one line per send.
        probes, holds, not_ok = [], {}, 0
        for s in lt["sends"]:
            m, r, st = s["method"], s["route"], s.get("status")
            counts[m] = counts.get(m, 0) + 1
            routes.add(r)
            flag = ""
            short = r.split("@", 1)[0]
            if s.get("error") or st is None or not 200 <= st < 300:
                flag = "  <-- NOT OK"
                not_ok += 1
                fail.append(f"lifetime {i}: {m} {r} -> {st} error={s.get('error')} (only a 2xx is a pass)")
            if m == "HEAD":
                t = when(s)
                rules = reported_rules(s.get("rate"))
                checks, over, restricted = [], False, False
                for hits, period, limited, index in rules:
                    mine = sum(1 for sent in ours.get(r, [])
                               if (t - sent).total_seconds() <= period + bucket(index))
                    checks.append(f"{hits} of ours {mine} in {period}s(+{bucket(index)})")
                    if hits > mine:
                        over = True
                    if limited > 0:
                        restricted = True
                verdict = ""
                if not rules:
                    verdict = "  <-- no rate-limit state in the probe's answer (a HEAD without rules teaches its route nothing)"
                    short_verdict = "NO STATE"
                    fail.append(f"lifetime {i}: probe on {r} returned no parseable *-state window")
                elif restricted:
                    verdict = "  <-- an active restriction is reported: the account is already being limited"
                    short_verdict = "RESTRICTED"
                    fail.append(f"lifetime {i}: probe on {r} reports an active restriction ({s.get('rate')})")
                elif over:
                    verdict = (f"  <-- reports more hits than this run sent inside the window"
                               f" ({'; '.join(checks)}): someone else is on this account")
                    short_verdict = "MORE HITS THAN OURS"
                    fail.append(f"lifetime {i}: probe on {r} reported {'; '.join(checks)}")
                elif not any(h for h, _, _, _ in rules):
                    verdict = "  (0 hits: nothing else on this account" + (
                        " — standing rule met)" if not ours.get(r)
                        else "; this run's earlier sends have aged out)")
                    short_verdict = "0 hits"
                else:
                    verdict = f"  (hits within this run's own sends in each window: {'; '.join(checks)} — expected)"
                    short_verdict = "hits are ours (" + "; ".join(c.split(" of ours")[0] for c in checks) + ")"
                probes.append(f"{short} {short_verdict}")
                if not brief:
                    out(f"  HEAD {r} -> {st}  rate {json.dumps(s.get('rate'))}{flag}{verdict}")
            else:
                if not brief:
                    out(f"  {m} {r} -> {st}  wait_ms {s.get('wait_ms')}{flag}")
                if (s.get("wait_ms") or 0) >= 1000:
                    holds.setdefault(short, []).append(s["wait_ms"] / 1000)
                if m == "GET":
                    ours.setdefault(r, []).append(when(s))
        for r in routes:
            if not route_realm_ok(r, realm):
                fail.append(f"lifetime {i}: route {r} is not on realm {realm}")
        # A cycle's lifetime has its first sends judged with its row
        # (`judge_cycle`); the login's, a token read's and any other here.
        if i not in by_lifetime:
            fail.extend(f"lifetime {i}: {x}" for x in unprobed(lt["sends"]))
        t = f"{counts.get('POST', 0)}/{counts.get('HEAD', 0)}/{counts.get('GET', 0)}"
        totals.append(f"{t} = {len(lt['sends'])}")
        if brief:
            status = "all 2xx" if not not_ok else f"{not_ok} NOT 2xx"
            out(f"lifetime {i} ({label}): pid {lt['pid']}  contract {lt['build']}  acqd {lt['daemon']} — "
                f"{counts.get('POST', 0)} POST / {counts.get('HEAD', 0)} HEAD / {counts.get('GET', 0)} GET"
                f" = {len(lt['sends'])}, {status}")
            if probes:
                first_probe = all(v.endswith("0 hits") for v in probes)
                out("  probes: " + ", ".join(probes) + (" (standing rule met)" if first_probe else ""))
            if holds:
                parts = []
                for route, waits in holds.items():
                    runs, last, n = [], None, 0
                    for w in waits:
                        key = round(w)
                        if last is not None and abs(key - last) <= 1:
                            n += 1
                        else:
                            if last is not None:
                                runs.append(f"{last}s" + (f" ×{n}" if n > 1 else ""))
                            last, n = key, 1
                    if last is not None:
                        runs.append(f"{last}s" + (f" ×{n}" if n > 1 else ""))
                    parts.append(f"{route} " + ", ".join(runs))
                out("  holds (limiter waits of 1 s or more, in order): " + "; ".join(parts))
        else:
            out(f"  totals (POST/HEAD/GET): {totals[-1]}")

    if len(lifetimes) != expected:
        fail.append(f"expected {expected} daemon lifetime(s) in this run's journal, saw {len(lifetimes)}")
    if login_lifetime and lifetimes:
        login = lifetimes[0]["sends"]
        posts = sum(1 for s in login if s["method"] == "POST")
        gets = sum(1 for s in login if s["method"] == "GET" and s["route"].startswith("profile"))
        if posts != 1 or gets != 1 or len(login) != 2:
            fail.append(f"login lifetime: expected exactly one code-exchange POST and one GET /profile, saw {len(login)} sends")

    out("")
    owned = {c["lifetime"] for c in cycles} | ({1} if login_lifetime else set())
    for i, lt in enumerate(lifetimes[:expected], 1):
        if i not in owned:
            out(f"  lifetime {i}: a token read (pid {lt['pid']}), {len(lt['sends'])} send(s)")
            if lt["sends"]:
                fail.append(f"lifetime {i}: a token read sent {len(lt['sends'])} request(s); it must send nothing")
    out("plan vs journal, per cycle (the wire estimate's minimum should hold exactly):")
    numbers = [c["cycle"] for c in cycles]
    for n in sorted(set(numbers)):
        if numbers.count(n) > 1:
            fail.append(f"cycle {n}: {numbers.count(n)} rows carry this cycle number; each cycle has one row, so the rows are refused")
    sums = {}
    for at, c in enumerate(cycles):
        idx = c["lifetime"] - 1
        if idx >= len(lifetimes):
            fail.append(f"cycle {c['cycle']}: no journal lifetime for it")
            continue
        sends = lifetimes[idx]["sends"]
        failed = judge_cycle(c, sends)
        sums[at] = sends_sum(c, sends)
        out(cycle_line(c, sends, failed))
        fail.extend(f"cycle {c['cycle']}: {x}" for x in failed)
    if closed:
        out(f"  cycle {closed}: empty plan, no-op apply, no daemon, nothing journaled — the loop closed")
    else:
        out("  the loop did not close within the cycle budget (recorded, not a failure)")

    out("")
    if fail:
        out("CHECKS FAILED — a ledger row still gets written, saying what happened:")
        for x in fail:
            out(f"  - {x}")
        return False
    quotes = ", ".join(f"c{c['cycle']} {c['quote'].split(':')[0]}" for c in cycles)
    skips = any(c["skipped"] for c in cycles)
    out("checks passed: each route that requires a probe opened with its HEAD in every")
    out("lifetime, every probe answered with rate-limit state and no active restriction, no")
    out("probe reported hits beyond this run's own sends inside each window (the first probe")
    out("on each route saw 0), every send answered 2xx, and each cycle's journal matches its")
    out("plan exactly (no 429 re-sends: the estimate's minimum held)"
        + (", less what it skipped, as its line sums its sends" if skips else "")
        + ". Quote outcomes: " + (quotes or "none") + ".")
    out("")
    out("draft ledger row:")
    lt = ", ".join(f"L{i + 1} {t}" for i, t in enumerate(totals))
    cyc = "; ".join(f"c{c['cycle']} {c['logical']} req"
                    + (f", {c['skipped']} skipped, sends {sums[at]}" if c["skipped"] else "")
                    for at, c in enumerate(cycles))
    less = " less what it skipped, as summed" if skips else ""
    out(f"| <date> | tracer | <tip> | pass | {lt} | 0 | policy → plan → apply → replan"
        f" ({cyc}{'; closed' if closed else '; not closed'}); each cycle's sends == its plan + probes + its planned POST{less};"
        f" quote: {quotes or 'n/a'}; runs/<date>-tracer/ |")
    return True


# ---- self-test: the branches mock mode cannot reach --------------------------

def synthetic(path, route, probe2_state, gap_seconds, first_window="10", second_window="300", mutate=None):
    """Two lifetimes: cycle 1 probes 0 hits and sends three GETs on `route`
    at T+1..3 s; cycle 2 opens `gap_seconds` later and its probe reports
    `probe2_state`, then two GETs. `first_window`/`second_window` name the
    rule periods in the state header. `mutate(lines)` may edit the journal
    (a list of dicts) before it is written."""
    lines = []

    def send(pid, ts, method, r, status, rate=None):
        lines.append({"pid": pid, "ts": ts, "method": method, "route": r, "status": status,
                      "ok": True, "error": None, "wait_ms": 0, "rate": rate or {}})

    def opened(pid, ts):
        lines.append({"event": "open", "pid": pid, "contract": "x", "daemon": "y", "clock": "system", "ts": ts})

    base = datetime.fromisoformat("2026-09-01T12:00:00+00:00")

    def at(seconds):
        return (base.replace(microsecond=0) + __import__("datetime").timedelta(seconds=seconds)).strftime("%Y-%m-%dT%H:%M:%S.000Z")

    opened(1, at(0))
    send(1, at(0.1), "POST", "oauth-token", 200)
    send(1, at(0.2), "HEAD", route, 204,
         {"x-rate-limit-account-state": f"0:{first_window}:0,0:{second_window}:0"})
    for i in range(3):
        send(1, at(1 + i), "GET", route, 200)
    opened(2, at(gap_seconds))
    send(2, at(gap_seconds + 0.1), "POST", "oauth-token", 200)
    send(2, at(gap_seconds + 0.2), "HEAD", route, 204, {"x-rate-limit-account-state": probe2_state})
    for i in range(2):
        send(2, at(gap_seconds + 1 + i), "GET", route, 200)
    if mutate:
        mutate(lines)
    with open(path, "w") as f:
        f.write("\n".join(json.dumps(l) for l in lines) + "\n")


def sends(lines, method, pid=None):
    return [l for l in lines if l.get("method") == method and (pid is None or l["pid"] == pid)]


def redirect(lines):
    sends(lines, "GET", 2)[0]["status"] = 302


def header_removed(lines):
    lines.remove([l for l in lines if l.get("event") == "open" and l["pid"] == 2][0])


def unmatched_pid(lines):
    sends(lines, "GET", 2)[1]["pid"] = 3


def no_headers(lines):
    lines[:] = [l for l in lines if l.get("event") != "open"]


def pid_reused(lines):
    for l in lines:
        if l["pid"] == 2:
            l["pid"] = 1


def other_account(lines):
    sends(lines, "GET", 2)[1]["route"] = "stash@B#2"


def no_state(lines):
    sends(lines, "HEAD", 2)[0]["rate"] = {"x-rate-limit-policy": "stash-request-limit"}


def restricted(lines):
    sends(lines, "HEAD", 2)[0]["rate"] = {"x-rate-limit-account-state": "0:10:0,3:300:120"}


def token_read(lines):
    """A daemon opened and stopped between the cycles, sending nothing."""
    i = lines.index([l for l in lines if l.get("event") == "open" and l["pid"] == 2][0])
    lines.insert(i, {"event": "open", "pid": 9, "contract": "x", "daemon": "y", "clock": "system",
                     "ts": lines[i]["ts"]})


def token_read_that_sent(lines):
    token_read(lines)
    i = lines.index([l for l in lines if l.get("event") == "open" and l["pid"] == 9][0])
    lines.insert(i + 1, dict(sends(lines, "POST", 2)[0], pid=9))


def restored_token(lines):
    lines.remove(sends(lines, "POST", 1)[0])


# Rows: cycle 2 after a token read (lifetime 3); cycle 1 planned with no POST.
AFTER_READ = "1\t1\t3\t1\t5\t1\tquoted\n2\t3\t2\t1\t4\t1\tquoted\n"
NO_POST = "1\t1\t3\t1\t4\t0\tquoted\n2\t2\t2\t1\t4\t1\tquoted\n"


# ---- self-test: a cycle with skipped fetches (C234) ---------------------------

POST, LIST_HEAD, LIST = ("POST", "oauth-token"), ("HEAD", "stash-list@A#1"), ("GET", "stash-list@A#1")
STASH_HEAD, STASH = ("HEAD", "stash@A#1"), ("GET", "stash@A#1")


def one_cycle(path, sent, *more):
    """One lifetime sending `sent`, (method, route) pairs, in order; each
    of `more` a later lifetime's. Returns the byte offset of each
    lifetime's open header."""
    offsets, size = [], 0
    with open(path, "w") as f:
        for pid, pairs in enumerate((sent,) + more, 1):
            lines = [{"event": "open", "pid": pid, "contract": "x", "daemon": "y", "clock": "system",
                      "ts": f"2026-09-01T12:{pid - 1:02}:00.000Z"}]
            for n, (method, route) in enumerate(pairs, 1):
                rate = {"x-rate-limit-account-state": "0:10:0,0:300:0"} if method == "HEAD" else {}
                lines.append({"pid": pid, "ts": f"2026-09-01T12:{pid - 1:02}:{n:02}.000Z", "method": method,
                              "route": route, "status": 200, "ok": True, "error": None, "wait_ms": 0, "rate": rate})
            text = "".join(json.dumps(l) + "\n" for l in lines)
            offsets.append(size)
            size += len(text.encode())
            f.write(text)
    return offsets


def skip_row(skipped, ceiling=7, requests=4, probes=2, stash=3, posts=1):
    """The row of a cycle that plans one listing and three stash fetches
    (4 requests, 2 probes, 1 token POST: a ceiling of 7), unless told."""
    return f"1\t1\t{requests}\t{probes}\t{ceiling}\t{posts}\t{skipped}\t{stash}\tquoted\n"


def self_test():
    cases = [
        # (name, route, cycle-2 probe state, gap s, first window, second window, expect pass[, mutate])
        ("own hits inside the 300 s window pass", "stash@A#1", "0:10:0,3:300:0", 100, "10", "300", True),
        ("a fourth hit in 300 s is not ours", "stash@A#1", "0:10:0,4:300:0", 100, "10", "300", False),
        ("a hit in the 10 s window is not ours", "stash@A#1", "1:10:0,3:300:0", 100, "10", "300", False),
        ("ours aged out of 300 s + 60 s bucket: any hit is foreign", "stash@A#1", "0:10:0,1:300:0", 400, "10", "300", False),
        ("stash-list: 3 hits 100 s later sit in the 60 s window's 60 s bucket", "stash-list@A#1", "0:15:0,3:60:0", 100, "15", "60", True),
        ("stash-list: 3 hits 130 s later are past 60 s + 60 s", "stash-list@A#1", "0:15:0,3:60:0", 130, "15", "60", False),
        ("a 302 is not a 2xx", "stash@A#1", "0:10:0,3:300:0", 100, "10", "300", False, redirect),
        ("a lifetime whose open header was removed fails (C84)", "stash@A#1", "0:10:0,3:300:0", 100, "10", "300", False, header_removed),
        ("a send whose pid has no header fails (C84)", "stash@A#1", "0:10:0,3:300:0", 100, "10", "300", False, unmatched_pid),
        ("a journal with no header at all fails (C84)", "stash@A#1", "0:10:0,3:300:0", 100, "10", "300", False, no_headers),
        ("a pid the OS reused for the successor is a second lifetime", "stash@A#1", "0:10:0,3:300:0", 100, "10", "300", True, pid_reused),
        ("a GET on another account is not covered by this account's probe", "stash@A#1", "0:10:0,3:300:0", 100, "10", "300", False, other_account),
        ("a probe with no rate-limit state is not a pass", "stash@A#1", "0:10:0,3:300:0", 100, "10", "300", False, no_state),
        ("an active restriction fails even with our own hits", "stash@A#1", "0:10:0,3:300:120", 100, "10", "300", False, restricted),
        ("a pc run whose sends went out on the xbox route fails", "stash/xbox@A#1", "0:10:0,3:300:0", 100, "10", "300", False),
        ("a token read that sent nothing is its own lifetime (C135)", "stash@A#1", "0:10:0,3:300:0", 100, "10", "300", True, token_read, AFTER_READ),
        ("a token read that sent something fails", "stash@A#1", "0:10:0,3:300:0", 100, "10", "300", False, token_read_that_sent, AFTER_READ),
        ("a restored token sends no POST where none was planned (C135)", "stash@A#1", "0:10:0,3:300:0", 100, "10", "300", True, restored_token, NO_POST),
        ("a refresh the driver did not plan fails", "stash@A#1", "0:10:0,3:300:0", 100, "10", "300", False, None, NO_POST),
    ]
    failures = 0
    with tempfile.TemporaryDirectory() as d:
        rows = f"{d}/cycles.tsv"
        for case in cases:
            name, route, state, gap, w1, w2, expect = case[:7]
            mutate = case[7] if len(case) > 7 else None
            with open(rows, "w") as f:
                f.write(case[8] if len(case) > 8 else "1\t1\t3\t1\t5\t1\tquoted\n2\t2\t2\t1\t4\t1\tquoted\n")
            journal = f"{d}/j.jsonl"
            synthetic(journal, route, state, gap, w1, w2, mutate)
            lines = []
            passed = verify(journal, 0, rows, 0, 3, "live", out=lines.append)
            ok = passed == expect
            print(f"{'ok  ' if ok else 'FAIL'} {name}: verifier {'passed' if passed else 'failed'}, expected {'pass' if expect else 'fail'}")
            if not ok:
                failures += 1
                for l in lines:
                    print("     " + l)

        skip_cases = [
            # (name, the cycle's sends, its row, expect pass[, words the verdict must print])
            ("one stash fetch of several skipped, its GET absent, passes",
             [POST, LIST_HEAD, LIST, STASH_HEAD, STASH, STASH], skip_row(1), True),
            ("a skipped fetch that was sent fails",
             [POST, LIST_HEAD, LIST, STASH_HEAD, STASH, STASH, STASH], skip_row(1), False),
            ("a skipped fetch that was sent, the listing's GET unsent in its place, fails",
             [POST, LIST_HEAD, STASH_HEAD, STASH, STASH, STASH], skip_row(1), False),
            ("nothing skipped, a stash fetch unsent behind the listing's extra GET, fails",
             [POST, LIST_HEAD, LIST, LIST, STASH_HEAD, STASH, STASH], skip_row(0), False,
             "2 stash GET(s) sent, not the 3 stash fetch(es)"),
            ("nothing skipped and one GET short fails, its line apart from its expectation",
             [POST, LIST_HEAD, LIST, STASH_HEAD, STASH, STASH], skip_row(0), False,
             "observed 6 send(s) (1 POST / 2 HEAD / 3 GET); expected 7 = ceiling 7"
             " (1 token POST(s) + 2 probe(s) + 4 request(s));"),
            ("every stash fetch skipped, no stash HEAD, the listing sending, passes",
             [POST, LIST_HEAD, LIST], skip_row(3), True),
            ("every stash fetch skipped, the stash HEAD sent, passes",
             [POST, LIST_HEAD, LIST, STASH_HEAD], skip_row(3), True),
            ("some stash fetches skipped, not all, and no stash HEAD, fails",
             [POST, LIST_HEAD, LIST, STASH], skip_row(2), False),
            ("every stash fetch skipped, the stash HEAD sent and the listing's HEAD absent, fails",
             [POST, LIST, STASH_HEAD], skip_row(3), False),
            ("a passing skipped cycle under a ceiling one too high fails",
             [POST, LIST_HEAD, LIST], skip_row(3, ceiling=8), False),
            ("every request skipped and the planned token POST unsent fails",
             [], skip_row(3, ceiling=5, requests=3, probes=1), False),
            ("a negative skipped count is refused, not an extra send allowed",
             [STASH_HEAD, STASH, STASH], skip_row(-1, ceiling=2, requests=1, probes=1, stash=1, posts=0), False,
             "the row is refused: skipped -1 is below 0"),
            ("the all-skipped cycle's line and ledger row sum its 3 sends",
             [POST, LIST_HEAD, LIST], skip_row(3), True,
             "c1 4 req, 3 skipped, sends 3 = ceiling 7 (1 token POST(s) + 2 probe(s) + 4 request(s))"
             " less 3 skipped less the stash route's opening HEAD;",
             "observed 3 send(s) (1 POST / 1 HEAD / 1 GET); expected 3 = ceiling 7"
             " (1 token POST(s) + 2 probe(s) + 4 request(s)) less 3 skipped less the stash route's opening HEAD;"),
            ("two rows with one cycle number are refused",
             [POST, LIST_HEAD, LIST, STASH_HEAD, STASH, STASH, STASH], skip_row(0) * 2, False,
             "cycle 1: 2 rows carry this cycle number"),
            ("a login whose POST went to an unprobed stash route fails",
             [("POST", "stash@A#1"), ("GET", "profile@A#1")], "", False,
             "lifetime 1: first send on stash@A#1 was POST, not the probe"),
        ]
        for name, pairs, row, expect, *words in skip_cases:
            with open(rows, "w") as f:
                f.write(row)
            journal = f"{d}/j.jsonl"
            one_cycle(journal, pairs)
            lines = []
            # an empty row file: the journal's one lifetime is the login's
            passed = verify(journal, 0, rows, 0 if row else 1, 0, "live", out=lines.append)
            printed = "\n".join(lines)
            ok = passed == expect and all(w in printed for w in words)
            print(f"{'ok  ' if ok else 'FAIL'} {name}: verifier {'passed' if passed else 'failed'}, expected {'pass' if expect else 'fail'}"
                  + (f", printing \"{words[0]}\"" if words else ""))
            if not ok:
                failures += 1
                for l in lines:
                    print("     " + l)

        # The driver's question at a cycle's end (`judge_one`): the journal
        # from the cycle's offset, its last lifetime the cycle's.
        login, cycle = [POST, ("GET", "profile@A")], [POST, LIST_HEAD, LIST]
        one_cases = [
            # (name, the journal's lifetimes, which lifetime's offset, row, expect pass, words)
            ("the driver's question judges the cycle past its offset, the login before it unread",
             [login, cycle], 1, skip_row(3), True,
             "expected 3 = ceiling 7 (1 token POST(s) + 2 probe(s) + 4 request(s)) less 3 skipped"
             " less the stash route's opening HEAD;"),
            ("the driver's question passes a token read in the cycle's slice that sent nothing",
             [[], cycle], 0, skip_row(3), True, "observed 3 send(s)"),
            ("the driver's question fails a token read in the cycle's slice that sent something",
             [[POST], cycle], 0, skip_row(3), False, "a token read (pid 1) before the cycle's daemon sent 1 request(s)"),
            ("the driver's question fails a ceiling one too high",
             [cycle], 0, skip_row(3, ceiling=8), False, "ceiling 8 is not 1 token POST(s) + 2 probe(s) + 4 request(s)"),
            ("the driver's question refuses a row that is no cycle's",
             [cycle], 0, "1\t1\tquoted", False, "the row is refused"),
        ]
        for name, lifetimes, at, row, expect, words in one_cases:
            journal = f"{d}/j.jsonl"
            offsets = one_cycle(journal, *lifetimes)
            lines = []
            passed = judge_one(journal, offsets[at], row, out=lines.append)
            ok = passed == expect and words in "\n".join(lines)
            print(f"{'ok  ' if ok else 'FAIL'} {name}: {'passed' if passed else 'failed'}, expected"
                  f" {'pass' if expect else 'fail'}, printing \"{words}\"")
            if not ok:
                failures += 1
                for l in lines:
                    print("     " + l)

        name = "a six-field row reads one POST and nothing skipped"
        with open(rows, "w") as f:
            f.write("1\t1\t3\t1\t5\tquoted\n")
        row = read_cycles(rows)[0]
        ok = (row["posts"], row["skipped"], row["stash"]) == (1, 0, None)
        print(f"{'ok  ' if ok else 'FAIL'} {name}: read {row['posts']} POST, {row['skipped']} skipped, stash fetches {row['stash']}")
        if not ok:
            failures += 1
    print("self-test " + ("green" if failures == 0 else f"RED ({failures} case(s))"))
    return failures == 0


if __name__ == "__main__":
    if len(sys.argv) == 2 and sys.argv[1] == "--self-test":
        sys.exit(0 if self_test() else 1)
    if len(sys.argv) == 5 and sys.argv[1] == "--cycle":
        sys.exit(0 if judge_one(sys.argv[2], int(sys.argv[3]), sys.argv[4]) else 1)
    if len(sys.argv) not in (7, 8, 9):
        print(__doc__)
        sys.exit(2)
    journal, offset, rows, login, closed, mode = sys.argv[1:7]
    realm = sys.argv[7] if len(sys.argv) >= 8 else "pc"
    # `brief`: one line per lifetime (totals, probe verdicts, holds) for the
    # terminal; the default is the per-send evidence form.
    brief = len(sys.argv) == 9 and sys.argv[8] == "brief"
    sys.exit(0 if verify(journal, offset, rows, int(login), int(closed), mode, realm=realm, brief=brief) else 1)
