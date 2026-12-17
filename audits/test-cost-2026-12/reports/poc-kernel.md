# PoC: a sans-IO rate-limit kernel under deterministic simulation

Worktree: `/tmp/claude-0/s/785317677639/scratchpad/poc-kernel` (detached at `cc7541aba`, nothing committed, nothing pushed).
New crate: `crates/acquisition-pacing`. The daemon in the worktree depends on it, re-exports it, and passes
`cargo check -p acquisition-daemon --all-targets` (no warnings) and all 78 `ratelimit::spec` tests.

## 1. The extraction and what it cost

The limiter was already I/O-free, so the extraction was cheap. **Kernel source: 41 + 881 + 442 = 1,364 lines**
(`lib.rs`, `limiter.rs` copied, `policy.rs` with the HTTP half removed). The kernel's diff from the
daemon's original `limiter.rs` is about 20 lines. Dependencies: `serde`, `serde_json` and
`acquisition-protocol`. It has no tokio, reqwest, http, url or rusqlite.

What had to change, and what got in the way:

| # | Obstacle | What I did | Would a real extraction do better? |
|---|---|---|---|
| 1 | `policy.rs` mixes the header grammar (pure) with readers of `http::HeaderMap` (`Policy::from_headers`, `retry_after_from_headers`, `rate_limit_snapshot`, `response_headers_snapshot`) and `url` (`redacted_location`, `LOCATION_CHARS`, `redirect_evidence`) | The HTTP/url half (~165 lines) stays in the daemon's `ratelimit/policy.rs`. `Policy::from_headers` became an extension trait `PolicyFromHeaders`, so its call sites are unchanged. One test file (`daemon/tests/harness.rs`) needed `use crate::ratelimit::PolicyFromHeaders;` | Fine as is. |
| 2 | `limiter.rs` reaches into the ladder: `crate::ladder::ASK_AGAIN` and `crate::ladder::Lane` (the return type of `Limiter::lane`) | Both moved into the kernel, and `ladder.rs` re-exports them with `pub(crate) use`. `Lane::alone` was `#[cfg(test)]` in the ladder; `cfg(test)` does not cross crates, so it became a plain `pub fn` | A small ladder→kernel edge is the honest shape: the limiter owns the notion of a lane. |
| 3 | The dashboard views (`statuses`, `project`, `rule_statuses`) build `acquisition_protocol::status::{PolicyStatus, RuleStatus, WindowStatus}` | The kernel depends on `acquisition-protocol`. That crate is pure (serde, serde_json, build-dep sha2), so the cost is about 1.5 s of cold build | It could be avoided by moving the ~60 lines of views to the daemon behind read accessors. |
| 4 | **Visibility.** 16 items went from `pub(crate)`/`pub(super)` to `pub`: `SendId`, `Admission`, `admit`, `hand_off`, `heard`, `end`, `issue`, `lane_of`, `in_flight`, `policy_state_key`, `policy_name_of`, `Since`, `PolicyState` and its fields `policy`/`since`/`raw`, `Limiter::policies` | Made them `pub`. The protocol calls (`admit`/`hand_off`/`heard`/`end`) are a legitimate API. **The fields were forced only by `spec.rs` reaching into internals** (`l.policies[..].since.len()`, `issue`, `observe`) | This is the coupling the owner complains about, made visible: an extracted kernel would keep the fields private and retire the spec rows that read them. |
| 5 | `#[cfg(test)] Limiter::observe` (a test-only shorthand used by `spec.rs` and by `choke.rs`'s `#[cfg(test)] opened()`) | Made unconditionally `pub` | A `test-support` feature, or retire the shorthand. |
| 6 | `PolicyState.raw: serde_json::Value` (the raw header snapshot for the dashboard) is limiter state | The kernel depends on serde_json | Acceptable. |
| 7 | `use super::*` glob imports from `ratelimit.rs` | A 30-line `lib.rs` with explicit imports. The daemon's `ratelimit.rs` lost 4 now-unused imports, and `HashMap` became `#[cfg(test)]` | — |
| 8 | Workspace edges and checks | Added the member and the dependency. **`tools/arch-check.sh` fails in the worktree on two counts:** one of its checks reads `crates/acquisition-daemon/src/ratelimit/limiter.rs` by path (a Python traceback), and its MUTANT check finds `.cargo/mutants.toml` excluding a mutant in `limiter.rs` that its `examine_globs` no longer covers. **Not done:** those two, check 5's crate edges, the AGENTS.md crate table, the C1/C15 wording | A real change needs a ruling first (C1 names the crates `acqd` may link), then mechanical check updates. |

Net diff in the daemon: −461 / +49 lines (`limiter.rs` deleted, `policy.rs` shrank to its wire half).
Nothing in the choke point, the dispatcher or the tests' logic had to change. **The real extraction cost is
about half a day of mechanical work plus a C1/arch-check ruling.** The only design cost is item 4.

## 2. The simulation (`crates/acquisition-pacing/tests/sim/`)

* `model.rs` (255 lines after rustfmt) is an independent server written only from the ground-truth claims:
  N5 header grammar, N6 shared names, N9 reshapes, N23/N37 `Account` per account and `Ip` per IP,
  N24 HEAD not counted, N25 post-increment, N62 bucket-start counting on a UTC grid with a random offset,
  N5/N10 429 + `Retry-After` + restriction. It emits real header strings in GGG's capitalisation. The
  driver parses them with the kernel's `Policy::parse` and a case-insensitive getter, so the grammar is
  exercised end to end.
* `mod.rs` (896 lines after rustfmt; it was about 660 dense lines before) holds:
  * the seeded generator: 1–3 accounts; 1–3 policies of `Account`, `Ip` or mixed rules with 1–2 windows;
    1–4 routes, often sharing a policy; an excused token route on its own `Ip` policy (N33); residue from
    an earlier session (N24); bursts of 3–50 jobs.
  * the faults: latency up to 20/150/600/1500 ms each way; headerless 503s, counted or not (N35); answers
    lost before or after the server counted them, cut at a 20 s deadline; foreign hits on an account's
    counters; a policy reshaped mid-run; a route remapped to another policy mid-run.
  * the driver: one task per endpoint, rotated at random. It makes the same calls as `choke.rs`:
    `admit` → `head_due` → `hand_off(counted = !head)` → `heard` (only when headers land) → `end` (body done,
    or deadline), plus a crude stand-in for the ladder that closes a lane for `Retry-After` after a 429.
  * the checkers, run on every step:
    * **spacing:** ≥ 200 ms between starts, against a literal, not the kernel's constant.
    * **one unanswered send per lane:** the lane is computed from the server's truth. The only excuse is
      C219's discovery: one of the two routes has not yet learned its lane.
    * **no 429** unless the checker can name why the client could not have known: a foreign hit or a
      reshape/remap after the last report it had heard when the send *started*, or C219's documented
      "one over" at a discovery. **Strict mode:** in fault-free runs with less latency jitter than the
      spacing, *any* 429 fails, with no excuse.
    * **liveness:** in clean runs each job has a deadline computed from the policy (jobs on its lane per
      window max × period, plus exchanges, spacing and HEADs). In every run, an empty event queue with
      jobs pending is reported as a deadlock.
    * **"sometimes" coverage:** the 1000-seed test fails if any of 12 states is never reached: window
      filled, count wait, busy, report lowered, opening HEAD, headerless 503, lost answer, foreign hit,
      policy reshaped, route remapped, discovery overlap, unreached 60 s hold.
* A failure prints the seed, the policies and the last 40 trace lines. The seed is rerun with tracing on:
  a run is a pure function of its seed. `SIM_SEED=n` reruns one; `SIM_SEEDS=n` sets the batch size.

Lines: model + driver + checkers = **1,151 lines after rustfmt**, over the ~600-line target. The
generator and fault injection are about 40% of it. Scope renderer 137, expect tests 130, test entry 74.

### What it found in the unmutated kernel

1. **A real defect (latent): mixed-scope policies across accounts.** `policy_state_key` keeps a policy that
   mixes `Account` and `Ip` rules under its bare name. Its doc says this "over-waits at worst, never
   floods", and `mixed_scope_and_accountless_sends_use_the_shared_state` pins it. Under N37 (`Account`
   rules count per account), one account's report *replaces* the lane's count, including the other
   account's `Account` windows. A full window then reads as free.
   * Minimal trace (`SIM_MIXED=1 SIM_SEED=47`): account b's report shows its `Account` window full; a HEAD
     opening a route for account a reports a's own count (2 of 11). That report is newer, so it replaces
     b's. b's next GET is admitted and answered 429.
   * No fault is needed, only two accounts and a mixed policy. N23's legacy `backend-item-request-limit`
     is the one mixed policy seen; I did not check whether the daemon sends on it today.
   * Severity is latent, but the stated property is false.
   * The default generator gives a mixed policy one account, so the suite stays green; `SIM_MIXED=1`
     re-enables the case.
   * Likely fix: key the state per (policy, account) and gate a send on both its own lane and the `Ip`
     part, or take the max per rule rather than replacing.
