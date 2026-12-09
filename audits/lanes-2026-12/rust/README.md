# lanes-0, the porter's instrument

Rules 1, 3 and 4 of `roadmap/briefs/lanes-design.md` (at `3ad101ae`) as
pure Rust functions, a server model independent of them, an exhaustive
search of event sequences, random property cases, and the tightness
tables. It answers question 1 (Never over), the counting-and-timing share
of question 5 (which guards are needed) and question 6 (Tightness) of
`roadmap/briefs/lanes-0.md`.

Not read: `audits/lanes-2026-12/PREDICTIONS.md`.

## Round 4: two rules that need no grid and no clock agreement

**What both rules rest on.** Under the fitted server and under an exact
sliding window, no hit is counted longer than one period after it
arrived; only the refuted rounding-up reading keeps one longer. Every
hit a report counts had arrived by the time the client received the
report, on the client's own monotonic clock.

**Rule B, report-only** (`Padding::ReportOnly { m, pen }`,
`--padding report-only:<m>`).
- Per window, the lane holds the held report's count `c` under rule 1's
  restated count, and `T`, the report's receipt moved to the end of
  every added send that has ended.
- The window counts `c` until `T + P + m`. From then on it counts only
  the added sends not yet answered.

**Rule B2** (`Padding::Arrival { m, pen }`, `--padding arrival:<m>`).
- `KnownByStart` with its `P - b` cut, and the deadline `+ P + m` in
  place of `+ P + b + buffer`. The cut uses the fitted bucket size,
  never its phase.

**The fallback** (`--fallback`; `pen` above). A lane that draws a 429
adds `b + 1 s` to every wait for the rest of the lifetime. `b` is the
fitted bucket.

Results are in `results/r4/`; the batch is `run_r4.sh`.

### Q6 with B and B2 (`results/r4/q6-floor.txt`, the fitted server)

Each cell is first window / first hour / second hour; "100 tabs" is the
seconds to the 100th answer from a cold start. 60 runs per cell: 3
skews x 20 start offsets.

| Policy | (a) ported | (b) KnownByStart | (c) bucket m=250 | **B m=0** | **B m=100** | B2 m=0 | B2 m=100 | (d) the most |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **stash** | 30 / 300 / 300 | 30 / 300 / 300 | 30..60 / 360..390 / 360 | **30 / 360 / 330** | 30 / 360 / 330 | 30 / 255..360 / 213..360 | 30 / 270..360 / 270..360 | 30..60 / 360..390 / 360 |
| stash: 100 tabs | 1085 s | 1085 s | 845..902 s | **949 s** | 950 s | 902..1203 s | 903..1203 s | 845..902 s |
| stash-list | 30 / 940..970 / 940..970 | 30 / 810..840 / 790..840 | 30..50 / 1800..1820 / 1800 | 30..40 / 1316..1331 / 1310..1325 | 30..40 / 1311..1329 / 1305..1320 | 29..40 / 1350..1420 / 1373..1397 | 30..40 / 1410..1423 / 1410 | 1800 |
| **character** | 30 / 300 / 300 | 30 / 300 / 300 | 30..45 / 360..375 / 360 | **30 / 325 / 305** | 30 / 320 / 310 | 30 / 210..360 / 210..360 | 30 / 210..360 / 210..360 | 360 |
| character: 100 tabs | 1100 s | 1100 s | 863..911 s | 1078 s | 1080 s | 911..1271 s | 912..1253 s | 863..911 s |
| character-list | 5 / 50 / 50 | 5 / 50 / 50 | 5..10 / 60..65 / 60 | 5 / 60 / 55 | 5 / 60 / 55 | 5 / 42..60 / 42..60 | 5 / 42..60 / 42..60 | 60 |
| league | 10..15 / 300..314 / 300..309 | 10..15 / 295..324 / 293..323 | 10..20 / 600..610 / 600 | 10..19 / 538..552 / 531..536 | 10..19 / 500..549 / 500..525 | 10..16 / 542..556 / 533..551 | 10..15 / 541..566 / 549..564 | 600 |
| token | 60 / 2400 / 2356 | 60 / 2100 / 2100 | 60..73 / 6639..7209 / 6640..7200 | 60 / 5160 / 5160 | 60 / 5160 / 5160 | 60 / 7105..7140 / 7087..7140 | 60 / 7171 / 7169 | 7200 |

**B on stash averages about 342 an hour,** as the hand estimate said:
30 sends per 315.8 s cycle, which is made of:
- 15 sends at the 200 ms spacing (2.9 s);
- the short window's wait, `T + 10 s`;
- 15 more sends (2.8 s);
- then `T + 300 s` from the 30th receipt.

The hour counts read 360 and 330 only because whole bursts fall into
whole hours (two hours: 690). On character, B averages about 315 (six
bursts of 5 with 10 s waits), against 300 for (a) and (b).

**B2 is uneven.** Its `P - b` cut leaves the oldest hits of a burst
unnamed, and they are dated at the last receipt. At some start
offsets that stretches a cycle (stash 213 an hour). It beats B only on
the token and stash-list.

**100 stash tabs from a cold start:**

| Rule | Time |
| --- | --- |
| (a) ported | 18.1 min |
| **B** | **15.8 min** |
| (c) bucket arithmetic | 14.1..15.0 min |
| B2 | 15.0..20.0 min |

### Q1 for B and B2

**Never over beyond the admitted classes, under the fitted and the
sliding server, with m = 0.**

| Run | B m=0 | B2 m=0 |
| --- | --- | --- |
| syn-2-10, 1 route, 2 foreign hits, depth 11, fitted | only `UnseenForeign` | only `UnseenForeign` |
| the same, sliding | only `UnseenForeign` | only `UnseenForeign` |
| syn-1-10, 2 routes, 1 foreign hit, depth 10, fitted | `UnseenForeign`, `Unshared` | the same |
| the same, sliding | `UnseenForeign`, `Unshared` | the same |
| syn-9-10-1-60, a route that takes no HEAD, depth 12 | nothing | nothing |
| property, 50,000 cases, fitted / sliding | pass / pass | pass / pass |

B with m = 100 gives the same five results (`results/r4/B100-*.txt`).

**The #504 sequence** (`S0,R0r,S0,R1r,T5136,T10137,F,S0,R2r,S0`,
fitted server).
- B and B2 send #3 at 20,137 ms with m = 0 (20,237 with m = 100). The
  server counts 1: the report's receipt was 10,137.
