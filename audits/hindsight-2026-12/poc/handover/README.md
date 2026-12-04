# The hand-over under kills

A prototype and its trial for the third doubt of
`roadmap/briefs/hindsight-4-design.md`: sending with no daemon, each
process taking one OS file lock a send and passing the limiter's state to
the next in a hand-over file. Outside the workspace; it links nothing of it.

- `src/main.rs`: one binary that does `n` GETs on one or more routes. A
  hold, a lifetime's rule, CLOCK_BOOTTIME, the drain on SIGINT and SIGTERM,
  the block mark, the token item and its refresh, a trial-only pause hook,
  and seven deliberate defects for control arms, as the module doc says.
  Plumbing from `../nolimit`.
- `mock_handover.py`: `../mock_ggg.py` copied and changed only as the
  trial needs (its doc lists how); the old trial still runs the old mock.
- `trial_handover.py`: the trial. Its doc says the twelve scenarios.

## Running it

```sh
python3 -I audits/hindsight-2026-12/poc/handover/trial_handover.py
```

It builds the prototype first (`cargo build --release --offline`, target
dir `~/.cache/acq-investigation/target-poc`, so nothing lands in the
repo; `--no-build` or `HANDOVER_BIN` skip it). About three and a half
minutes on 24 cores: 44 worlds, eight at a time (`--jobs`), each a temp
dir with its own mock on a loopback port the OS picks. It prints the seed
and the line that reruns it; `--runs` (main, 3), `--edge-runs` (3),
`--new-runs` (each new scenario and its control, 2), `--only a,b`,
`--keep`. Exit 1 if any check of a design arm fails or any control arm
fails to fail; a failing design world is kept and its path printed.

## What is under test

Six predictions, each written before its scenario was built, each with
the trial's check. "Proved to land" means both logs agree: for a kill
mid-GET, the mock had the GET counted and unanswered at the signal and
the process logged it sent and never done; for a kill at a pause, the
process logged the pause, nothing after it, died by SIGKILL inside the
pause, and the mock had no request of its after the pause began (and, at
`block-unmarked`, the mock had written it a block answer; at
`token-unsaved`, a granted refresh); for a refresh killed in flight, the
mock had rotated and not yet answered, and the process logged it sent and
never done. A signal that did not land fails the run; it is never counted.

The pauses are a trial-only hook, `HANDOVER_TRIAL_PAUSE=<point>:<secs>`:
the trial arms a point by creating `trial-arm.<point>` in the world, and
the first process to reach it claims the arm by renaming it, logs the
pause and sleeps. Without the variable the sender looks at no file.

- **P1, the block, the receiver lives** (`block-live`): 0 requests reach
  the mock after its first block answer, whatever the others do and
  however they are killed afterwards.
- **P2, the block, the receiver killed before the mark** (`block-gap`):
  exactly 1 request after the first block answer, by the next sender,
  which finds `held`, starts a lifetime, meets the block and writes the
  mark; then 0.