2. **A documented hazard, now measured: C219/C222's "one over" is real 429s, not just an extra count.** If
   a route's opening HEAD (or a blind GET after a headerless HEAD or a remap) overlaps a GET on the same
   counter, the newer-id report can miss the older send. The older send's own report is then dropped as
   older, and the lane under-counts by one.
   * Over 20k seeds per latency setting: zero 429s in fault-free runs at ≤ 150 ms latency. 36–45 such
     429 events at 600–1500 ms, where a HEAD overtakes the GET in transit. Across all runs, 1,150–1,550
     "discovery" 429 events, mostly where headerless HEADs or remaps make blind GETs.
   * The generator's small window maxima (1–8) inflate these rates against GGG's real 2–30.
   * It is a design choice, written in C219. The simulation turns "may" into a rate.
3. **Model and driver errors found and fixed along the way** (each was a reported failure I traced to my
   own code, not the kernel):
   * a spacing checker that imported the kernel's `SPACING`. This is circular; mutant M4 slipped through
     until it read a literal 200.
   * the discovery excuse covered only the second-started send, although either may arrive second.
   * the excuse judged knowledge at arrival instead of at start.
   * an excused token route sharing a policy with other routes, and token sends keyed by account; both
     are unrealistic, since `auth.rs` sends `oauth-token` accountless on its own policy.
   * a liveness bound that ignored closures in force and later jobs on the lane.

## 3. The oscilloscope (expect tests, `tests/timelines.rs`)

Each picture is a scripted run (fixed latency 300 ms each way, 100 ms body). One column is 250 ms.
The `out`/`in` rows are what the client did; the window rows are **the model server's own count**
(`#` = full). So the gap between the server freeing and the limiter's next send is visible at a glance.
`UPDATE_EXPECT=1` rewrites them.