- On the sliding server the sequence's own #2 meets a 429. Send #1's hit
  is still in the window at 10,137, so with the foreign hit that is
  `UnseenForeign`, which the design admits. The sequence was timed for
  the floored server.

### Rounding up: the cost, with and without the fallback

Server: `--expiry exclusive`, the old S3 model with its sizes;
`results/r4/q6-exclusive*.txt`. Each cell is 429s in 2 h.

| Policy | B m=0 | B m=0, fallback | B2 m=0 | B2 m=0, fallback |
| --- | --- | --- | --- | --- |
| stash | 2..9 | **1** | 22..24 | **1** |
| stash-list | 27..38 | **1** | 90..96 | **1** |
| character | 17..61 | **1** | 85..97 | **1** |
| character-list | 11..14 | **1** | 22..24 | **1** |
| league | 7..31 | **1** | 31..61 | **1** |
| token | 80..81 | 60..61 | 120 | 99..106 |

- **Before each 429: 1 hit over per window** (2 on the token). The first
  over is at depth 7 in the exhaustive search: `S0d,L0,S0,R1r,S0,R2r,S0`.
- **Without the fallback the over recurs.** For B, intermittently (2..9
  times in 2 h on stash, about 22 cycles). For B2, nearly every cycle.
- **With the fallback: one over per lane per lifetime**, on every policy
  but the token.
  - The token's exception is the model, not the rule. Old S3 gives the
    token a 60 s bucket; the fallback adds the fitted 5 s.
  - Against a rounding-up server with 5 s buckets
    (`--fitted-sizes`), B never goes over at all on the token, and B2
    goes over once.
  - So the fallback should add the daemon's `bucket_for_policy` size
    (60 s for the token), not the fitted one.
- **Rate with the fallback** under rounding up: stash 226..300 (B),
  character 240..250.

### Q5 for B

| Guard | Result |
| --- | --- |
| one send in flight per lane | **needed**: `S0d,L0,S0,S0` (syn-1-10) |
| the unreached wait | **needed, and 60 s suffices**: 60,000 none at depth 12; 59,999 over with `S0,R02,S0`; removed, `S0,R02,S0,R12,S0` |
| the 200 ms spacing | not needed (depth 11, 1 route, 1 foreign hit) |
| the margin m, under an inclusive-expiry sliding server | **m = 0 breaks** |

The m = 0 witness is `S0d,L0,S0d,T60249,A1,R1r,S0,R2r,S0`. A send
arrives and is answered at the same instant, 60,249, and the next goes
at exactly `T + P` = 70,249, where an inclusive window still counts it.
- m = 100 ms: none at depth 10.
- B2 is the same: m = 0 breaks (`S0d,L0,S0,R1r,S0,R2r,S0`), m = 100
  none.
- Any m of 1 ms or more closes this in the model; 100 ms also covers a
  real arrival and receipt being a few milliseconds apart.

### The mock

B and B2 are safe on the mock's exact sliding window (above), so for
them the daemon's tests and GGG agree. That is unlike bucket
arithmetic, which goes over on the mock.

The mock understates B's rate where 60 s windows are involved:
stash-list 1130..1140 an hour on the mock against 1310..1331.

### The concept count

Read off this crate's implementation (`src/lane.rs`, `src/pad.rs`).

| Rule | What a lane holds | What it must know of the server | Branches in "when may I send" |
| --- | --- | --- | --- |
| (a) ported | the held report (counts, restriction), its `as_of`, every own hit's exchange end | period; a bucket size per window (the daemon's table); the 1 s buffer | 5: restricted; saturated; the `known` cut; enough known; else the fallback |
| (b) KnownByStart | the held report and its request (id, start, receipt); every own send's start, end and 2xx | period; a bucket size; the buffer | 9: restricted; saturated; 5 conditions naming an own hit; the clamp; an added send in flight |
| (c) bucket arithmetic | as (b) | period; the fitted bucket size; **the grid's phase (UTC); the clock within m of GGG's** | 9, as (b), plus three bucket functions |
| **B** | **the held report's counts, `T`, and how many added sends are unanswered** | **the period** (and m) | **3: restricted; saturated; room for the unanswered after `T + P`** |
| B2 | as (b) | period; the fitted bucket size (for the cut); m | 9, as (b) |

Every rule also has rule 1's restated count, which picks the added
sends: two conditions, three for the restated reading.

### What round 4 did not check

- B with m = 100, the margin the brief states, has the exhaustive
  search under the fitted and the sliding server
  (`results/r4/B100-*.txt`, the same five bounds as m = 0, with the
  same result: only `UnseenForeign` and `Unshared`, and nothing on the
  route that takes no HEAD). It has no property run.
- The fallback was not searched exhaustively: the search stops at the
  first over, so overs per lifetime come from the 2-hour loop.
- Restarts (F4).
- B's behaviour with foreign hits in the Q6 loop.
- Skew is irrelevant to B by construction: its times are all local.
  The properties still draw a skew.

## Round 3: the fitted server, bucket arithmetic, surprises

**What round 3 changes.** The server this section describes is now the
default.
- The old readings remain as switches: `--expiry exclusive|inclusive`
  for S3 and its inclusive twin, and `--expiry sliding` for the mock's
  exact window.
- Round 3 **supersedes**:
  - the server reading under sections 4 (Q1), 5 (Q5) and "Question 6,
    Tightness (detail)";
  - `results/q6.txt`;
  - F3's 72 s;
  - the 75 s unreached wait.

  Those stay as the record of the S3 model.
- Results are in `results/r3/`; the batch is `run_r3.sh`.

**The server.**
- **The grid.** A hit counts from the start of its bucket. Buckets sit
  on a fixed grid at multiples of the bucket size of UTC (`Expiry::Floor`).
- **Bucket sizes** (`policy::fitted_bucket`):
  - 5 s for a rule's first window, 60 s for every later one;
  - the token policy's single window takes 5 s. The fit allows 5 s or
    10 s; 5 s is the finer grid, so it is the stricter server and the
    safer client belief.
  - The windows the data did not separate (character 5:10,
    character-list 5:300, league) take these positional sizes.
- **Clock skew.** The client's clock differs from the server's by up to
  250 ms either way. The search tries skews of -250, 0 and +250 ms, the
  same in every window; the properties draw any skew in [-250, 250].
- **Arrival.** A send arrives anywhere inside its exchange, as before.

**The candidate rule: bucket arithmetic** (`Padding::Bucket(m)`,
`--padding bucket:<m>`, `src/lane.rs`).
- **The grid.** The client takes the grid at multiples of the bucket on
  its own clock. An exchange `[start, end]` may have arrived in any
  bucket from `floor((start - m) / b)` to `floor((end + m) / b)`.