- **P3, the rotating token** (`tokens`, `tokens-quiet`, and every other
  scenario with tokens on and no kill in the refresh's gap): 0 spent
  refresh tokens presented, 0 GETs or HEADs with a bad access token.
- **P4, the refresh's gap** (`token-gap`, `token-flight`): exactly 1 spent
  token presented, by the next sender, which writes `login-required`;
  after it 0 token requests, 0 GETs, 0 HEADs.
- **P5, two routes** (`routes`): 0 violations on either; each lifetime
  probes each route it uses once, before its first GET there, and a clean
  hand-over probes neither.
- **P6, a kill inside the lock before `held`** (`lockgap`): the next
  sender inherits the clean hand-over: no lifetime, no probe, no
  violation.

The mock's block (N28): from `GET /_block` on, every request of any kind
(GET, HEAD, the token endpoint) is answered 403 with `cf-mitigated:
challenge` and no rate-limit headers. The second route, `league`, is
10:20:60 and 30:60:120, unlike stash's windows. Access tokens live 2 s
and are refreshed 0.5 s before (real seconds; time is divided by 20).

## What it measured, 2026-12-03

Linux 7.3 (Fedora), loopback, seed 31337, the defaults: 194 s, `RESULT:
PASS`. Summed over each arm's runs:

| Arm | Runs | Procs | Signals proved / sent | Lifetimes | HEADs | GETs | Violations | Spent tokens | Bad access | After the block |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| main | 3 | 37 | 12/12 | 9 | 9 | 214 | 0 | | | |
| main trust-held | 3 | 37 | 12/12 | 3 | 3 | 205 | 0, 0, 0 | | | |
| main no-lock | 3 | 36 | 12/12 | 217 | 217 | 210 | 0, 0, 0 | | | |
| main no-pad | 3 | 36 | 12/12 | 9 | 9 | 204 | 0, 1, 0 | | | |
| edge | 3 | 12 | 3/3 | 6 | 6 | 147 | 0 | | | |
| edge trust-held | 3 | 12 | 3/3 | 3 | 3 | 142 | 1, 1, 1 | | | |
| foreign | 1 | 2 | 0/0 | 2 | 2 | 11 | 0 | | | |
| block-live | 2 | 18 | 4/4 | 4 | 4 | 72 | 0 | 0 | 0 | **0, 0** |
| block-live no-mark-check | 2 | 18 | 4/4 | 4 | 4 | 87 | 0 | 0 | 0 | 5, 6 |
| block-gap | 2 | 14 | 2/2 | 4 | 2 | 54 | 0 | 0 | 0 | **1, 1** |
| tokens | 2 | 23 | 10/10 | 6 | 9 | 158 | 0 | **0** | **0** | |
| tokens-quiet | 2 | 12 | 0/0 | 2 | 4 | 137 | 0 | **0** | **0** | |
| tokens-quiet no-reread | 2 | 12 | 0/0 | 2 | 4 | 14 | 0 | 1, 1 | 0 | |
| token-gap | 2 | 12 | 2/2 | 4 | 2 | 60 | 0 | **1, 1** | 0 | |
| token-flight | 2 | 12 | 2/2 | 4 | 2 | 60 | 0 | **1, 1** | 0 | |
| routes | 2 | 18 | 6/6 | 6 | 11 | 234 | **0** | 0 | 0 | |
| routes shared-state | 2 | 18 | 6/6 | 6 | 6 | 227 | 0 | 0 | 0 | |
| lockgap | 2 | 23 | 8/8 | **2** | **2** | 157 | 0 | 0 | 0 | |
| lockgap pid-at-take | 2 | 22 | 8/8 | 7 | 7 | 172 | 0 | 0 | 0 | |
| revoke (reported) | 1 | 6 | 0/0 | 1 | 2 | 72 | 0 | 0 | 0 | |

Every design arm passed every check in every run, and every control arm
failed. A first full run (seed 5150) failed twice on the trial's side, no
prediction: a kill aimed at a process picked in advance never came,
because the lock is not fair and that process sent 7 GETs in 54 s while
another sent 24 (the new scenarios now aim at whichever process sends
next); and a sanity floor on how many refreshes happened (5) was above
what one quiet run did (4; it is 3 now).

**P1 held.** 0 requests after the first block answer in 2 of 2 runs. The
receiver (a GET each time) lived, wrote the mark and stopped. Before the
block a kill mid-GET landed and ended a lifetime; after it one process
was killed holding the lock (`after-lock`, proved) and the next took the
lock, continued the lifetime and refused on the mark, as did every other
process and those started after. The trial also sends a kill to a random
live process after the block: none was left to receive it (0 unproved
kills), since every process stops at its next hold. Control
`no-mark-check`: 5 and 6 requests after the block, one from each process
still alive, since each stops only on its own block answer.

**P2 held.** Exactly 1 request after the first block answer in 2 of 2
runs, the kill proved between the answer and the mark each time. The one
request was the next sender's, which found `held` naming the killed pid,
started a lifetime and wrote the mark; then 0. With tokens on it was a
**refresh** both times, not a HEAD: by the time the next sender held the
lock its copy of the token was near expiry, and the refresh comes before
the probe. The token endpoint is behind the same Cloudflare (N33), so
the count is the same.

**P3 held.** 0 spent tokens presented and 0 bad access tokens in every
run of every scenario with tokens on and no kill in the refresh's gap:
`tokens` (2 runs, 12 refreshes, kills mid-GET 4, after the lock 2,
before `held` 2, interrupts 2, all proved), `tokens-quiet` (9 refreshes,
six processes at once, no kill), `block-live`, `block-gap`, `routes`
(15 refreshes) and `lockgap` (14). Control `no-reread`: 1 spent token in
each of 2 runs with no kill, at the second process's first refresh,
after which `login-required` stopped everything (14 GETs in all).

**P4 held**, both ways in. `token-gap`: the kill proved after a granted
refresh and before the save, 2 of 2; `token-flight`: the kill proved with
the refresh in flight after the mock had rotated, 2 of 2. Each run:
exactly 1 spent token presented, by another process after the kill,
which found `held`, started a lifetime (and sent no HEAD), presented the
item's refresh token, got `invalid_grant`, wrote `login-required`; after
that presentation 0 token requests, 0 GETs, 0 HEADs, and every other
process refused.

**P5 held.** 0 violations on stash and on league in 2 of 2 runs, 234
GETs, 4 kills and 2 interrupts mid-GET proved. 6 lifetimes and 11 HEADs:
every (lifetime, route) pair a GET used was probed exactly once, before
its first GET there (one lifetime used one route only), and HEADs at
the mock = probes logged = those pairs. Control `shared-state` (one
limiter state for both routes): it failed the probe check in both runs
(lifetimes sending on a route never probed) but gave **no violation**
in any of the 8 runs made: a merged history over-counts
each route, which is conservative here.

**P6 held, after a change to the sender.** With 2 kills after the lock
and 6 before `held`, all proved: 1 lifetime a run, 1 HEAD a run, 0
violations. As the first prototype ran, it would not have: it wrote its
pid into the lock file as the lock was taken, so a kill between that and
`held` left the lock file naming a dead process the hand-over did not,
and the next sender started a lifetime as `pid-mismatch` (the old README
said so by reading). That order is now the control `pid-at-take`: of 6
kills before `held`, 5 started a lifetime as `pid-mismatch` (one HEAD
each, 0 violations); a kill right after the lock is taken, before the pid
is read, cost nothing under either order. Where a kill before `held`
did not end the lifetime (the one such world examined, from a debugging
run), the killed process had itself written the hand-over on its last
waiting hold, so the pids agreed. What changed is under "Changed in the first
prototype".

**The revoke arm** (reported, not checked): against a mock that revokes
the superseded access token at each refresh, 0 bad access tokens in 72
GETs. Every copy of one item carries one expiry, and a refresh happens
only within the margin of it, so a process holding a superseded copy
always finds it near expiry and reads the item again before using it.
That holds only while every process uses the same margin.

The first trial's arms are as before: no violation in its design arms,
`no-pad` 1 violation in 3 runs (5 in 3 the first time), `edge trust-held`
1 in each of 3, `main trust-held` 0 in 3 (it fails on the lifetime checks,
not on a violation, as before), `no-lock` 0 violations and 217 lifetimes
for 210 GETs.

## Changed in the first prototype

- **Our pid is written into the lock file after `held`**, before the
  hold's first send, not as the lock is taken. The pid found there is
  still read first, under the lock. A kill before `held` now leaves the
  lock file and the hand-over naming the same last sender, so the next
  inherits; a kill after it leaves `held`. A foreign holder (the daemon)
  that writes its pid still ends the lifetime: `foreign` passes.
- **A hold that sends nothing writes nothing.** The first prototype
  rewrote the hand-over, with its own pid, on every hold that found a
  window closed; it now leaves the hand-over and the lock file as the
  last sender left them. (`pid-at-take` keeps the old behaviour whole.)
- A probe whose answer brings no state now sleeps before the next hold
  instead of retaking the lock at once.
- The hand-over's form is `handover v2`: it adds the lifetime's id, which
  the trial reads to count probes a lifetime and a route.
- The trial: the control arms are now checked to fail (each with the
  failure it must show), not only reported; it builds the binary itself
  into the cache's target dir; its first three scenarios and their checks
  are unchanged.

## Decisions the code forced that the design does not state

1. When a sender writes its pid into the lock file: after `held`, before
   the hold's first send (above).
2. A hold that sends nothing (a closed window, a refusal) writes neither
   file, so it neither extends nor ends the lifetime.
3. A refusal for a block or a missing login ends the process (exit 3 or
   4); it does not wait. A refuser in a new lifetime leaves the `held` it
   found.
4. A block met by any request (GET, probe, refresh) writes the mark, and
   the hold then hands over clean: the send completed.
5. A refresh is a send under `held`: a kill mid-refresh ends the lifetime,
   since the token endpoint has its own rate-limit policy (N33) the
   limiter would track. The next sender starts a lifetime but, finding
   the login gone, sends no HEAD.
6. The token is checked only before a send that carries it, a HEAD probe
   included, never on a hold that waits; so refreshes happen at sends.
7. The access token's expiry counts from when the refresh left, not from
   its answer.
8. The gap the design names, "a death between GGG's answer and the
   save", starts when GGG commits the rotation, which is before its
   answer arrives: a kill with the refresh in flight costs the same login
   (`token-flight`).
9. The refresh margin must be one constant for every build that shares
   the item, or a superseded access token can be used (the revoke arm's
   reasoning).
10. A 401 marks that access token rejected: the next hold reads the item
    again and refreshes if the item still holds it. Never exercised: no
    run saw a 401.
11. The item's expiry is on the boot clock with the boot's id; an expiry
    from another boot counts as expired. A keyring item would carry a
    wall-clock expiry; which the design wants is not said.
12. The marks are files that exist or not, replaced whole; the block mark
    stands in for a field of `rails.json`.

## What it does not show

- Linux only: `flock`, `/proc/sys/kernel/random/boot_id`, CLOCK_BOOTTIME.
- A boot, a suspend, another platform.
- The token endpoint's own rate limit (N33), and whether GGG revokes a
  rotated refresh token's whole family on reuse (the mock does not).
- More than one account; a logout; a save the keyring refuses; a full
  disk under the block mark (both the design leaves as the daemon has
  them).
- The rest of the hand-over's value: the rails' streaks and counts, the
  5xx halt and its hour, the anonymous session; the jobs table and a
  row's claim; a body's ingest under the lock (the second doubt).
- An interrupt during a refresh or at a pause point; a kill while a
  process waits for a window (it holds nothing then).
- A violation from confusing two routes: `shared-state` shows the probe
  check catching it, not the mock.
- A mock, loopback, time divided by 20, kills at moments the trial chose;
  no live run.
