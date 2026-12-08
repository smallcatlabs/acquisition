# lanes-0, the porter's instrument

Rules 1, 3 and 4 of `roadmap/briefs/lanes-design.md` (at `3ad101ae`) as
pure Rust functions, a server model independent of them, an exhaustive
search of event sequences, random property cases, and the tightness
tables. It answers question 1 (Never over), the counting-and-timing share
of question 5 (which guards are needed) and question 6 (Tightness) of
`roadmap/briefs/lanes-0.md`.

Not read: `audits/lanes-2026-12/PREDICTIONS.md`.

## Layout

| File | Holds |
| --- | --- |
| `src/policy.rs` | windows, N12's buckets (`bucket_for_policy` ported), the policies the ledger saw, three small synthetic ones |
| `src/pad.rs` | `next_safe_send` and `window_frees_at`, ported from `limiter.rs` as they are (the 429 hold left out: rule 4 replaces it) |
| `src/lane.rs` | rule 1: the count, the drop of an older report, the dating, the history the padding reads, the wait of a lane no report has reached; and the two restatements this model tests (`CountReading::InFlightToo`, `Padding::KnownByStart`) |
| `src/ladder.rs` | rule 4: first length, doubling to the cap, the trial, the table's enders, the run of five |
| `src/when.rs` | rule 3, and `when_may_start`, the one function: blocked by a send in flight on the lane or a trial in flight, else the latest of the count, the unreached wait, the spacing and the closures |
| `src/server.rs` | the server (below) |
| `src/world.rs` | client + server + events; the oracle that classes every counted arrival; replay and the compact event syntax |
| `src/search.rs` | the exhaustive search (after `gate/tests/explore.rs`) |
| `src/tight.rs` | question 6 |
| `src/bin/lanes.rs` | the CLI: `search`, `random`, `replay`, `q6`, `q6-one` |
| `tests/props.rs` | proptest properties |
| `run_suite.sh` | every search result in `results/` |
| `results/` | every printed sequence, table and log |

Build and run only here, with
`CARGO_TARGET_DIR=/tmp/lanes-model-target`.
`B=$CARGO_TARGET_DIR/release/lanes` below.

## 1. The server model's assumptions