- **Naming hits.** An own hit is named in a report only if:
  - it is the report's request, or it ended before that request started
    and was answered 2xx; and
  - its earliest possible bucket still counts when the report arrived,
    as late as that arrival can be.
- **Dating hits.**
  - A named hit leaves at its latest bucket + `P/b`.
  - The report's other hits are taken as arrived in the bucket of its
    receipt, the newest they can be.
  - The sends added after the report (rule 1's restated count) are
    dated by their ends; one still in flight never leaves.
- **When to send.** The next send may start at the boundary after which
  the count it can prove is under the limit, plus `m`. A reported
  restriction holds until `as_of + restricted + 2m`.
- No buffer: the margin replaces it.

### Question 6 under the fitted server

`$B q6 --out results/r3/q6-floor.txt` (3 s). Runs cover 3 skews x 20
start offsets in a minute, 2 hours each, one route, no foreign hits. A
send arrives 50 ms after its start and is answered at 100 ms. The
spacing and one send in flight hold for every rule but the server-only
bound.
- **first**: answers within the longest period from the start.
- **hour**: the sustained count, answers in the second hour.

| Policy | (a) ported, on main | (b) `KnownByStart`, P-b cut | (c) bucket arithmetic m = 250 ms / 500 ms / 1 s | (d) the most any safe rule can do (greedy, grid known) | server-only bound `M x 3600 / P` |
| --- | --- | --- | --- | --- | --- |
| **stash** 15:10, 30:300 | 30 / **300** | 30 / **300** | 30..60 / **360** (all three) | 30..60 / 360 | 360 |
| stash-list 10:15, 30:60 | 30 / 940..970 | 30 / 790..840 | 30..50 / 1800 (all three) | 30..50 / 1800 | 1800 |
| **character** 5:10, 30:300 | 30 / **300** | 30 / **300** | 30..45 / **360** (all three) | 30..45 / 360 | 360 |
| character-list 2:10, 5:300 | 5 / 50 | 5 / 50 | 5..10 / 60 (all three) | 5..10 / 60 | 60 |
| league 5:10, 10:60 | 10..15 / 300..309 | 10..15 / 293..323 | 10..20 / 600 (all three) | 10..20 / 600 | 600 |
| token 60:30 | 60 / 2356 | 60 / 2100 | 60..73 / 6640..7200; 60..71 / 6480..7200; 60..70 / 5970..6480 | 60..73 / 7200 | 7200 |

**Stash and character, what a refresh is made of.**
- **(a) and (b): 300 an hour**, five sixths of the server's 360.
  - Each waits `oldest + P + b + buffer`, a 361 s cycle for 30 sends,
    while a floored hit leaves within `P` (300 s).
  - Under the fitted server neither falls to the 225 of round 2's worst
    phases.
- **(c): 360 an hour at every margin tried**, the bound. It also gets up
  to twice the long window's count in the first 300 s, when the start
  falls late in a UTC minute.
- **The margin costs only the token** (7200 → 5970..6480 at m = 1 s):
  its window is 30 s, so a margin per cycle is a larger share.
- **Why (a) gets 940..970 on stash-list:** its 60 s bucket term pads a
  60 s window by a whole bucket.

**(d), the upper bound.**
- **The server's own rule caps any client.** Under the fitted server
  with the grid known, the server counts at an arrival exactly the hits
  of the `n = P/b` buckets ending at the arrival's bucket. So any
  schedule that is never over holds at most `M` arrivals in every
  aligned block of `n` buckets.
- **That gives the hourly cap.** An hour is `3600/P` such blocks, plus
  one partial block at the edges. Hence at most `M x 3600 / P` in a
  sustained hour (the last column), for the binding window.
- **The greedy schedule attains the most under the spacing and one in
  flight.** It sends at the earliest instant the server would accept,
  knowing the grid and every arrival.
  - Moving an arrival earlier never makes its hit leave later: the
    floor is monotone.
  - So by induction the greedy's `i`-th arrival is no later than that
    of any schedule that is never over, and no rule completes more by
    any horizon.
  - The greedy meets the server-only bound in every sustained hour, so
    the spacing and the in-flight rule cost nothing.
- **Bucket arithmetic matches (d)** on every policy but the token at
  m ≥ 250 ms.

### Question 1: bucket arithmetic under the fitted server

**Verdict: never over, beyond the admitted cases, within these bounds,
with m = 250 ms against skews up to 250 ms.**

| Run | Result |
| --- | --- |
| `syn-2-10`, 1 route, 2 foreign hits, depth 12, skews -250/0/250 (832 M nodes, 319 s, 2 threads) | only `UnseenForeign` |
| `syn-1-10`, 2 routes, 1 foreign hit, depth 10 (613 M nodes, 233 s) | only `UnseenForeign` and `Unshared` |
| `syn-9-10-1-60`, flagged route (no HEAD), depth 12 | nothing |
| proptest `bucket_m250_never_over`, `bucket_m250_503_uncounted_never_over` | 100 000 cases each, any skew in [-250, 250], pass |
| `lanes random --padding bucket:250 --skew-range 250`, 20 000 cases per policy | no `Over` |

In the random cases, the count held a start in:

| Policy | Cases | Reached a report at the limit |
| --- | --- | --- |
| stash | 3,450 | 160 |
| stash-list | 1,651 | 50 |
| character | 13,878 | 924 |
| character-list | 18,986 | 8,934 |
| league | 14,376 | 1,097 |

The token's 60-hit window was never filled, so it is not covered.

`results/r3/ba250-*.txt` and `random-ba250.txt` hold these. The restated
design (`KnownByStart`) under the same skews: none at depth 12, 2
foreign hits (`r-floor-*`); `restated_skewed_never_over` passes 100 000
cases.

**What each padding mode does with F1/#504**
(`S0,R0r,S0,R1r,T5136,T10137,F,S0,R2r,S0` on `syn-2-10`):

| Mode | Skew | The next send | Result |
| --- | --- | --- | --- |
| (a) ported | 0 or 137 ms | 16,200 | **over**: 3 > 2. It dated the foreign hit by the ended own hit |
| (b) `KnownByStart` | 0 or 137 ms | 26,137 | count 1, safe |
| (c) bucket m = 250 | 0 or 137 ms | 20,250 | count 1, safe; 5.9 s sooner than (b) |
| (c) bucket m = 0 | 137 ms | 20,000 | **over** |

(c) is safe here because the unnamed foreign hit is taken as arrived
in its report's bucket `[10 000, 15 000)`, so it leaves at 20 000.

**The margin it needs: m must cover the clock error, and nothing
else.** The rule already takes the whole exchange as the arrival
interval.
- **m = 0** breaks under a 250 ms skew:
  `T4999,S0,L0,S0,R1r,S0,R2r,S0` (`ba0-*-f0-d10.txt`).
  - Two hits at 64 999 and 65 199 sit, on the server's clock, in the
    bucket starting at 60 250.
  - The client believes the first leaves at 70 000 and sends then; it
    is counted until 70 250.
  - With m = 0, 10,569 of 20,000 character-list cases go over
    (`random-ba0.txt`).
- **m = 250 at a skew of 300** breaks the same way:
  `T4749,S0,L0,S0,R1r,S0,R2r,S0` (`ba250-skew300-*`).
- **m = 250 at any skew within ±250:** none.

The data put the clock within about 0.1 s of GGG's. **m = 250 ms has
2.5x headroom, and costs nothing on stash and character.** One
condition: the daemon must know its skew is within m.
- `Date` has whole seconds, so one answer bounds the skew only to about
  1 s.
- Keeping the running minimum and maximum of `received - Date` over
  many answers narrows it to about 0.1 s, as `replay/real` did.

That is a new mechanism, the owner's call.

**The cost of a wrong grid** (`q6 --expiry sliding|exclusive`,
`results/r3/q6-sliding.txt`, `q6-exclusive.txt`, and the exhaustive
runs `ba250-sliding-*`, `ba250-exclusive-*`).
- **Per window: 1 hit over, then a report corrects it.** The 429's
  report carries the restriction, which holds the lane.
- One case is worse: the token under a rounding-up server reaches 2
  over in the steady-state loop.
- **The first over comes on:**
  - stash: the 16th to 47th own send;
  - character: the 6th to 37th;
  - character-list: the 3rd to 9th.
- **The over recurs every cycle** if nothing stops it: 22..25 429s in
  2 h on stash, 76..97 on character.
  - Rule 4's ladder, which this loop does not run, closes the lane at
    the first one.
  - The restriction costs 60 s (short window) or 300 s (long window).
- **Rate against the wrong server falls below (a):** stash 186 an hour
  against a sliding server. That is the restrictions' cost.
- Exhaustive, `syn-2-10` depth 10, 1 foreign hit: the largest excess is
  1, under both the sliding and the rounding-up server.

### Surprises (the owner's addition)

`src/surprise.rs` (`detect`) holds three detectors as pure functions
over what the client holds: its own sends on the lane in this lifetime,
with their exchange intervals; the grid it believes, within `m`; and
one report. They only log. `replay/surprise.py` is the same arithmetic
over the journals. In each detector, "least" and "most" are the own
hits the grid allows in the report.

| Detector | Trips when | What it proves |
| --- | --- | --- |
| (a) | the answer is a 429, or the report shows a restriction | the server judged a window full; not whose hits filled it |
| (b) | the report is above the most the client's own sends can explain: own sends that started before the receipt and whose latest bucket still counts at the request's earliest arrival, plus the request itself if counted | the window holds a hit the client cannot name. That is another client, an earlier lifetime, **or an own hit living longer than the grid allows** (a sliding or rounding-up server). It cannot tell these apart |
| (c) | the report is below the least the grid requires: own 2xx sends that ended before the request started and whose earliest bucket still counts at the receipt's latest arrival, plus the request | the grid is wrong in the direction that frees hits **earlier** than believed (or a 2xx was not counted). No other client can cause it. It can judge only when the least is at least 2; the request alone is 1 |

**1. The real journals, as each client saw them** (per dataset,
lifetime and policy, only that lane's own sends in view; reports
deduplicated across the spike copies; `replay/real/surprise-*.txt`).

At 0.3 s arrival uncertainty for Rust ends and a 0.25 s skew:

| Policy, window | Source | Reports | (c) judged | (c) trips | (b) trips |
| --- | --- | --- | --- | --- | --- |
| stash 15:10 | Rust | 5,168 | 3,899 | **0** | 0 |
| stash 15:10 | Qt | 5,425 | 5,047 | **0** | 0 |
| stash 30:300 | Rust | 5,168 | 4,454 | **0** | 39 |
| stash 30:300 | Qt | 5,425 | 5,228 | **0** | 20 |
| character 5:10 | Rust | 274 | 80 | 0 | 0 |
| character 5:10 | Qt | 152 | 111 | 0 | 0 |
| character 30:300 | Rust | 274 | 219 | 0 | 0 |
| character 30:300 | Qt | 152 | 134 | 0 | 0 |
| character-list, stash-list, league, token, the `-poe2` variants, backend-item | both | 576 | 41 window-reports | 1 (backend-item, below) | 14: token 6, Qt character-list 3, Qt backend-item 3, Rust stash-list 2 |

- **(c) tripped once in the whole data**, on Qt's legacy
  `backend-item-request-limit`. That policy has two rules, and its
  window count changed between two answers. It is outside the model,
  which keeps one rule per policy.
  - The result is the same at 0.1 s and 1.5 s arrival uncertainty and
    at zero skew (`surprise-*.txt`).
  - **False positives of (c) on the policies in use: 0 of about 19,000
    judged window-reports.**
- **Every one of the 73 (b) trips falls in the first longest period of
  a lifetime**, where the previous run's hits are still counted. These
  are true positives of (b) as defined, not false ones: the fit on one
  timeline found no hit that the records lack. After the first period
  of a lifetime, (b) tripped 0 times.
- **What (c) cannot judge:**
  - a lifetime's first reports;
  - a lane with one send in view;
  - most Rust character-list and stash-list reports, which come singly
    at 10-minute intervals.

  That is 12% of stash window-reports (Rust's short window 25%), 36% of
  character's, and nearly all of the small policies'.

**2. A wrong grid in the model** (`$B surprise`,
`results/r3/surprise-ba250.txt`; bucket arithmetic m = 250, the
design's loop, 60 runs per row).

| Wrong server | First (a) or (c) on stash | First (a) or (c) on character | First (b) | Hits over before (b) | Hits over up to the first (a)/(c) |
| --- | --- | --- | --- | --- | --- |
| sliding | own send 16..31, (a) | 6..31, (a) | 16 (stash), 6 (character) | **0** | 1 |
| rounding up (S3) | 16..47, (a) | 6..37, (a) | 16, 6 | **0** | 1 |
| grid shifted 2.5 s | 16..31, (a) | 6..31, (a) | 16, 6..31 | **0** | 1 |
| 10 s first bucket | 2..16, **(c)** | 2..5, (c) | none | 0 | **0** |

The fitted grid (control) trips nothing in any run.
- **(c) never trips before an over when the wrong grid is the dangerous
  one.** A sliding, rounding-up or shifted server keeps hits *longer*
  than believed, so its reports run above the grid, never below. (c)
  catches only the safe direction: a coarser bucket that frees hits
  earlier, at no cost.
- **In the dangerous direction, the first over-limit send is the first
  evidence, and (a) trips on its own 429:**
  - exactly 1 hit over (`OverBeforeSurprise`, exhaustive `syn-2-10`
    depth 11 under each wrong grid);
  - the shortest is the third own send: `S0d,L0,S0,R1r,S0,R2r,S0`
    under rounding up (`results/r3/surprise-*-d11.txt`).
- **(b) trips at or before that over in every run: 0 overs before (b)
  in all 1,800 runs.** The argument: bucket arithmetic sends only when
  the own hits the grid can still count are at most `max - 1`. So a
  report over `max` is above what own hits explain, and (b) trips on
  the over's own report at the latest. In some runs it trips earlier,
  with no over.
  - (b) is the earlier signal but an ambiguous one: on real data it
    also trips at each lifetime's start.

**3. What a tripped (c), or a tripped (a) or (b) outside a lifetime's
first period, could switch to.** None of this is built; the owner
decides.
- **A switch with no new mechanism:** fall back to the restated padding
  (b), or the ported one (a), for that policy for the rest of the
  lifetime. Both are already in the rules and need no grid.
- **Its cost:**
  - stash and character: 360 → 300 an hour;
  - stash-list: 1800 → 790..970;
  - league: 600 → about 300;
  - token: 7200 → 2100..2356.
- **Its safety:** (b) is safe under the sliding and rounding-up servers
  too (exhaustive, depth 10; `r-sliding-*`); (a) is not, because of F1.
- **A tripped (a) is already handled by the ladder.**
- **Using (b) as the trigger** would also fire at most lifetimes'
  start on real traffic. Taken only after the first longest period of
  a lifetime, it fired 0 times in the journals.

### Question 5 under the fitted server

Each guard was removed alone, with skews -250/0/250 (`results/r3/q5-*`).

| Guard | Restated design (`KnownByStart`) | Bucket arithmetic m = 250 |
| --- | --- | --- |
| one send in flight per lane | **breaks**: `syn-1-10` `S0d,L0,S0,S0`, depth 4 | **breaks**: the same sequence |
| the unreached wait | **60 s suffices and is needed.** 60 000: none at depth 12; 59 999: `S0,R02,S0` over on the 1:60 window. The 75 s restated in round 2 was for S3. On the seen policies the binding window is character-list's 5:300, which needs `P / max` = 60 s: a floored hit lives at most `P`, so F3 goes away | the same: 60 000 none, 59 999 `S0,R02,S0`; removed: `S0,R02,S0,R12,S0` |
| the 1 s buffer | **none** without it (1 route, 1 foreign hit, depth 11): the `+ b` in its deadline covers a floored hit with a bucket to spare | not used; **the margin m is its buffer**, and it is needed (m = 0 breaks under skew, above) |
| the 200 ms spacing | **none** without it (depth 11) | **none** without it (depth 11) |

Two routes were not rerun for the buffer and the spacing.

### Which way the mock biases the daemon's tests

The mock slides exactly (`Expiry::Sliding`).
- **(a) ported: no bias on safety.** F1's class goes over on the mock
  too: `S0d,L0,S0,T60249,R1r,T70000,F,S0,R2r,S0`, depth 10. Its rate is
  the same on stash (300), and the mock shows 900 on stash-list where
  the real server gives 940..970.
- **(b) `KnownByStart`: looks as safe on the mock as on the real
  server, but the mock hides F6.** A hit lives exactly `P` there, so
  the uncut `period` version passes on the mock and fails on the real
  server. The mock also understates its rate: stash-list 660 against
  790..840, league 265 against 293..323.
- **(c) bucket arithmetic: looks less safe on the mock than on the real
  server.** It goes over on the mock at depth 7
  (`T4749,S0,L0,F,S0,R1r,S0`), with 25 429s in 2 h of stash. A test
  suite on the present mock would reject it, unless the mock floors to
  the UTC grid. A flooring mock, in turn, could not catch a client that
  trusts a grid GGG later changes.

### What round 3 did not check

- **Searched depth.** Two routes with bucket arithmetic only to depth 10
  (depth 11 would run past ten minutes on 2 threads). The two-route
  re-searches of round 2's `KnownByStart` fix under the exclusive and
  inclusive readings were not rerun. Restarts (F4) under the fitted
  server were not rerun.
- **The token's window.** Its 60-hit window was never filled by random
  cases.
- **The Q6 inputs.** The tables use a fixed 50 / 100 ms exchange and no
  foreign hits.
- **Skew.** Constant per world, never drifting.
- **Grids the data did not separate.** The windows that fit any grid
  take the positional sizes.
- **How the client learns its skew.** Not modelled: the margin assumes
  `|skew| <= m`.


## Layout

| File | Holds |
| --- | --- |
| `src/policy.rs` | windows, N12's buckets (`bucket_for_policy` ported), the policies the ledger saw, three small synthetic ones |
| `src/pad.rs` | `next_safe_send` and `window_frees_at`, ported from `limiter.rs` as they are (the 429 hold left out: rule 4 replaces it) |
| `src/lane.rs` | rule 1: the count, the drop of an older report, the dating, the history the padding reads, the wait of a lane no report has reached; and the two restatements this model tests (`CountReading::InFlightToo`, `Padding::KnownByStart`) |
| `src/ladder.rs` | rule 4: first length, doubling to the cap, the trial, the table's enders, the run of five |
| `replay/` | the journal replay (`replay.py`) and its outputs (`out/`): section "Replay" |
| `src/when.rs` | rule 3, and `when_may_start`, the one function: blocked by a send in flight on the lane or a trial in flight, else the latest of the count, the unreached wait, the spacing and the closures |
| `src/server.rs` | the server (below) |
| `src/world.rs` | client + server + events; the oracle that classes every counted arrival; replay and the compact event syntax |
| `src/search.rs` | the exhaustive search (after `gate/tests/explore.rs`) |
| `src/tight.rs` | question 6 (round 3: the fitted server, the four rules, the surprise counts) |
| `src/surprise.rs` | round 3: the surprise detectors (a), (b), (c) |
| `replay/surprise.py` | round 3: detectors (b) and (c) over the real journals |
| `run_r3.sh` | round 3's search batch (one search at a time, 2 threads) |
| `run_r4.sh` | round 4's search batch: rules B and B2 |
| `src/bin/lanes.rs` | the CLI: `search`, `random`, `replay`, `q6`, `q6-one`, `surprise` |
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

The section "Replay" reads the owner's real journals and captures
(11,616 requests) against these assumptions. What they settle:
- **S3 is refuted, on the safe side.** GGG floors a hit's time to its
  bucket's start: a hit counts while `bucket_start(h) + period > t`, so
  it lives one bucket less than S3 says. The model has this reading as
  `--expiry floor`.
- **S5 is confirmed** for the 5 s buckets and for the 60 s bucket of
  character's 300 s window. The token's 60 s is refuted: 5 s or 10 s
  fit.
- **S6 is refuted.** The grid is aligned to UTC with phase 0, and it is
  fixed.
- **S1, S7 and S8 (for the stash HEAD) are confirmed.**
- **S4, S9, S10 and S11 are not reached.**

The searches and properties still run S3 by default; `--expiry floor`
runs the real reading (F6 in the Replay section).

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

*Round 2, under the S3 server (`--expiry exclusive`). For the fitted
server, round 3 above supersedes the server reading, F3 and the 75 s
wait.*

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

*Round 2, under the S3 server. Superseded by round 3 above.*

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

## Replay

Two parts. The first reads the repo's 13 mock journals: that traffic is
the mock's, and its real coverage is zero. The second reads the owner's
real journals and captures, imported read-only from his other machine;
those are the evidence.

### Tools

All under `replay/`. None of them writes an account, character, league,
stash or item name or id, a token, a URL path, a body or a header value.

| Tool | What it does |
| --- | --- |
| `replay.py` | The seven checks, journal by journal. Takes any journal path (`--verifier <tracer-verify.py> --label live <out> <journal>...`) or `--repo <root>`. |
| `selftest.py` | Runs `replay.py` on an invented journal that reaches every branch. |
| `extract.py` | Reduces Rust journals and Qt captures to one row per request: dataset index, line number, policy, method, status, times, counts. `skip=` leaves out lines already in another journal. |
| `../src/bin/fit.rs` (`fit`) | The bucket fit, single-threaded, on `extract.py`'s rows: `fit real/events.tsv [--policy P] [--sources RQS] [--delta s] [--head-counted] [--no-4xx] [--hourly] [--fine step] [--lags "a,b"]`. |

Outputs are in `real/`:
- `datasets.tsv`: the index; run names and dates only;
- `events.tsv`: times, statuses, policies and counts only;
- `fit-*.txt`;
- `out-real/`: `replay.py` on the Rust journals.

### Part 1: the mock journals (mock traffic, real coverage zero)

All 13 journals in the repo's `runs/` are mock runs (`out/summary.txt`).
They agree with N25 and N24 only because the mock was written to them.
They cannot see S3 to S5: the longest lifetime is 0.015 s. They do not
reach N6, S10 or S11.

Where the mock's counting differs from what the real data show (part
2), the daemon's tests run against the difference:
- **The mock has exact sliding windows.** GGG floors each hit's time to
  a UTC-aligned bucket.
- **The mock does not count a 429.** Unknown on GGG.
- **The mock keys its counter by path.** GGG keys it by policy name:
  one stash counter across leagues.
- **The mock's counter dies with the daemon.**

### Part 2: real traffic

**Sources.** 52 files, from August 13 to December 8 2026:
- 12 Rust daemon journals: the runs and the default logs. The big log
  holds all 3,295 lines of the refresh run, so it was replayed without
  them.
- 26 spike journals. They are cumulative copies of each other.
- 14 C++ (Qt) network captures. Each line carries the request's `sent`
  and `received` times and the `Date` header.

15,740 rows reduce to **11,616 distinct requests**:

| Source | Requests | Time stamps |
| --- | --- | --- |
| Qt | 5,652 | start and end |
| Rust runs and logs | 3,982 | end only |
| Rust spikes | 1,982 | end only |

Reports by policy:

| Policy | Reports |
| --- | --- |
| stash-request-limit | 10,593 |
| character-request-limit | 426 |
| character-list-request-limit | 384 |
| stash-list-request-limit | 92 |
| token-request-limit | 71 |

The other policies have fewer reports.

**When each request reached the server.**
- Qt: inside `[sent, received]`. The round trip has a median of about
  65-85 ms, a p99 of about 0.22 s, and a maximum of 1.34 s.
- Rust: inside `[end - 0.3 s, end]`. The verdicts are the same with
  0.1 s and with 1.5 s (`fit-stash-d*.txt`).

**Clock.** `received - Date` lies in about [0, 1.04] s for both
clients, and `Date` has whole seconds. So the client's clock was within
about 0.1 s of GGG's.

#### The bucket fit (question 1)

**Method.** Every source's sends on one policy go onto one timeline,
the account's single counter. For each report, each window and each
candidate reading, `fit` computes the reading's count interval
`[min, max]` over every arrival the bounds allow. A report is:
- `below` when the count it shows is under `min`: the reading keeps a
  hit the server had already let go. **No other client can cause this,
  so it refutes the reading.**
- `above` when it is over `max`: the reading lets a hit go too early,
  or a hit no record holds was counted.

A reading "explains all" when no report is below or above. The
readings, for a hit arriving at `a`:

| Reading | The hit stops counting at |
| --- | --- |
| sliding | `a + P` |
| lag L | `a + P + L` |
| up b (S3 as modelled) | `bucket_end(a) + P` |
| down b (floor) | `bucket_start(a) + P` |

For up and down, b is 1, 5, 10 or 60 s, and the phase is scanned over
the whole bucket in steps of 0.01 s (5 s), 0.1 s (10 s) or 0.6 s
(60 s).

**stash-request-limit, window 15:10** (10,593 reports; `real/fit-stash-d0.3.txt`):

| Reading (best phase) | Explained | Below (refutes) | Above | Verdict |
| --- | --- | --- | --- | --- |
| sliding | 10,486 | 107 | 0 | refuted |
| lag -2 | 10,497 | 96 | 0 | refuted |
| lag -5 (life 5 s) | 10,139 | 0 | 454 | refuted |
| lag +1 / +5 / +10 | 10,313 / 8,372 / 5,394 | 280 / 2,221 / 5,199 | 0 | refuted |
| **up 5: S3 and S5 as modelled (life 10-15 s)** | 9,834 | 759 | 0 | **refuted at all 500 phases** |
| up 1 / down 1 | 10,430 / 10,491 | 163 / 102 | 0 | refuted at every phase |
| up 10 / up 60 | 7,954 / 5,918 | 2,639 / 4,675 | 0 | refuted at every phase |
| down 10 | 9,250 | 45 | 1,298 | refuted |
| down 60 | 2,378 | 10 | 8,205 | refuted |
| **down 5 (life 5-10 s), phase 0.02 s** | **10,593** | **0** | **0** | **explains all** |

- Only 9 of the 500 phases leave no report below: those from 4.97 s
  round to 0.05 s. **The grid is at multiples of 5 s of UTC**, to within
  the clock's ±0.1 s.
- **The Qt data alone** (5,425 reports with start times) give the same
  answer:
  - down 5 explains all, at the same 9 phases;
  - sliding is refuted by 104 reports, and up 5 by 742.
- **The Rust data alone** (5,168 reports, end times only) agree but are
  weaker:
  - down 5 explains all, at 391 of 500 phases;
  - up 5 is refuted by 5 reports at every phase, and sliding by 3.
- **Drift: none.** The 11.4-hour Qt run falls into six 2-hour slices,
  and each slice alone pins the phase to within 4.91..0.12 s
  (`fit-stash-hourly.txt`). Data from August to November agree at zero
  misfit.

**stash-request-limit, window 30:300** (`fit-stash-lags.txt`):
- **Up 60 (S3 and S5 as modelled, life 300-360 s) is refuted at every
  phase:** at least 1,117 reports below.
- Any fixed life of 340 s or more is refuted: lag +40 gives 220 below.
- Every fixed life from 210 s to 335 s explains all, and so does down
  60 at every phase. At 180 s, one report is above.

So the upper side is settled, and the lower side is barely seen: the
limiters' burst-then-stall pacing almost never leaves a report where a
hit aged 180-300 s decides the count.

**character-request-limit, window 30:300** (426 reports): the one long
window the data separate.
- Sliding is refuted by 84 reports, and up 60 by 94 at its best phase.
- **Down 60 explains all, and only at phases 58.2..0.0 s: a UTC minute
  grid.**
- In one place a count falls by 9 between two reports under 2 s apart
  across a minute boundary: a bucket leaving.

The other policies are consistent with this, and weak:

| Policy and window | Reports | Result |
| --- | --- | --- |
| character 5:10 | 426 | down 5 explains all at every phase; up 5 only at 1.70..1.80 and 3.05..3.35; up 10 and up 60 refuted (105 and 233 below) |
| character-list 2:10 | 384 | down 5 explains all; sliding and up 5 refuted by 1 report each |
| character-list 5:300 | 384 | not separated |
| stash-list 10:15 | 92 | down 5 and down 10 explain all; sliding and up 5 refuted by 1 report each; up 60 by 4 |
| stash-list 30:60 | 92 | **only down 60 explains all** (20 phases); sliding and up 60 refuted by 6 |
| token 60:30 | 71 | down 5 and down 10 explain all; sliding refuted by 1 report; **up 60, S5's choice for the token, refuted by 8** |

**The verdict.** GGG's windows behave as bucketed counters on a grid
aligned to UTC.
- The buckets are 5 s on the short windows and 60 s on the 300 s
  windows (and on stash-list's 60 s window).
- A hit's time is floored to its bucket's start, so the hit counts for
  more than `period - bucket` and at most `period`.
- What each assumption becomes:
  - **S3, the request rounded up to its bucket's end: refuted.** It
    erred on the safe side: in the model a hit lives one bucket longer
    than on GGG.
  - **S5's sizes: confirmed.** 5 s sharply (stash, 10,593 reports);
    60 s on character's 300 s window. The token's 60 s is refuted.
  - **S6, the phase unknown: refuted.** The phase is 0 on UTC, fixed
    over 11 hours and across four months. A client whose clock is
    synced knows it to about 0.1 s.
  - **S4, the expiry boundary at the millisecond: still unmeasurable.**
- The model has this reading as `--expiry floor` (`Expiry::Floor` in
  `src/server.rs`).

**Confounds, checked.**
- **Other clients.** On the one timeline no stash report is above
  under the surviving reading, so no hit our records lack is visible.
- **The 90 answers of 400** in the refresh run. They are counted:
  - each carried a state header, and all 90 stepped the count by
    exactly one in both windows;
  - the fit with 4xx uncounted leaves 90 reports above
    (`fit-stash-no4xx.txt`).
- **HEADs.** They are not counted: the fit with HEADs counted is
  refuted by 166 reports in the short window and 324 in the long one
  (`fit-stash-head.txt`).
- **Failed requests.**
  - A character-list GET with no answer (the spikes, line 1296) was
    **not counted, or never arrived**. The next GET, 238 s later,
    reports 1 in the 5:300 window. Under floor 60 the failed GET would
    still be in that window, so the report would read 2.
  - Three GETs of 401, 10 minutes apart, carry no report, and the next
    send on their policy came 10 minutes after the last.
  - One headerless 503 (the spikes, line 572), with no send on stash
    for 43 minutes after it.
  - One token POST with no answer, and 106 s to the next send on a 30 s
    window.

  None of these four can be told counted or not; S11 stays open.
- **A 403 with a report** (Qt, one backend-item GET) reports its own
  hit: 1 after its HEAD's 0.

#### What the floor reading changes in the model's results

These were searched exhaustively and checked with proptest, before the
memory cap. The files are `results/floor-*.txt` and
`results/known-p-b-*.txt`.

- **F1 survives as written**: `S0,R0r,S0,R1r,T5136,T10137,F,S0,R2r,S0`
  on syn-2-10, depth 10. The stash sequence of `F1-dating.txt` no
  longer goes over.
- **F2 survives.**
- **F3 goes away under floor 60.** The 6th GET at 300 s finds the first
  hit gone. That holds if character-list's 300 s window floors as
  character's does; its own data do not separate the readings.
- **F6 (new): the restated padding went over under floor, and is
  fixed.**
  - The restated `KnownByStart` counted an own hit as surely still in
    a report if it started within `period` before the report's
    receipt. Under floor, a hit can leave after `period - bucket`.
  - So the restated design went over:
    `S0,R0r,S0,R1r,T5136,T10137,F,S0,R2r,S0` (syn-2-10), and without
    the buffer `T4999,S0,L0,S0,R1r,T70000,F,S0,R2r,S0`.
  - The fix: the cut is `period - bucket`, the shortest life under
    either reading (`src/lane.rs`).
  - After the fix, nothing goes over:
    - under floor, one route with 2 foreign hits at depth 12, and two
      routes with 1 foreign hit at depth 11;
    - under exclusive, one route with 2 foreign hits at depth 12.
  - All five restated properties pass 100,000 cases each, floor
    included (`restated_floor_expiry_never_over`).
  - The two-route re-searches under exclusive and inclusive were
    stopped by the memory cap and not rerun.
  - **This is a change to the restated rule 1, reported and not
    adopted.** The brief's rule as written does not cut by start, so
    F6 does not apply to it.

#### The replay checks on real traffic (question 2)

`out-real/` holds 13 Rust journals: the runs, the September log and two
spike journals. The fit covers every source.

| # | Assumption | Verdict | Evidence |
| --- | --- | --- | --- |
| 1 | N25 / S7: a report includes its own request | **confirmed by 10,154 pairs, contradicted by none** | Consecutive counted reports on one policy, under 2 s apart, with no minute boundary between: each steps the last window by exactly +1 (Qt 5,175; Rust 4,979). Across a minute boundary, 38 step by +1 and one falls by 9 |
| 2 | N24 / S8: a HEAD reports and is not counted | **confirmed** for the stash HEADs (204) | 56 HEAD-to-GET pairs step by +1; counting HEADs is refuted by 324 reports. N39's counted league HEAD is not reached: there is no league HEAD in the data |
| 3 | S3 / S4 / S5 / S6 | **S3 refuted, on the safe side. S5 confirmed for 5 s, and for 60 s on character. S6 refuted: the phase is 0 on UTC. S4 not reached** | The bucket fit above |
| 4 | N6 / S1: one policy name, one counter | **confirmed by 19 reports** | The Rust data never put two leagues' stash hits in one window. The Qt captures do, 19 times: one shared counter explains all 19 in both windows; a counter per league fails 19 of the 38 window checks. Realm variants carry their own names (`character-request-limit-poe2`), so different realms do not share by name |
| 5 | S9 / S10 / S11 | **not reached**: no 429, no non-zero restriction and no `Retry-After` in 11,616 requests from either client | A 4xx with a report is counted (90 of 90 400s). One headerless 503, unresolved |
| 6 | N23: foreign hits | **none visible** | On the one timeline no report exceeds what the records explain. The 43 per-journal flags in `out-real` are the same account's other lifetimes |
| 7 | Rule 1's count | **never under-counted**, as written or restated, in 5,269 counted sends after a report | Over-count per window: 0 (9,375), 1 (659), 2-5 (31), 12-30 (460). The large ones are a held report outliving a stall. As written and restated agree here: no two answers on a policy came out of order |

**Did a real limiter admit a send at or over the limit?** Under the
surviving reading the reports are the server's truth.
- No report is ever above its max, in either client.
- The last allowed hit (the send that took a window to exactly its max)
  was admitted:

| Window | Rust | Qt |
| --- | --- | --- |
| stash 15:10 | 249 times, 83 of them in the spikes | 318 times |
| stash 30:300 | 123 times, 41 of them in the spikes | 179 times |

That is allowed. None was over, and no 429 came back.

## Evidence wanted

**Settled by the existing journals** (part 2 of the Replay section):
- S3: refuted, on the safe side.
- S5: 5 s, sharply on stash; 60 s on character's long window.
- S6: the phase is 0 on UTC, and fixed.
- S7.
- S8, for the free HEADs.
- N6 on stash, across leagues.
- 4xx answers that carry a report are counted.
- No foreign hits; the clock is within about 0.1 s of GGG's.

The original E1 (the short window's bucket, rounding and phase) is
answered.

**Narrowed, not settled:**
- **The stash 300 s window:** a hit lives somewhere from 210 s to
  335 s. Floor 60 (240-300 s) is consistent, as on character.
- **The windows of stash-list, character-list and the token:**
  consistent with floor 5 and floor 60, on few reports.

**Open:**
- S4: unmeasurable from a client.
- S9 and S10, a restriction's timing and whether a 429 is counted: no
  429 was ever recorded, and none is proposed.
- S11, a headerless 5xx: opportunistic only.
- N39, the counted league HEAD.

### What a tailored run still needs

E2 shrinks to the lower side of the long window, and N6 has one small
case left.
- **Neither run needs a change to the daemon.** Each uses ordinary GETs
  as probes, each a known hit, and the floor reading predicts every
  count, so the probes are accounted for.
- The arrival bounds the journals already give (0.3 s) are ample
  against targets 5 s apart.
- Any command that sends one GET on the policy will do. Start each at a
  wall-clock second (`sleep` until then).

**L1: the long window's lower side, on stash** (settles S5 for stash's
300 s window).
- Send 3 GETs on stash-request-limit inside one UTC minute `m`, at
  about :10, :25 and :40. Then nothing on stash for 4 minutes.
- At about `m+4:55`, send one GET; at about `m+5:05`, another.
- **Floor 60 predicts** that the first probe reports 4 and the second
  reports 2: the minute-`m` bucket leaves at `m+5:00`.
- A sliding window would report 4 and then 5 (its hits leave at
  5:10-5:40). Any life under about 295 s reports less than 4 at the
  first probe.
- Cost: 5 GETs, about 6 minutes, no HEAD. Far inside 30:300 and 15:10.
- Repeat on character-list (5:300): 2 GETs in minute `m`, probes at
  `m+4:55` and `m+5:05`. That is 4 GETs, so the policy must have been
  idle for 5 minutes first.

**L2: N6 across leagues on stash-list.**
- Send two list GETs, one per league, within 15 s. The account has two
  or more leagues.
- If the counter is shared, the second reports one more than the first.
- Cost: 2 GETs.

**What still needs the daemon changes** (a start time and `Date` on
every journal line, a HEAD on demand, abort rules):
- **S11.** A HEAD, or the next GET, within 60 s of a reportless answer.
  The floor reading makes one report exact here.
- **S10.** A HEAD after a restriction ends. Not proposed, since it
  needs a 429; worth wiring in so a natural one is not wasted.

With the grid known, the bucket questions no longer need a start time
per line. It stays useful for S11.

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

*Round 2, under the S3 server with an unknown phase. Superseded by
round 3 above (`results/r3/q6-floor.txt`); the strategies `EvenSafe`,
`EvenNaive` and the old `Greedy` were removed from `tight.rs` in round 3.*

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
