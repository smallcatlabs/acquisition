#!/usr/bin/env python3
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""The outside answer's pieces beside the existing code that does the same job, by its own convention.

Run: python3 -I compare_outside.py [E]

Existing lines: non-blank lines whose first non-space character is not '/', in production code
(under src/, outside any `tests` folder, before the file's tail `#[cfg(test)] mod x {`), at 2db7dc95.
This is the outside answer's stated unit ("physical Rust lines ... excluding blank and comment-only
lines", split at the test module). Its own awk reproduces 838 on the protocol crate's src; so does this.

The mapping of files to pieces is mine, by each file's module doc. Where a file serves two pieces it
goes whole to one (named). Pieces 5 (ingest, storage, basic search) and the "three thin surfaces"
share of piece 7 have no counterpart in these files (the store's ingest, the search crate and the
frontends are elsewhere and far larger); they are left out of both sides. The handlers share of
piece 7 is inside server.rs/daemon.rs/quote.rs here; the outside range for it is taken as 0 to the
whole of piece 7 (650-1,050), so the like-for-like outside total is given with and without it.
"""
import re, subprocess, sys

E = sys.argv[1] if len(sys.argv) > 1 else \
    os.environ["ACQ_REPO"]
REV = "2db7dc95"
TAIL = re.compile(r"mod [A-Za-z_][A-Za-z0-9_]* \{")


def ncnb(path):
    lines = subprocess.run(["git", "-C", E, "show", f"{REV}:{path}"], capture_output=True, text=True,
                           check=True).stdout.splitlines()
    cut = len(lines)
    for i in range(len(lines) - 1):
        if lines[i] == "#[cfg(test)]" and TAIL.fullmatch(lines[i + 1]):
            cut = i
            break
    return sum(1 for ln in lines[:cut] if ln.strip() and not ln.strip().startswith("/"))


D = "crates/acquisition-daemon/src/"
CL = "crates/acquisition-client/src/"
P = "crates/acquisition-protocol/src/"
ST = "crates/acquisition-store/src/"
PIECES = [
    ("1 limiter, discovery, timing, projection", (1000, 1550),
     [D + "ratelimit.rs", D + "ratelimit/limiter.rs", D + "ratelimit/policy.rs", D + "ratelimit/session.rs",
      D + "daemon/quote.rs"]),
    ("2 transport, classification, rails", (500, 850),
     ["crates/acquisition-transport/src/lib.rs", D + "ratelimit/choke.rs", D + "gate.rs", D + "rails.rs"]),
    ("3 OAuth, account index, keyring", (750, 1200), [D + "auth.rs", D + "daemon/login.rs"]),
    ("4 durable jobs, admission, fan-out, recovery", (1300, 2050),
     [D + "daemon/queue.rs", D + "daemon/kinds.rs", D + "daemon/refresh.rs", D + "daemon/dispatch.rs",
      D + "daemon/held.rs", ST + "jobs.rs"]),
    ("6 worker lifecycle, socket, shared client (+ handlers of 7)", (650, 1100),
     [D + "daemon.rs", D + "daemon/server.rs", D + "daemon/start.rs", D + "daemon/entry.rs",
      D + "daemon/endpoint.rs", D + "daemon/life.rs", D + "daemon/tests.rs", D + "frame.rs", D + "artifact.rs",
      D + "main.rs", D + "lib.rs", CL + "client.rs", CL + "door.rs", CL + "artifact.rs", CL + "endpoint.rs",
      CL + "frame.rs", CL + "locator.rs", CL + "lib.rs", ST + "world.rs", ST + "world_windows.rs"]),
    ("8 provider routes, production mock, assembly", (500, 850),
     [D + "provider.rs", D + "daemon/routes.rs", D + "mockggg.rs"]),
    ("protocol (supplied to it; it counted 838)", (838, 838),
     [P + f for f in ("artifact.rs", "job.rs", "lib.rs", "protocol.rs", "provider.rs", "realm.rs", "status.rs")]),
]
# Every production file of the four crates must be placed once.
listed = {f for _, _, fs in PIECES for f in fs}
tree = subprocess.run(["git", "-C", E, "ls-tree", "-r", "--name-only", REV, "--",
                       "crates/acquisition-daemon/src", CL, P, "crates/acquisition-transport/src"],
                      capture_output=True, text=True, check=True).stdout.split()
prod = [f for f in tree if f.endswith(".rs") and "/tests/" not in f[f.index("/src/"):]]
missing = sorted(set(prod) - listed)
print("production files not placed:", missing or "none")

lo_t = hi_t = ex_t = 0
print(f"{'piece':62} {'outside':>13} {'existing':>8} {'ratio':>11}")
for name, (lo, hi), fs in PIECES:
    ex = sum(ncnb(f) for f in fs)
    lo_t += lo; hi_t += hi; ex_t += ex
    print(f"{name:62} {lo:6}-{hi:<6} {ex:8} {ex/hi:5.1f}-{ex/lo:<5.1f}")
print(f"{'like-for-like total, without piece 7':62} {lo_t:6}-{hi_t:<6} {ex_t:8} {ex_t/hi_t:5.1f}-{ex_t/lo_t:<5.1f}")
lo7, hi7 = lo_t, hi_t + 1050
print(f"{'like-for-like total, with all of piece 7 on the outside side':62} {lo7:6}-{hi7:<6} {ex_t:8} {ex_t/hi7:5.1f}-{ex_t/lo7:<5.1f}")
# The answer's own budget: about 9,500 new for 8 pieces whose midpoints sum to 8,000 (about 1.19x).
mid = sum((lo + hi) / 2 for n, (lo, hi), _ in PIECES if not n.startswith("protocol"))
bud = mid * 9500 / 8000 + 838
print(f"outside budget scaled to these pieces (+19%, its own uplift): {bud:.0f} (with all of piece 7: {bud + 850*9500/8000:.0f});"
      f" existing/budget {ex_t/(bud + 850*9500/8000):.1f}-{ex_t/bud:.1f}")