| # | Assumption | Source |
| --- | --- | --- |
| S1 | One counter per policy name; every route that reports the name shares it. One account, so one counter for `P`. | N6, N23 |
| S2 | Another client on the account (another tool, the website) spends hits on the same counter; the model calls them *foreign* and keeps them apart from the daemon's own in every window. | N23 ("other tools on the same account share these counters"), N8 |
| S3 | A window `max:period` counts a hit `h` at instant `t` iff `bucket_end(h) + period > t`: the request's timestamp rounds up to the end of its bucket, the entry is never quantized, buckets are half-open `[g, g+b)` (an arrival on a grid point takes the full following bucket), and expiry is exclusive. | N11-N13, N31 (its ratified convention: a model choice, as N31 says) |
| S4 | The other expiry reading, inclusive (`>= t`), is a switch (`--expiry inclusive`). | a model choice |
| S5 | Bucket sizes: 5 s for a rule's first window, 60 s for later ones; the single-window token policy 60 s. Server and client use the same sizes. | N12; N33 and `bucket_for_policy` for the token policy (a model choice: GGG has not said) |
| S6 | Each window's bucket grid has an offset (phase) the client does not know. The search tries 0 ms and 137 ms per window (0 puts the first instant on a grid point, the longest lag); random cases draw it uniformly. | N11 ("not exposed"); the offsets are a model choice |
| S7 | A report is the total per window, post-increment (it includes its own request), with no split between own and foreign hits, and the `restricted-for` of each window. | N5, N25 |
| S8 | A HEAD is not counted and reports the counts at its arrival. A route whose HEAD is counted (N39) is modelled as a flagged route (no HEAD). | N24, N39 |
| S9 | A counted arrival that takes a window over its limit is answered 429 with the full header set; that window's restriction (the triplet's third number) starts; `Retry-After` is the longest restriction left, in whole seconds rounded up; while any window is restricted every request is answered 429. | N5, N25, N33 (GGG's 429s carry headers); the restriction's start and `Retry-After`'s value are a model choice |
| S10 | A request answered 429 is counted in the windows. Switch: `--429-uncounted`. | a model choice (N27 says a 429 spends the invalid-request budget, not whether it counts in the policy; the daemon's limiter assumes it counts; `mock_ggg.py` does not count it) |
| S11 | An answer with no usable report (a 2xx with unusable headers, rule 7; a headerless 5xx, N35) was counted. | N35's conservative reading |
| S12 | A send may reach the server at once or at any later moment up to its deadline (`Start{defer}` then `Arrive`), so arrivals can come in another order than starts. A lost send may or may not have arrived. The deadline is 60 s. | a model choice; `REQUEST_TIMEOUT` (`choke.rs`) for the 60 s |
| S13 | Server and client share one clock. | a model choice: the one-second buffer is what would absorb a skew |
| S14 | Limits do not change during a run; one rule per policy; no Cloudflare layer in the searched worlds (blocks are unit-tested in `ladder.rs` only). | N9, N23 (the legacy policy has two rules), N1-N4, N48: left out |

The replay of journals is not this instrument's; none of these
assumptions was tested against a recorded journal here.

## 2. Bounds and constants

The rules' constants, as the design and the port give them: spacing
200 ms; buffer 1 000 ms; buckets 5 000 / 60 000 ms; the wait of a lane no
report has reached 60 000 ms (75 000 ms in the restated design); the
ladder's floor 60 000 ms, doubling cap 3 600 000 ms, a run of 5; the send
deadline 60 000 ms. Time is integer milliseconds, so 200 ms, 1 s and zero
are distinct.

**The exhaustive search** (`lanes search`) explores every sequence of
events to the stated depth (events, not milliseconds), from each phase
combination, depth-first, skipping a state already explored at least as
deep (a 64-bit hash of the whole world; a collision could hide a branch,
with odds of about 1 in 10^10 at these sizes; each task's memo is cleared
at 2 million entries, which costs time, never coverage). The events:

- `S<r>` / `S<r>d`: time jumps to the instant the rules let route `r`
  start and its send starts (a HEAD when the route is unopened and not
  flagged, else a GET), reaching the server now / later;
- `A<n>`: send `n` reaches the server now;
- `R<n>r`, `R<n>2`, `R<n>5`: send `n` is answered now with its report /
  with a 2xx without a usable report / with a 5xx without one;
- `L<n>`: time advances to send `n`'s deadline and it is lost;
- `F`: a foreign hit lands now;
- `T<ms>`: time advances to one of the three earliest of: each window's
  next grid point and one ms before it, each hit's expiry in each window
  and one ms before it, each closure's end;
- `X`: the daemon restarts (memory lost, closures kept; in-flight sends
  orphaned).

Time never passes an in-flight send's deadline unprocessed. Bounds and
what they could hide:

| Bound | Value | Could hide |
| --- | --- | --- |
| depth | 11 to 13 events (per run, in the results) | anything longer: the searches use small synthetic limits (1:10, 2:10, 9:10 + 1:60) so that a short sequence fills a window; a fault that needs a 15- or 30-hit window full is left to the random cases |
| routes | 1 or 2, both under `P` | three-way merges |
| foreign hits | at most 1 or 2 per run | a fault needing many |
| restarts | 0 or 1 | crash loops |
| phases | offsets 0 and 137 ms per window | an alignment neither gives; the `T` candidates put events on and one ms before grid points |
| time | only the candidate instants above, three per state, and the instants the rules compute | a latency between candidates (an answer arriving 2 ms after its start is reached only by replay, below) |
| replies | report, 2xx without report; 5xx in the `-5xx` runs | 4xx, 401, blocks |

**The random cases** (`tests/props.rs`, `lanes random`) use the six
policies the ledger saw, 1 or 2 routes, each route flagged or not at
random, up to 40 foreign hits, 200 sends, 400 events, all three replies,
losses, four time candidates per state, uniform phases. Choices are
biased (a quarter start a send that arrives at once, a quarter answer one
with its report) so that the large windows fill. `lanes random` tallies
what the cases reached; see section 4.

## 3. Commands

Every result's exact command. Searches use 16 threads
(`--threads`); depth and time per run are on each result file's second
line.

```sh
cd audits/lanes-2026-12/rust
export CARGO_TARGET_DIR=/tmp/lanes-model-target
B=$CARGO_TARGET_DIR/release/lanes
cargo test --release                       # unit tests + the restated properties (3000 cases each)
CASES=200000 cargo test --release --test props          # the restated properties, 200 000 cases each
CASES=100000 cargo test --release --test props -- --ignored --exact <name>   # the as-written ones; outputs in results/prop_<name>.txt
./run_suite.sh                             # every search in results/q1-*.txt, results/q5-*.txt, and results/q6.txt
$B random --restated --cases 50000 --seed 1 --out results/random-restated-seed1.txt   # seeds 1-4
$B random --cases 50000 --seed 5 --out results/random-as-written-seed5.txt
$B replay --policy <name> --phase <ms,...> [config flags] --events <compact>          # any printed sequence
```

Config flags (all commands): `--policy`, `--routes`, `--flag 0,1` (routes
without a HEAD), `--foreign n`, `--restarts n`, `--replies r,2,5`,
`--restated` (the three restatements: `--reading inflight`, `--padding
by-start`, `--unreached 75000`), `--no-inflight`, `--no-unreached`,
`--buffer ms`, `--spacing ms`, `--expiry inclusive`, `--429-uncounted`,
`--no-head`, `--no-defer`, `--no-lose`, `--tick-k`, `--padding
port|by-start`, `--503-uncounted` (offers `U<n>`: send `n` reaches the
origin, which answers a headerless 503 and does not count it),
`--no-ladder` (rule 4 off), `--watch-restriction` (records a GET that
started after a restriction began and reached the server while it held,
class `IntoRestriction`; not an over).

Later runs (8 or 12 threads; each file's first line is its command):

```sh
$B search --policy syn-1-10 --routes 1 --foreign 1 --no-inflight --replies r --no-lose --depth 12 --out results/q5-no-inflight-reached-syn-1-10.txt   # and syn-2-10, each also --restated
$B search [--restated] --policy syn-2-10 --routes 1 --foreign 1 --replies r,2,5 --503-uncounted --depth 12 --out results/case2-{w,r}-1route-503.txt
$B search [--restated] --policy syn-1-10 --routes 2 --foreign 0 --replies r,5 --503-uncounted --depth 10 --out results/case2-{w,r}-2routes-503.txt
CASES=100000 cargo test --release --test props restated_503
$B search [--restated] [--no-ladder] --watch-restriction --policy syn-2-10 --routes 2 --foreign 1 --depth 10 --out results/case3-search*.txt
$B search --restated --padding port|by-start --policy syn-2-10-r10 --routes 2 [--flag 1 --replies r --no-lose --depth 12 | --foreign 1 --depth 10] --out results/F5-search-*.txt
```

The replays behind `results/case1-*.txt`, `case2-overwait.txt`,
`case3-restriction.txt` and `F1`-`F4-*.txt` are printed in those files
(each block opens with its `policy` line; the `F` files with `command:`).

## 4. Results per question, and their strength

Strength, for every "none" below: exhaustive to the stated depth (11 to
13 events) at bucket phases 0 and 137 ms, on synthetic limits (1:10,
2:10, 2:10 with a 10 s restriction, 9:10 + 1:60), 1 or 2 routes, 0 to 2
foreign hits; plus random cases on the six seen policies (200 000
proptest cases per restated property; 4 x 50 000 `lanes random` cases on
each policy). It is not a proof, and a fault needing a long sequence on a
large window is reached only by the random cases.

The oracle's classes, at each GET's arrival, per window: `Over` (the
lane's own hits plus the foreign hits it had been told of exceed `max`:
the design's fault), `UnseenForeign` (over only by foreign hits after the
last report: admitted), `Unshared` (over by a route not yet known to
share the lane: admitted), `EarlierLifetime` (over by hits of the
daemon's previous run).

### Question 1, never over

**As written: no.** `Over` within depth 8 to 9 in every two-route or
foreign-hit run (`results/q1-w-*.txt`), excess 1 within depth; and in
the random cases on every seen policy but the token's (as written,
seed 5: stash 14, stash-list 11, character 200, character-list 12 046,
league 147 of 50 000; the token's 60-hit window was never filled, so it
is not covered). Four distinct faults, most serious first:

- **F1** (rule 1's dating with the held padding). Rule 1: "a send with
  none [no report] is dated at its exchange's end"; held:
  `window_frees_at`. An own hit dated at its exchange's end, which the
  server has already let go, stands in `window_frees_at`'s index for a
  reported foreign hit the server still counts. Sequences in
  `results/F1-dating.txt`: `syn-2-10` phase 137
  `S0,R0r,S0,L1,T65137,F,S0,R2r,S0` (a lost send); `stash-request-limit`
  phase 0,0 with a 2 ms exchange and 14 foreign hits, 16 > 15; and with no
  loss at all, through a 200 ms answer latency alone (`syn-2-10-r10`
  phase 137, `S1,S0,R0r,T5136,T10137,F,S1,R2r,S1`). Fault: the rule's
  dating combined with the held padding, not the model. The current
  daemon's limiter dates a lost send the same way. Restated padding
  `KnownByStart` (below) clears all three.
- **F2** (rule 1's count, two routes). Rule 1: "count = the last report +
  every send started after that report's request". A send that started
  before the held report's request but reached the server after it is in
  neither. `results/F2-literal-count.txt`: `syn-1-10`, two routes,
  `S1d,L0,S1d,S0,A1,R1r,R2r,S0`; and the reviewer's case 1 below. Fault:
  the rule. Restated: `InFlightToo` ("+ every send not yet answered when
  that report's request started"), which clears it.
- **F3** (the 60 s unreached wait). Rule 1: "A lane no report has
  reached waits 60 s after a GET or a POST that brought none".
  `character-list-request-limit` (5:300, bucket 60 s) needs 72 s:
  `S0d,L0,S0,R12,S0,R22,S0,R32,S0,R42,S0,R52,S0` sends a 6th GET at
  360 s, 6 > 5 (`results/F3-unreached.txt`, which also replays it clean
  at 75 s). Fault: the constant. On the synthetic 9:10 + 1:60 window it
  needs 120 s and still fails at 75 s (`q1-r-unreached-flagged.txt`,
  `S0,R02,S0`): the constant must be at least `(period + bucket) / max`
  of every window of every policy a lane may turn out to be.
- **F4** (restart). The first GET of each lifetime on a flagged route, or
  after a failed HEAD, is blind to the previous lifetime's hits:
  `S0,R0r,S0,X,S0` and `S0d,L0,S0,R1r,S0,X,S0,R32,S0`
  (`results/F4-restart.txt`), over by one per restart. Class
  `EarlierLifetime`; it remains in the restated design (lane state is
  not on disk, by the design's scope). Fault: the design's scope, a
  choice to record.

**Restated** (`--restated`: `InFlightToo`, `KnownByStart`, a 75 s
unreached wait): **yes within these bounds**, except F4 and the
synthetic 1:60 window of F3. `results/q1-r-*.txt` (depth 11 to 13) find
only `UnseenForeign` and `Unshared`; the four restated properties
(exclusive and inclusive expiry, 429s counted or not, 503s counted or
not) pass 200 000 / 200 000 / 200 000 / 100 000 cases; `lanes random`
seeds 1 to 4 find no `Over`. That the padding was reached: in seed 1 the
count's deadline bound a start in 4 503 cases on stash, 2 208 on
stash-list, 34 967 on character (`results/random-restated-seed1.txt`).

`KnownByStart`, in words: the window's surely-known own hits are those
answered 2xx (so counted) whose request is the report's own or ended
before the report's request started, and started after the report's
receipt minus the period; the rest of the report's count is dated at
`as_of`; added sends at their end (in flight: not yet). The deadline is
the `(len - max)`-th oldest + period + bucket + buffer, and a reported
restriction and a saturated window both apply.

**F5**, held padding, arithmetic only: while a window reports a
restriction, `next_safe_send` takes `as_of + restricted + bucket +
buffer` and skips the saturation term. It is safe when the restriction
is at least the period (every seen policy: 60 vs 10, 300 vs 300, 30 vs
30) and no hit reaches the server more than the buffer after `as_of`;
a hit of a merged route arriving later could outlive it. No sequence
found: `syn-2-10-r10` (2:10, 10 s restriction), two routes, depth 12 with
no loss and depth 10 with losses, ported padding with the other two
restatements, finds `Over` only through F1
(`results/F5-search-*.txt`). Reported as a gap, not a found fault.

### Question 5, my share

See section 5.

### Question 6, tightness

Burst-then-stall as ported is safe at every phase but completes 75% of
the bound at its worst phases; even pacing at the safe spacing reaches
the bound in a sustained hour and loses part of the first window; the
most any safe rule can complete without learning the phase is the
greedy schedule, matched by a proof. Table and proof: the section
"Question 6, Tightness (detail)" below and `results/q6.txt`. Strength:
simulation over a 20-per-bucket phase grid, fixed latency, no foreign
hits; the bound is proved for that model.

## 5. Guard removals (question 5, my share)

Each removed alone from the restated design (and, where said, from the
design as written), every other guard in force. "Binds" is a sequence
from the base runs (`results/q5-base-*-binding.txt`, `--binding`) after
which the guard alone moved a start later or stopped it: the guard is
reached.

| Guard | Removed: result | Binds (reached) |
| --- | --- | --- |
| one send in flight per lane | **breaks.** Restated: `syn-1-10` `S0d,L0,S0,S0` (`q5-r-no-inflight-*.txt`): a lane no report has reached has no count, and its second GET goes 200 ms after the first. On a reached lane, restated: none within depth 12 (`q5-no-inflight-reached-*-restated.txt`, `syn-1-10` and `syn-2-10`, reports only, no loss). As written it breaks on a reached lane too: `F,S0,R0r,S0,S0` (`syn-1-10`) and `S0,R0r,T5000,S0,S0,S0` (`syn-2-10`), because the ported `known` cut leaves out a send with no end yet. | `S0d,L0,S0` |
| the 60 s unreached wait | **breaks.** `syn-2-10` flagged, `S0,R02,S0,R12,S0` (`q5-r-no-unreached.txt`): GETs without a report follow each other at the spacing. | `S0d,L0,S0,R12` |
| the 1 s buffer | **none within these bounds** under the exclusive expiry (N31): restated 1 route depth 13, 2 routes depth 11; as written 1 route, no foreign, depth 13 (`q5-r-no-buffer-*.txt`, `q5-w-no-buffer-1route-f0.txt`). **Breaks under the inclusive reading**: `S0d,L0,F,S0,R1r,S0` (`q5-r-no-buffer-inclusive.txt`); with the buffer, inclusive: none at depth 13 (`q5-r-buffer-inclusive.txt`). The buffer is what covers the expiry convention (and a clock skew, not modelled). | `F,S0,R0r,S0,R1r`; two routes `S1d,L0,S1,R1r` |
| the 200 ms spacing | **none within these bounds**: restated 1 route depth 13, 2 routes depth 11; as written 1 route depth 13 (`q5-r-no-spacing-*.txt`, `q5-w-no-spacing-1route-f0.txt`). In this model it is pacing, not a limit guard: the count and the in-flight rule hold the windows. Q6's `GreedyServerOnly` drops it at no cost in throughput. | `S0,R0r`; two routes `S1d` |

## The reviewer's three cases

**Case 1: reports ordered by start, counted by arrival.** Two routes,
`syn-2-10` (limit two), both flagged so both GET before either is known
to share; A = route 0 starts at 0, B = route 1 at 200 ms. Both arrival
orders x both delivery orders x {both reports, A without, B without} x
the third send from either route: `results/case1-start-vs-arrival.txt`
(48 replays), sequences in full in `results/case1-sequences.txt`.

- As written: **it breaks.** B arrives first (report 1), A second
  (report 2). Rule 1 keeps B's report (its request started later) and
  drops A's, whatever order the answers come in; the count is 1, and a
  third GET at 400 ms is the 3rd hit of 2: `Over`
  (`S0d,S1d,A1,A0,R1r,R0r,S0`, and `...R0r,R1r,S0`). When A's answer has
  no usable report, that route is still on its own lane and the third
  send is `Unshared` (admitted) or, from that route, waits the unreached
  wait.
- Restated (`InFlightToo`): not over in any of the 24; only the
  admitted `Unshared` remains.
- The smallest correct rule: "count = the held report + every send that
  was not yet answered when the held report's request started"
  (`InFlightToo`). The reviewer's first candidate, "a send stays counted
  until a report from a request that started after it replaces the
  count", is the failing case itself (B started after A and its report
  does not include A); it holds if "started after it" reads "started
  after its answer" (an answered send reached the server before that
  request started, so the report includes it), which is `InFlightToo`.
  The second candidate, "take the larger of the two", fails when the
  other answer has no report: `results/case1-larger-of-fails.txt`
  (`S0,R0r,S0d,S1d,A2,A1,R2r,R12,S0`: B's report 1 is the only one,
  A started before B's request, so it is not added; 3 > 2), and the
  restated reading in the same file waits to 16.4 s.

**Case 2: a headerless 503 the server did not count (N35).** A new event
`U<n>` (`--503-uncounted`): the request reaches the origin, is answered
503 without headers, and is not counted; the counted reading is the
default `R<n>5`. The property must hold in both.

- Exhaustive with both offered: as written, `Over` only through F1, the
  same sequence as without (`case2-w-*.txt`); restated, none
  (`case2-r-1route-503.txt` depth 12, `case2-r-2routes-503.txt` depth
  10). Proptest `restated_503_uncounted_never_over`: 100 000 cases pass.
- Cost when not counted: over-waiting only. The lane counts a hit the
  server does not hold, so it waits until that phantom hit's padded
  expiry (`syn-2-10`: the next GET at 16.2 s rather than at once;
  `results/case2-overwait.txt`), and the first usable report replaces
  the count and ends the over-wait at once (second replay in the same
  file: the next GET at 600 ms). On a lane no report has reached, the
  503 starts the unreached wait either way; rule 4's run of five counts
  it either way.

**Case 3: a report showing a restriction, through the count alone.**
`results/case3-restriction.txt`, each with rule 4 off (`--no-ladder`)
and on, as written and restated (`syn-2-10`, restriction 60 s).

- (a) Both routes on the lane, route 1's GET answered 429 with
  `restricted 60000`, its report held: **the count alone holds every
  route on the lane** until the restriction's end + bucket + buffer (next
  GET at 66.6 s with rule 4 off; at 120.6 s with it on, the ladder's
  Retry-After + 60 s).
- (b) The 429's report is from a request that started *before* the held
  report's (B's GET started later and answered 200): rule 1 drops the
  429's report, so **the count does not see the restriction**; with
  rule 4 off the lane's next GET goes at 16.4 s, into the restriction
  (`IntoRestriction`, a second 429), as written and restated. With rule
  4 on, the closure opened by that 429 holds the lane until 120.4 s: rule
  4 sees the answer whatever rule 1 drops. So the TLA+ side cannot rely on
  the count alone; it holds only while the restricted report is the held
  one. Restatement: a reported restriction is kept whatever report it
  came in, as an absolute end (`received + restricted-for`), the latest
  wins.
- (c) A route not yet known to share (flagged, its own lane) sends under
  the lane's reported restriction, rule 4 on or off: the second 429
  (`S0,R0r,F,S0,R1r,F,S0,R2r,S1`, the last GET at 16.4 s). Admitted by
  the design (the route is not yet on the lane; closures are keyed by
  lane); its cost is one 429 per such route (N27's invalid-request
  budget).
- In the model a restriction is reported only on a 429 (S9: while
  restricted, every request is answered 429), so "the state header's
  restriction field non-zero" and "a 429" are the same report here.
- Search (`case3-search*.txt`, depth 10, two routes, one foreign hit):
  the shortest `IntoRestriction` is a restriction no report had shown (a
  foreign hit caused it, `S1d,L0,S1,R1r,S1,R2r,F,S1`), outside the
  question.

## 6. Ambiguities and gaps in the briefs

Each quoted; the reading implemented first, the other where one is
switchable.

### `lanes-design.md`

1. Rule 1: "every send started after that report's request". Started is
   not arrived: a send that started before the report's request but
   reached the server after it is in neither the report nor the sum.
   With one send in flight per lane this cannot happen in a lane, but it
   can when two routes turn out to share a lane (finding F2) and whenever
   the in-flight guard is out. Implemented: the words (`Literal`).
   Restatement tested: "... plus every send not yet answered when that
   report's request started" (`InFlightToo`, `--reading inflight`).
2. Rule 1: "with none it is dated at its exchange's end", together with
   the held padding ("Held: the padding arithmetic"). The date is safe for
   the hit itself, but `window_frees_at` indexes the dated own hits as if
   each were one of the report's hits; a late-dated hit that the server
   no longer counts then stands in for a reported foreign hit that it
   still counts (finding F1). Implemented: the port. Restatement tested:
   `Padding::KnownByStart` (`--padding by-start`).
3. Rule 1: "A lane no report has reached waits 60 s after a GET or a POST
   that brought none". (a) After its start or its end: implemented, its
   end. (b) 60 s is shorter than `(period + bucket) / max` of
   `character-list-request-limit`'s `5:300` window (72 s) (finding F3).
   (c) A lost send "brought none": implemented so. (d) A HEAD's failure
   does not start the wait (the words name a GET or a POST).
4. Rule 1: "A route sends on a lane of its own until a report names its
   policy". Whether a report that is dropped (older than the held one)
   still names the policy and moves the route: implemented, it does.
5. Rule 1: "One send is in flight per lane." When two routes merge, the
   lane can hold two sends in flight at once; the rule is read as a
   precondition of a start, not an invariant.
6. Rule 4: "Only the trial's answer changes a closure." A 429 from a send
   that is not the trial (one in flight when the closure opened, or one
   from a route that merged later) is ignored. Implemented so.
7. Rule 4's table, the run: "five in a row: a 5xx, or a 4xx of GGG's but
   401 and 429". What breaks a run is not said. Implemented: a 2xx, a 429
   and a 401 reset it; a lost send leaves it.
8. Rule 4: "The same answer closes it again". For a run's closure, a 429
   as the trial's answer: implemented as "any other" (closed again at its
   rung); it does not open a 429 closure with its own `Retry-After`.
9. Rule 4's table: a block is "ended by any answer of GGG's own".
   Implemented: every answer but a block and none, an origin 5xx counted
   as GGG's own.
10. Rule 4 and the lane's key: a closure "is kept on disk" and keyed by
    the lane, but a route on a lane of its own moves to its policy's lane
    when a report names it; a closure keyed to the old lane is left
    behind. ("Step 1 keys a lane's closure by its route ... step 2 moves
    it to the lane" does not say what happens at the move.)
11. Rule 2 with a restart: "A failed HEAD does not close the lane. It
    opens anyway, and the first GET teaches it", and the flagged routes
    take no HEAD; with lane state not on disk ("Not in scope: ... any lane
    state kept on disk"), the first GET of each lifetime on such a route
    is blind to the hits of the lifetime before (finding F4).
12. "Held: the padding arithmetic (`next_safe_send`, `window_frees_at`)":
    besides F1, the held code skips the saturation check while a window
    reports a restriction (finding F5), and its `known` cut (own hits
    within one period of `as_of`) makes it wait a whole extra period at
    some phases (question 6).
13. Rule 3: whether the 200 ms carries across a restart. Implemented: it
    does not (memory).
14. Rule 1: "with none it is dated at its exchange's end": a send still
    in flight has no end. Implemented: it is counted, but dated after
    every other hit, so the ported `known` cut leaves it out (section 5,
    the in-flight row).
15. Rule 1: "A report from an older request is dropped", together with
    a reported restriction: the restriction is dropped with it (case 3
    (b)). Implemented: the words.
16. N35's headerless 503: whether it was counted. Implemented: counted
    (S11); `--503-uncounted` offers the other reading beside it.

### `lanes-0.md`

1. Question 1: "the foreign hits last reported". Implemented: the
   foreign hits that had reached the server before the request whose
   report the lane held when the send started, and still count at the
   send's arrival. Another reading, the foreign share of that report as
   a fixed number, would grant hits that have since aged out.
2. Question 1's events do not include a restart, yet the lane's state
   is not on disk; the model adds one (`X`) and classes what it finds
   apart (`EarlierLifetime`).
3. Question 6: "with the bucket's phase unknown to the client". The
   phase is not exposed (N11), but a rule may learn it from the reports
   (a count drops at a bucket's end). "The most any safe rule could" is
   a matched bound only for rules that do not; a rule that learns the
   phase can approach `max / period`, which for these policies is up to
   three times more. Restated here as "phase unknown and not learned".
4. Question 6: "from an empty window and in a sustained hour" are two
   measures; both are given, with the first window beside them.
5. Question 5 names "the single trial", "the ladder's 60 s" and "the
   doubling" too; those are the TLA+ model's (question 2), not this
   instrument's.

## 7. What is left out

- Rule 2 beyond the method of a route's first send: the opening step's
  401 and block outcomes ("the route stays unopened"), the counted HEAD
  of N39 as a HEAD (it is a flagged route here), and the flag table.
- Rules 5 to 7 (running at the wire, the token, a body stands) and the
  job states: the TLA+ model's. Rule 7's "the send stays counted" is
  here only as the 2xx without a usable report.
- Question 2's crashes at any instant and the closure file; question 3
  (no wedge); question 4 (jobs); the guards of question 5 that are the
  ladder's (the single trial, the ladder's 60 s, the doubling).
- Blocks and Cloudflare (N1-N4, N28, N48, N49) in the searched worlds; a
  4xx of GGG's, a 401.
- More than one account, more than one policy in a world (two policies
  are independent by N6, so a second one adds nothing to question 1 but
  the spacing), Ip-scoped rules, a policy of two rules, a limit that
  changes (N9), a clock skew, a server bucket size that differs from
  N12's.
- The replay of recorded journals.
- Question 6 for a rule that learns the bucket phase; question 6 with
  foreign hits, losses or variable latency.

## Question 6, Tightness (detail)

Command: `$B q6 --steps 20 --out results/q6.txt` (3 s). Table:
`results/q6.txt`.

Shared inputs, every strategy: one route, one policy, an unbounded
backlog from t = 0; the client holds a report of 0 hits taken just before
t = 0 (a free HEAD) and so knows the limits; no foreign hits; each send
reaches the server 50 ms after it starts and is answered at 100 ms, always
with a usable report; the spacing (200 ms) and one send in flight bind
every strategy but `GreedyServerOnly`; the bucket phase is drawn from a
grid of 20 offsets per bucket per window (400 combinations for two
windows), and no strategy learns it. "first" counts answers within the
longest period from t = 0 (the empty window), "hour" within the first
hour, "2nd hour" within the second (sustained). Ranges are min..max over
the phases; "over" is the most 429s any phase met in two hours.

| Policy | burst-then-stall (ported) first / hour / 2nd hour | even pacing, safe first / hour | the most (bound) first / hour |
| --- | --- | --- | --- |
| stash 15:10, 30:300 | 30 / 225..300 / 225..300 | 25 / 300 | 30 / 300 |
| stash-list 10:15, 30:60 | 30 / 670..840 / 670..840 | 15 / 900 | 30 / 900 |
| character 5:10, 30:300 | 30 / 225..300 / 225..300 | 25 / 300 | 30 / 300 |
| character-list 2:10, 5:300 | 5 / 35..50 / 35..50 | 5 / 50 | 5 / 50 |
| league 5:10, 10:60 | 10 / 265..300 / 265..300 | 5 / 300 | 10 / 300 |
| token 60:30 | 60 / 2400 / 2356 | 20 / 2400 | 60 / 2400 |

**The bound, and why it is matched.** With expiry exclusive (S3) and the
phase unknown and not learned:

1. *Necessary.* Take any schedule whose arrivals `a_i` have
   `a_{i+max} - a_i < period + bucket` for some window and some `i`. The
   phase that puts a grid point exactly at `a_i` gives `a_i` the bucket
   end `a_i + bucket`, so it still counts at `a_{i+max}`, as do the
   `max - 1` arrivals between (bucket ends are monotone): `max + 1`
   counted, over. A rule safe for every phase therefore keeps
   `a_{i+max} - a_i >= period + bucket` in every window.
2. *Sufficient.* If it keeps that, a hit `a_j` with `j <= i - max` has
   `bucket_end(a_j) <= a_j + bucket <= a_i - period`, so it no longer
   counts at `a_i`: at most `max - 1` earlier hits count. Safe at every
   phase.
3. *Greedy is the most.* The constraints are of the form
   `a_i >= a_{i-k} + d_k` (and `a_i >= a_{i-1} + 200 ms` under the
   design's spacing and in-flight rule); the earliest feasible schedule
   has `a_i^greedy <= a_i` for every feasible schedule and every `i`
   (induction on `i`), so no schedule completes more by any horizon.

`Greedy` is that schedule; it met no 429 at any phase. So the "most"
column is the most any rule can complete under these inputs; the bound
column equals `max / (period + bucket)` of the binding window in the
sustained hour (stash 30 per 360 s = 300/h). `GreedyServerOnly` drops the
spacing and the in-flight rule and completes the same counts: neither
costs throughput here. Under the inclusive reading (S4) the constraint is
`> period + bucket` (one more millisecond per cycle; `Greedy` taken to
the millisecond meets 429s there, the table says how many), the counts
are the same within one per hour.

**Findings.**

- The ported burst-then-stall is safe at every phase, but at some phases
  completes 75% of the bound (stash 225 of 300 an hour; stash-list 670 of
  900). Cause, traced with `$B q6-one --policy stash-request-limit --phase
  1250,15000` and `LANES_TRACE=1`: `window_frees_at` counts as known only
  own hits within one period of `as_of`; hits of the previous burst older
  than that are still counted by the server (bucket lag up to 60 s) and
  fill the window, so `known` holds fewer than `max`, and the fallback
  `known.first()` (the first hit of the newest burst) makes it wait a
  whole further period: 15 sends for a 361 s cycle instead of 30. At the
  best phase it reaches the bound (the ledger's ten ~343 s holds of 30
  sends each are consistent with such a phase).
- Even pacing at the safe spacing `(period + bucket) / max` reaches the
  bound in a sustained hour but loses the initial burst (stash 25 vs 30
  in the first 300 s). N26's design note ("even pacing at ~period/hits
  spacing ... ~20% faster") is `EvenNaive` here: it is over the limit at
  every phase tried (690 429s in two hours on stash), because a hit's
  bucket keeps it counted up to `bucket` past `period`.
- The 1 s buffer costs little in the sustained hour: token 2356 vs 2400
  for burst-then-stall (2%), `EvenBuffered` 299 vs 300 on stash.
- Gap left: a rule that learns the phase from the reports is not bounded
  by this; the naive rate (`EvenNaive`'s counts, up to three times the
  bound for the token policy) is then the ceiling, unproven.