**Steady pacing against two windows (3 per 4 s, 5 per 15 s, 8 jobs):**
```
                0s                  5s                  10s                 15s                 20s                 25s                 30s                 35s
                |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '
stash@a out     H=G==G==G===~~~~~~~~~~~~~~~G==G==~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~G==G==G===
        in        +  +  + +                  +  +                                                              +  + +
p0@a 3/4s       ____11222###########1111____1112222222222222__________________________________________________11222#########2222
p0@a 5/15s      ____112223333333333333333333444#############################22222222222222222222______________1122233333333333333333333333333333333333333333
legend: out: H HEAD sent  G GET sent  = unanswered  . job queued  ~ limiter says wait
        in:  + headers came (2xx)  ! 429  ? 503, no rate headers  x lost, cut at its deadline
        window rows: the server's count at each column's end, # = full
```
How to read it:
* The opening HEAD reports and does not count.
* Three GETs fill the 4 s window, and the limiter waits until one period plus 100 ms after the *report*.
* Two more GETs fill the 15 s window.
* The server is empty from 20 s, while the limiter resumes at about 23.5 s. That is C219's
  "one period after the report came", not after the oldest hit: the price of not knowing hit ages,
  shown as `____` under `~~~~`.

**Two routes share one window (N6) that fills and reopens; two hits of residue from an earlier session (N24):**
```
                0s                  5s                  10s                 15s                 20s                 25s                 30s
                |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |
list@a out      H=G===..~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~...G===.G===
        in        +  +                                               +     +
tab@a out       H===.G===~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~G===..G==
        in         +    +                                         +     +
p0@a 4/10s      222233##############22222222222222222222_________111222333######################
```
How to read it:
* Both HEADs see the residue as 2.
* The routes alternate: `.` is queued behind the other route's unanswered send (C222 busy).
* When the residue's bucket ages out at 5 s, the server reads 2 while the limiter keeps the whole report
  until 11 s.

**A headerless 503 and a lost answer stay counted (C219/N35):**
```
                0s                  5s                  10s                 15s                 20s                 25s                 30s                 35s                 40s
                |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '
stash@a out     H=G==G==G===~~~~~~~~~~~~~~~~~~~~~~~G================================================================================~~~~~~~~~~~~~~~~~~~~~~~G===
        in        +  +  ? +                                                                                                        x                          +
p0@a 3/6s       ____11222###################1111____111111111111111111111111________________________________________________________________________________111111111111111111111111
```
How to read it:
* The `?` (a bare 503 the server counted) moves the pacing basis to its end, so the wait after the window
  fills is longer than in picture 1.
* The lost send holds its lane `=` for the whole 20 s deadline, then the lane waits one more period
  dated from the cut.

## 4. Mutation table (hand-injected into the kernel copy, one at a time, reverted)

Simulation: up to 100,000 seeds, stop at first failure (default suite runs 1,000). Timelines: the 3 expect tests.

| Mutant | Sim caught? | Invariant / seed | Seeds → time to catch | Timelines | `spec.rs` (78 tests) |
|---|---|---|---|---|---|
| M1 ignore sends-since in the wait | yes | 429 (seed 19) | 20 seeds, 11 ms | none | 12 fail |
| M2 window max off by one (`<=`) | yes | 429 (seed 0) | 1, 0.3 ms | all 3 | 27 fail |
| M3 REPORT_MARGIN = 0 | **no** | — (100k seeds, 40 s) | — | all 3 (golden diff only) | 23 fail |
| M4 spacing 199 ms | yes | spacing (seed 1) | 2, 0.3 ms | 1 | 1 fail |
| M5 ignore a lower reported count (keep max) | yes | liveness (seed 18) | 19, 9 ms | 2 | 4 fail |
| M6 count HEADs | **no** | — | — | none | hangs (killed at 300 s) |
| M7 busy by the lane a send started on, not its route's lane now | yes | one-per-lane (seed 0) | 1, 0.1 ms | all 3 | hangs (killed at 300 s) |
| M8 headerless end doesn't move the pacing basis | yes | 429 (seed 3) | 4, 1.2 ms | 1 | 7 fail |
| M8b headerless send dropped from the count | yes | 429 (seed 3) | 4, 1.2 ms | 1 | 15 fail |
| M9 an older report replaces a newer | yes, slowly | strict no-429 (seed 56441) | 56,442, 22 s | none | **0 fail** |
| M10 no busy rule | yes | one-per-lane (seed 0) | 1, 0.2 ms | all 3 | 7 fail |
| M11 after the period, unanswered not counted | **no** | — | — | none | 1 fail (`pacing_table`) |
| M12 report dated 1.5 s before its headers | yes | 429 (seed 3) | 4, 1.1 ms | all 3 | 13 fail |
| M13 `Ip` rules keyed per account | yes | one-per-lane (seed 10) | 11, 9 ms | none | 2 fail |
| M14 a report naming a new policy doesn't move the route | yes | one-per-lane (seed 346) | 347, 185 ms | none | hangs (killed at 300 s) |

**12 of 15 are caught by the simulation, 10 of them within 20 seeds (milliseconds).** Why the three
survivors survive:

* **M3 (margin):** the model has no clock skew, which is the only thing the margin guards against
  ("clocks' slack"). To kill it, model skew between the server's grid and the client's monotonic clock.
  The timelines "catch" it only as a golden diff: change detection, not a correctness signal.
* **M6 (count HEADs):** conservative, so no safety property breaks. A HEAD's own report removes it from
  "since" anyway, so it differs only when a HEAD is lost or headerless. It is a throughput regression
  that a liveness bound this loose cannot see.
* **M11:** an **equivalent mutant under C222.** With one unanswered send per lane, the "unanswered after
  the period" branch matters only when a window's max is 1 *and* the lane is not busy, which cannot
  happen outside discovery. The simulation is pointing at code the busy rule already subsumes.
* Two more were nearly blind until the generator grew:
  * **M13** needed `Ip` routes with accounts.
  * **M14** needed the remap fault.

  That is the expected failure mode of a simulation: it is only as strong as its generator, and the
  "sometimes" list must grow with each new fault.

**Against `spec.rs`** (same mutants, run on the wired daemon; 4–60 s per mutant incl. rebuild):
* `spec.rs` kills 14 of 15 by failure or hang. It misses **M9** (an older report replaces a newer),
  which the simulation catches.
* It catches **M11** through one `pacing_table` row that builds, through `issue`, a lane state the busy
  rule makes unreachable outside discovery. That is a mechanism pin, not a reachable behaviour.
* It catches **M6** only by an async test hanging. So does M7, which the simulation catches at seed 0
  with a named invariant, and so does M14.
* Where both catch a mutant, `spec.rs` breaks **many tests at once**: 23 for the margin, 27 for the
  off-by-one. The simulation reports one named invariant and a seed. That count is the lock-in cost: an
  intended change of the margin is a 23-test edit.

## 5. Numbers

Machine: 4 cores, shared with another agent's builds. Every cargo command ran as `nice -n 19 … -j 2`.
Before each timing the script waited up to 4–10 min for no other `cargo`/`rustc`/`nextest`. Each row
says whether it got a quiet machine ("quiet", or "busy" when it measured anyway, with the load
average). Each figure is wall clock for the whole command, i.e. build plus run. Profile: the workspace's
`dev` (workspace crates at opt-level 1, deps optimised, incremental on).

**Size**

| | Lines |
|---|---|
| Kernel (`src/`) | 1,364: limiter 881, policy 442, lib 41 |
| Simulation: model + driver/checkers | 255 + 896 = 1,151 (rustfmt'd) |
| Oscilloscope renderer | 137 |
| Expect tests | 130 |
| Test entry | 74 |
| **All kernel tests** | **1,492** |
| `spec.rs`, for contrast | 5,474 (78 tests in 3,600 lines + helpers/tables) |

**Build and edit→result latency**

| Action | Run 1 | Run 2 | Run 3 | Conditions |
|---|---|---|---|---|
| Kernel tests, **cold** (fresh target dir, all deps: serde, serde_json, protocol + sha2, expect-test), `cargo test -p acquisition-pacing` | 31.3 s | 34.5 s | 34.0 s | busy / quiet (load 4.4) / quiet (3.0) |
| Edit a kernel fn body → `cargo test -p acquisition-pacing` (rebuild + 1000 seeds + 3 timelines) | 1.27 s | 1.28 s | 1.25 s | quiet (load 2.8–3.4) |
| Edit a sim constant (test code) → same | 3.31 s | 1.85 s | 1.88 s | quiet |
| `touch` a test file (no content change) → same | 0.76 s | 0.73 s | 0.74 s | quiet |
| Daemon `cargo test -p acquisition-daemon --lib pacing_table`, **cold** (fresh target dir) | 393 s | 353 s | 350 s | busy / busy / quiet (load 2.5) |
| Edit a `spec.rs` row literal → `cargo test -p acquisition-daemon --lib pacing_table` | 16.5 s | 16.7 s | 16.7 s | quiet (load 2.4–3.3) |
| Edit a kernel fn body → daemon `pacing_table` (the daemon now links the kernel) | 4.11 s | 4.07 s | 3.98 s | quiet |
| `touch spec.rs` (no change) → daemon `pacing_table` | 5.1 s | 4.4 s | 5.2 s | busy |
| No change, run all 78 `ratelimit::spec` tests | 0.69 s | 0.77 s | — | busy (the first run included a rebuild and is discarded) |

What the latencies mean:
* The edit loop on the kernel is about **1.3 s** against **16.7 s** for a `spec.rs` row: 13× faster. It
  is ~1 s of build, and the 1000-seed simulation runs inside that 1.3 s.
* A cold build is **~33 s** against **~350–390 s**: 11× faster.
* Running the 78 spec tests is cheap (0.7 s). **The cost of the daemon's tests is building the daemon's
  test binary, not running it.** Moving tests to a small crate wins on build, not on run.

**Simulation throughput** (one thread; an "event" is one virtual-time step: a submit, arrive, heard, end
or wake, followed by a dispatcher pass over every waiting endpoint)

| Seeds | Run 1 | Run 2 | Run 3 | Events | Events/s | Conditions |
|---|---|---|---|---|---|---|
| 1,000 | 0.42 s | 0.39 s | 0.41 s | 134,903 | ~330k | quiet |
| 10,000 | 3.97 s | 4.18 s | 4.00 s | 1,338,074 | ~330k | quiet |
| 100,000 | 40.2 s | 39.4 s | 38.8 s | 13,431,272 | ~340k | busy (load 3.7–4.1) |

Determinism check: identical event counts on every repeat. One seed is ~0.4 ms and ~134 events, which
covers 1–5 virtual minutes of traffic.

**The old suite against the same mutants**

`spec.rs`, run on the wired daemon with each mutant in the kernel: M1 12 of 78 tests fail, M2 27, M3 23,
M4 1, M5 4, M6 hangs (an async test never returns; killed at 7 min, then at 300 s on a rerun), M7 hangs, M8 7, M8b 15, **M9 0**, M10 7, M11 1, M12 13, M13 2, M14 hangs.

What this shows:
* `spec.rs` kills more mutants by *count* than the simulation, because it pins exact values.
* **The same exactness is the lock-in.** Dropping the 100 ms margin, a slack constant, breaks 23
  separate tests. Changing the margin on purpose is a 23-test edit, where the simulation and its
  invariants stay green and only the three timelines change, as one reviewable picture diff.


## 6. Judgement: what in `spec.rs` this could replace

`spec.rs` is 5,474 lines: 78 tests in 3,600 lines, plus about 1,870 lines of helpers, the pacing rows
(166 lines) and fixtures.

**Plausibly replaced** by the simulation plus timelines. These are sync tests of the count, the lanes,
opening and keying; the simulation states each as an invariant over all runs rather than one example:

| Test | Lines |
|---|---|
| `pacing_table` + `pacing_rows` | 20 + 166 |
| `n6_same_policy_name_shares_counters_across_endpoints` | 29 |
| `n6_n7_different_policies_are_independent` | 23 |
| `n24_an_uncounted_send_is_no_send_since` | 12 |
| `n23_a_heads_full_report_holds_the_window_whoever_filled_it` | 29 |
| `n9_new_definition_replaces_old` | 24 |
| `n9_a_new_shape_replaces_the_report_and_keeps_the_sends_since` | 39 |
| `c222_a_busy_lane_refuses_and_another_admits` | 21 |
| `c222_a_report_that_moves_a_route_moves_its_send_with_it` | 27 |
| `c222_a_start_199_ms_after_another_waits_1_ms` | 15 |
| `c223_a_heads_end_opens_its_route_and_its_report_teaches_without_counting` | 62 |
| `c219_a_report_naming_another_policy_moves_its_route_and_counts_the_send_where_it_started` | 60 |
| `c219_a_full_report_holds_its_window_from_when_it_came` | 51 |
| `c219_a_lost_send_ends_at_its_cut_and_the_next_report_replaces_the_count` | 43 |
| `headerless_counted_response_paces_as_if_counted` | 65 |
| `c219_the_rules_age_from_their_report_and_a_send_with_none_moves_only_the_wait` | 25 |
| `the_eta_frees_a_full_window_at_its_report_time_plus_period_and_margin` | 28 (the margin needs a timeline or skew) |
| `account_rules_are_paced_per_account` | 55 |
| `ip_rules_share_state_across_accounts` | 52 |
| `mixed_scope_and_accountless_sends_use_the_shared_state` | 46 (it pins the defect above) |
| `c223_a_heads_full_429_teaches_its_lane_and_counts_no_send` | 19 |
| `malformed_observation_never_erases_a_known_policy` | 38 |
| `c219_is_live_while_a_wait_runs_or_a_send_is_unanswered` | 28 (only if an `is_live` invariant is added) |

That is **about 1,000 lines of tests plus their share of the helpers**, roughly 1,300–1,500 lines. The
async tests that drive the count through the real choke point (`headerless_503_on_an_established_policy…`,
`transport_failure_on_an_established_policy…`, `c219_a_held_bodys_report_is_dated_at_its_headers…`,
`c219_a_pair_at_one_instant…`, `c219_the_discovery_overlap_admits_at_most_one_send_over`) could shrink to
one wiring smoke test each once the choke point is simulated too (see below).

**Must stay** (or move into the kernel crate as small tables, where they build in seconds):
* The header grammar and caps (~210 lines): `n5_header_contract_parses`, `retry_after_*`,
  `full_policy_accepts_*`, `a_documented_scope_*`, `a_missing_rule_header_*`, `a_rate_line_says_*`,
  `d8_full_header_grammar_*`, `policy_deadline_fields_*` (2), `observe_and_wait_for_are_total_at_and_above_deadline_bounds`,
  `retry_after_product_vectors_*`, and the proptest `a_generated_header_set_parses_within_its_caps…`.
  The simulation only ever emits well-formed headers.
* ETA (~310 lines): `eta_*`, `etas_for_*`, `c219_the_eta_*`. The simulation never calls `eta_for`. An
  "ETA is exact when nothing else happens" invariant is an easy addition that would retire most of them.
* Classification and wiring: the precedence/429/3xx/truncation tests, `c161_*` (deadlines, the transport
  seam), `c128_*`/`c205_*` (bearer and session origin), `c220_*` (a body stands), the ceiling tests
  (rails), `c225_*`, and `c222_the_next_send_on_a_lane_meets_the_closure…` (ladder). These are the
  choke point's I/O and must keep at least one real-wiring test each. `url_path_strips_host` and
  `a_journaled_location_*` stay.

**What the simulation cannot see:**
* bucket behaviour GGG has not told us. The model is N62 exactly; if N62 is wrong, both sides agree on a
  wrong world. Journal replay against the model is the check on the model.
* clock skew and margin.
* the ladder's closures, persistence across restarts and Cloudflare blocks. The crude ladder is a stand-in.
* the rails (ceilings, journal), bearer and token rotation.
* real concurrency (one thread, no `Mutex` interleavings).
* the dispatcher's own ordering (it is a random rotation here).
* the user-agent, transport cut-offs, malformed headers.

**One level up** (choke + ladder + dispatcher under simulation). The decision logic is mostly pure; the
I/O is entangled in a few places:
* `ChokePoint` holds `Arc<dyn Clock>` (async `sleep`/`sleep_until`/`sleep_either`, plus a wall face), a
  `Mutex<Limiter>` plus a `Notify` (`tell_changed`), `Box<dyn Transport>` (async), the `Rails`, the
  `Ladder` and the bearer. The `step` function in `choke.rs` (lines 1244–1300) is already a near-pure
  decision. It reads the rails' halt, the limiter, the ladder's admit and the head choice, and returns
  `Step::{Busy, Wait, Go, Halted}`; it could become a kernel function over plain values.
* The ladder: `ladder::step` is pure, but `Ladder` persists closures with `std::fs` (`ladder.rs` ~758,
  ~790) and reads the wall clock and `News`. Split it into a pure `LadderState` (in: an answer's verdict
  and the instant; out: closure changes) and a thin persister.
* The rails write the journal and ceilings through `std::fs` and the store's `world::RailsState`. They
  need the same split: their halt decision as a value, their writes as emitted effects.
* The dispatcher is tokio tasks over the SQLite queue (`daemon/dispatch.rs`, `queue.rs`). In a simulation
  it would be the event loop itself; only its ordering policy needs to be a pure function to be shared.
* The tests already have `ParkingClock` and an in-process transport, so a tokio-paused, single-thread
  "turmoil-style" harness is the cheaper middle ground: real async code, virtual time, seeded
  transport faults. It keeps the I/O shapes, at the cost of async test builds (the daemon test binary
  is the slow part measured above).

## 7. Honest limits of this PoC

* The checker's excuses (discovery, foreign, reshape) are where its strength is spent. They are written
  from C219/C222's text and from the checker's own record of what the client heard, never from the
  limiter. They are still judgement, and a too-broad excuse hides bugs: M9 took 56k seeds and was
  caught only by the strict no-excuse mode.
* Liveness is coarse: it catches deadlock and gross slowdowns (M5), not small throughput regressions (M6).
* The generator's limits are smaller than GGG's, to reach edges quickly. Rates of the "one over" are
  inflated accordingly.
* The model was written by the same author as the driver, in one sitting, so it shares my reading of the
  claims. Its independence is from `limiter.rs`, not from me.
* Line counts after rustfmt exceed the 600-line target (1,151 for model + driver + checkers).
* Context: `.cargo/mutants.toml` already runs cargo-mutants weekly over the limiter and choke point,
  judged by the daemon's tests, and says "a run is hours". It excludes `replace > with >= in
  Limiter::take` as equivalent. With the kernel split out, the limiter's mutants could be judged by the
  kernel crate's tests in about 1–2 s each (one rebuild plus the simulation), not by a daemon rebuild.
* The container restarted once during the work. A background spec-mutation run was lost and rerun,
  and the kernel source was restored from its pristine copy and re-verified green.
* `SendId`'s inner field was made `pub` and did not need to be.
* The mixed-scope finding is behind `SIM_MIXED=1` so that the default suite is green. It should become
  an issue (`trigger:ruling`), not a silent exclusion.

## 8. The interlock experiment

### 8.1 What was built

`crates/acquisition-pacing/src/interlock.rs` is 207 lines, 163 of them code. It shares only the parsed
`Policy` type with `limiter.rs`.

The API: `may_start(endpoint, counted, now) -> Result<(), Veto>`, then `started`, `heard(id, Option<&Policy>)`
and `ended`. The vetoes are `Spacing(next)`, `LaneBusy`, `Unlearned` and `Full(next)`.

The rules:
* **Spacing:** 200 ms between starts.
* **Counters:** a rule named `Account` is counted per account and `Ip` is shared (N23/N37). Any other rule
  name makes the route unlearned.
* **Lanes:** one open send on any counter a known endpoint's last report named.
* **Windows:** a window is full when the report's hits plus our own counted sends that are not inside that
  report reach `max`. A report's hits expire at heard + period + 100 ms. Our own sends expire at their
  heard or end + period + 100 ms. A headerless send counts until its end + period.

What it does with a route it knows nothing about (the question the task asked):
* **Uncounted sends (HEAD) go.** This is invariant 1's "known to count" discovery carve-out.
* **Counted sends are vetoed `Unlearned`.** In the simulation, the caller sends the HEAD instead.
* **Exception: a route declared alone with a quiet period.** This is the token endpoint, N33: its own Ip
  policy, 60 per 30 s. Such a route may send one blind counted send, never beside an open one on the route,
  and never within `quiet` of the last start. This is a stated trust, not a proof.

**Three holes, all found by the simulation.** The first version passed the correct limiter on 10k seeds in
both worlds. Driven by mutant M10 (a limiter with no busy rule), the simulation found three holes, each a
real 429 or lane breach:
1. **Unbounded blind GETs on a route declared alone.** Seed 1543: two token GETs 200 ms apart, answered 429.
2. **Blind sends took their lane only from their own report.** Seed 0: a GET on the now-known endpoint
   overlapped an open blind HEAD.
3. **An open send kept its pre-remap counters** (N9). Seed 137.

Fixes:
* The alone-route quiet rule, for hole 1.
* When a report arrives, the counters it names are added to every open send on that endpoint, for holes 2
  and 3.
* One more, for conservatism: a later report never replaces a newer one.

**Lesson:** an envelope that has only been checked behind a correct limiter has not really been checked.
The interlock needs an adversarial driver of its own.

### 8.2 (a) Unmutated limiter, interlock off → on (10k seeds each)

| World | Seeds failing | 429s, server unchanged | Excused 429s (discovery / foreign or reshape) | Mean job wait |
|---|---|---|---|---|
| Default | 0 → 0 | 187 → **0** | 625/329 → 282/322 | 39,689 → 39,450 ms |
| `SIM_MIXED=1` | **37 → 0** (25 × 429, 12 × strict) | 286 → **0** | 797/264 → 286/262 | 35,699 → 35,473 ms |

* **Throughput:** the cost is negative. Jobs finish about 0.6 % sooner because fewer 429 restrictions
  happen. Simulation CPU rises by about 28 % (3.3 s → 4.2 s for 10k seeds).
* **(c) Mixed-scope seed 47** passes with the interlock on.
* **Excused 429s that remain** all happen in runs with foreign hits, reshape or remap. No interlock can
  see those (8.6).

The vetoes in the default world, explained:
* **2,952 "unlearned, HEAD instead":** the limiter wanted a blind counted GET on an endpoint no report had
  named (C219's discovery GET). The interlock turns each into a HEAD, which costs one extra round trip.
* **8,251 "window full":** each was classified against the model server at veto time, counting sends
  still on their way.
  - 1,469 would really have been refused. These are the limiter's "one over" and mixed-scope cases.
  - 6,782 were conservative. The interlock keeps a hit until headers + period + 100 ms. The server drops
    it at its bucket's start + period (N62), up to one bucket earlier. Some own sends are also
    double-counted beside a report that already includes them.
* **98 "lane busy":** not classified one by one. They are consistent with counters merged after a remap.

### 8.3 (b) All 15 limiter mutants, interlock off → on

Columns are failing seeds out of 10k, by first failure. "Wire" means a 429, the strict no-excuse 429 rule,
spacing, or one send per lane. Liveness is listed separately.

| Mutant | Default world: off → on | `SIM_MIXED=1`: off → on |
|---|---|---|
| none | 0 → 0 | 37 → 0 |
| M1 ignore sends-since | 357 → 0 | 332 → 0 |
| M2 off-by-one on max | 6,413 → 0 | 5,990 → 0 |
| M3 drop REPORT_MARGIN | 0 → 0 | 38 → 0 |
| M4 spacing 199 ms | 8,686 → 0 (182k spacing vetoes) | 9,056 → 0 |
| M5 ignore a lower count | liveness 643 → liveness 643 | liveness 570 → 570 |
| M6 count HEADs | 0 → 0 | 37 → 0 |
| M7 busy by the start lane | 8,548 → 0 | 8,668 → 0 |
| M8 headerless as uncounted | 315 → 0 | 316 → 0 |
| M8b headerless dropped | 639 → 0 | 574 → 0 |
| M9 older report replaces | 0 → 0 | 37 → 0 |
| M10 no busy rule | 9,746 → 0 | 9,759 → 0 |
| M11 unanswered not counted | 0 → 0 | 37 → 0 |
| M12 report dated at handoff | 3,110 → 0 | 2,879 → 0 |
| M13 Ip keyed per account | 1,430 → 0 | 3,050 → 0 |
| M14 name-change report ignored | 47 → 0 | 88 → 0 |

* **With the interlock on, no mutant puts a violation on the wire.** "429, server unchanged" is 0 in every
  cell.
* **Throughput is the cost.** For example, M2 triggers 448k "window full" vetoes and M10 824k "lane busy"
  vetoes.
* **M5 is a liveness bug.** It over-waits, so an interlock that can only say no cannot help it.
* **Caveat: these "→ 0" cells are for the fixed interlock.** With the first version, some violations got
  through, in the default / mixed world:
  - M7: 112 / 108 lane violations.
  - M13: 1 / 5 lane violations.
  - M14: 2 / 7 lane violations.
  - M10: 5,272 lane violations and 16 interlock 429s.

  Fixes (1)–(3) in 8.1 closed all of them.

Raw data, all in /tmp/claude-0/s/785317677639/scratchpad/mut/:
* results-interlock.txt: first version, off and on.
* results-interlock2.txt: fixed version, on.
* results-ilmut.txt and results-ilmut2.txt: the interlock mutants in 8.4.

### 8.4 Exhaustive check of the interlock alone (`tests/exhaustive.rs`, 385 lines)

**Setup:**
* **Server:** a separate tiny server written from N5/N23/N24/N25/N62. It is hashable, which the
  simulation's model is not.
* **Client:** greedy. It takes every start the interlock allows: a GET, or the HEAD it may send instead.
  It branches over every route, plus one optional wait per path.
* **Time:** 100 ms ticks.
* **Fates per send (6):** arrival now or one tick late, then headers, with the body at once or one tick
  late; headerless; lost after the server counted it; lost before it arrived.
* **Search:** DFS with a visited-hash set.
* **Asserted on every path:**
  - no 429;
  - no two starts within 2 ticks;
  - no two unanswered sends on one lane once both routes are known (invariant 1's wording).

**Worlds:**
* W1: one route, Account 2 per 1 s.
* W2: two routes share Account 1 per 1 s plus 2 per 2 s.
* W3: two accounts, Ip 2 per 1 s shared plus Account 2 per 1 s.

Each runs with three N62 grids: bucket 1 tick; bucket 1 s at offset 0; bucket 1 s at offset 0.4 s.

**Result:**
* 9 worlds, **22.1 M states**, about 15 M leaves.
* Depth 16 ticks (W1) and 12 ticks (W2, W3).
* **No counterexample.** 134 s in release mode on 2 jobs under `nice`. To rerun it: `EXH=1 cargo test --release --test main exhaustive -- --nocapture`. The
  default suite skips it.

Interlock mutants:

| Interlock mutant | Exhaustive check | Simulation (correct limiter, interlock on, 10k seeds) |
|---|---|---|
| I1 own sends not counted | killed: 429 in W1 after 4,324 states, 22 ms | killed (10 seeds) |
| I2 `>` for `>=` | killed: 8 states | killed (10) |
| I3 every heard send taken as inside the report | killed: 4,324 states | killed (10) |
| I4 Ip keyed per account | killed: W3 lane breach after 373 states | killed (1) |
| I5 no lane rule | killed: 39 states | **survives** |
| I6 blind counted sends allowed | killed: 111,550 states, 0.6 s | killed (98) |
| I7 gap 100 ms | killed: 3 states | **survives** |
| I8 SLACK 0 | survives: equivalent here (the model has exact clocks) | survives |
| I9 report expires from its send, not its headers | survives (arrival lateness ≤ 1 tick = SLACK); **I8 + I9 killed in 13,432 states** | survives |
| I10 drop "one blind send per endpoint" | survives: redundant, because the report-time counter merge covers it. Also no effect on the simulation under M10. **Delete it.** | survives |

* **7 of 7 behavioural mutants are killed, each within about a second.**
* **The simulation behind a correct limiter misses I5 and I7.** It catches I1–I4 and I6 only because the
  real limiter itself goes "one over".

Limits of the exhaustive check:
* **Short horizon:** 1.2–1.6 s, so W2 and W3 barely see one expiry.
* **Fates cut to 6 extremes.** With the 12-fate set, W1 alone reached 1.5 M states at 12 ticks and did not
  finish in 300 s at 16 ticks.
* **Arrival lateness ≤ 100 ms.** This is why I9 survives.
* **Not covered:** an alone route, remap, reshape and foreign hits.
* **The state does not shrink.** Deduplication is weak because the interlock never forgets a send, so the
  state space grows with the horizon (8.5).

### 8.5 Sizes and speeds

| Item | Size / time |
|---|---|
| `interlock.rs` | 207 lines (163 code) |
| `limiter.rs` | 881 lines |
| Exhaustive checker | 385 lines |
| Simulation wiring | about 80 lines |
| Simulation, 10k seeds | 3.3 s off → 4.2–5.0 s on |
| Exhaustive check | 134 s release. A weekly or per-change job, not a per-gate one |
| One interlock mutant judged | 3 ms – 0.6 s once built. About 7 s wall time including the rebuild |

**A real defect for production use:** the interlock never prunes `sends` or `reports`, so its memory grows
with uptime. Pruning, for example dropping ended sends older than the longest period + SLACK, is itself
unsafe if it prunes too early. It would need a longer-horizon check.

### 8.6 Judgement

**Does the architecture hold up? Yes, with one condition.**
* Across 15 limiter mutants × 2 worlds × 10k seeds, nothing that the simulation can judge reached the wire
  with the interlock on.
* On the correct limiter, it removed the C219 "one over" 429s and the mixed-scope bug. Throughput did not
  drop; it rose slightly.
* That splits the work: the limiter becomes a performance component, whose bugs cost waiting time (M5).
  The 160-line interlock is the only safety component, and it can be checked exhaustively.
* **The condition:** the interlock is not correct just because it is small. Its first version had three
  holes. They surfaced only when a broken limiter drove it. It needs its own adversarial check: the
  exhaustive one above, plus the simulation with mutant limiters as adversaries. "Simple, therefore
  obviously right" was false here.

**What it trusts its caller for, and whether a type could remove each trust:**

| Trust | What breaks if the caller is wrong | Can a type remove it? |
|---|---|---|
| The `counted` flag (HEAD vs GET, N24) | A GET passed as `counted = false` skips every window check | **Yes.** `may_start` mints a `Permit { route, account, method, id }` with private fields. The transport's only send function takes the permit by value and sends exactly that method. |
| Endpoint → URL and account → token binding | The interlock judges `r@a`; the transport may send another URL or token | **Yes, the same way.** The transport builds the URL from the permit's route and takes the token from the permit's account handle. One permit is one send. |
| The caller reports `started`, `heard` and `ended` honestly and in time | The lane frees too early (C222) | **Mostly.** Minting the permit records the start. The transport hands headers to the interlock itself. The in-flight handle's `Drop` calls `ended`. |
| `now` is monotonic and real | Every expiry | **Partly.** Pass a clock the interlock owns, injected in tests. |
| `declare_alone(route, quiet)` (N33) | A blind token GET on a policy that is not its own, or not 1 per `quiet` | **No.** It is a ruling or config trust. |
| Rule names `Account`/`Ip` mean what N23/N37 say | Counting by the wrong scope | **No.** It rests on the claims, and an unknown rule name fails closed to HEAD-only. That can starve a route. |

Note on the HEAD substitution: when a route is unlearned, the simulation sends a HEAD instead of the blind
GET. That changes the caller's behaviour. In the daemon, the C223 opening HEAD mostly does this already.

**What no interlock can see:**
* **Foreign hits** on the same account or IP (N23). The 322 excused 429s remain with the interlock on.
* **A reshape or remap before the next report** (N9).
* **A wrong N62.** If GGG ever counts a hit for longer than one period after its arrival, the expiry
  arithmetic is wrong. It is a claim, not a check.
* **Clock error larger than SLACK.**
* **Cloudflare (invariant 3).** It is a different layer, and a block is not a 429.
* **A request the transport resends below the permit.** The permit type is what closes that.

**For the "remove the need for tests" question:**
* The safety tests in `spec.rs` (spacing, one send per lane, window-full rows, the C219 one-over) can be
  held by the interlock's exhaustive check plus the simulation. The limiter's safety then no longer needs
  pinning row by row.
* What the limiter still needs is liveness and throughput testing (M5, M6, M11). That is cheaper and lower
  stakes.
* The permit type would remove the remaining caller trusts structurally: counted, binding and lifecycle.
