# lanes-0, questions 2 to 4 (and the closure share of 5): the TLA+ model

The modeller's record for `roadmap/briefs/lanes-0.md`, checking
`roadmap/briefs/lanes-design.md` at main `3ad101ae`. Written before reading
`audits/lanes-2026-12/PREDICTIONS.md` (not read).

**Round 3** (sections 15 to 19, after round 2) checks the brief's crash rule
at `fb71c8a02` in a third module, `R3.tla`. Where it supersedes a round-2
statement, that is marked in place.

**Round 2** (sections 8 to 13, at the end) answers the attacker's read
(`audits/lanes-2026-12/attack/model-52e06cc2.md`) and models the revised design
(R1 to R5) in a new module, `Rev.tla`. Where round 2 supersedes a round-1
statement, the statement is marked *[superseded: section N]* in place; the
rest of round 1 stands as it was checked.

Tools: TLC2 2.19 (v1.7.4), `tla2tools.jar` sha256
`936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`,
OpenJDK 25.0.5.

## Files

| File | What |
| --- | --- |
| `Lanes.tla` | rules 2, 4, 5 (and the share of 1 and 6 they need), the closure file, the job rows, crashes, the restore, the ghost |
| `MC.tla` | constant functions (lanes of jobs) for the configs |
| `Join.tla`, `MCJ.tla` | rule 1's late join (routes of one policy, lanes not on disk) against rule 4's closures |
| `gen.py` | writes `cfg/<name>.cfg` for `Lanes.tla`; its table is the list of checks |
| `cfg/*.cfg` | one per check (`join_*` for `Join.tla`) |
| `run.sh`, `runj.sh` | run checks; `out/<name>.out` is TLC's output; a violation is copied to `traces/<name>.trace` |
| `brief.py`, `briefj.py` | print a trace one line per step: the event, then what changed |
| `traces/*.trace` | every violation found (TLC's full output, state by state) |
| `traces/superseded/` | violations of the remedy's earlier versions (the hold kept in memory only, which a clean exit at the cap then a start forgets); the configs now hold |

Every result below is `./run.sh <name>` (or `./runj.sh <name>`), which runs, from this directory:

```sh
java -Xmx3g -XX:+UseParallelGC -cp $TLA2TOOLS \
  tlc2.TLC -workers 4 -metadir meta/<name> -config cfg/<name>.cfg MC.tla
# Join: ... tlc2.TLC -deadlock -workers 2 -metadir meta/<name> -config cfg/<name>.cfg MCJ.tla
```

(The early runs had no `-Xmx3g`; it only caps the heap.) Read a trace with
`python3 -I brief.py traces/<name>.trace` (`briefj.py` for `join_*`).
Closures print as `scope:kind/rung/ticks-left`, `+T` while a trial is out;
kinds `q` (a 429's), `r` (a run's), `b` (a block's), `x` (the remedy's hold).

## 1. The model's assumptions

### About the server and the world

| Assumption | Source |
| --- | --- |
| A 429 of GGG's carries its report; it names the policy, and its route joins that policy's lane | N5, N6, N25 |
| Policies of one name share a counter whatever the route; a route's policy is unknown until a report | N6; rule 1 |
| A HEAD carries the report and is uncounted (`HeadFree` in `Join.tla`) | N24 |
| What GGG answers a HEAD while a policy is restricted is unknown; both "only 429" (`ServerHonest`) and "anything" were checked | a model choice (N24 is silent) |
| A block is C129's verdict; a Cloudflare 429 (1015) is one | C129, N48 |
| An answer may be absent (the deadline passes): kind `none` | N35's kin; rule 4 ("or none") |
| A Cloudflare 5xx is not "an answer of GGG's own"; a 4xx of GGG's is | rule 4's table; a model choice for where N35's origin 503 falls (not separated) |
| A request whose daemon died is still answered at the server, any answer; nobody reads it | a model choice (the strongest reading of "a crash at any instant") |
| A send's deadline is no longer than the shortest closure, so no request is on the wire across a tick | `REQUEST_TIMEOUT` = 60 s (`choke.rs`); first length = Retry-After + 60 s |
| The server finishes a request within its deadline | a model choice |
| Writes are synchronous: a row or the closure file is written whole or not at all, and a crash loses the writes owed | `queue.rs` (persist under the lock); the file's atomic replace is a model choice the design does not state |
| The restore re-queues a running row as waiting, and fails it as interrupted on a route that takes no HEAD | `queue.rs` `restore_jobs` ("as now", rule 5) |
| The run of failed answers is per lifetime; only a 2xx resets it | a model choice (rule 4 does not say) |
| Counts, spacing, the 60 s wait of a lane no report reached, padding and buckets: absent; a send is never held by its count | out of these questions (Q1, Q6); absence only adds behaviours |
| Priority: any waiting job of the lane may be taken | a superset of "the highest priority" |

### The ghost

`gcl` is the closures the design's ladder makes of every answer the server
gave, including answers a crash kept the daemon from reading, never lost.
A send the ghost says is under a standing closure, or a trial while the
ghost's trial is still at the server, is the violation of question 2. This
is the strongest reading of "with a crash or a restart at any instant";
a weaker property (only answers the daemon read) is what the
`StaleKinds = {"ok"}` configs approximate.

## 2. Constants and bounds

Baseline (`cfg/base.cfg`, generated): two lanes `A`, `B` plus the every-lane
scope; jobs `j1` on `A`, `j2` on `B`; `MaxRung = 1` (two rungs, the second the
cap; one config uses 3); `RunLen = 2` (for five); `MaxRetry = 1` (for C26's 2);
`MaxBad = 6` answers other than a 2xx (2 in liveness); crashes 0, 1 or 2;
one unreadable start where named; `Len(r) = r + 1` ticks.

| Bound | What it could hide |
| --- | --- |
| 2 lanes (3 in `loss3_*`, `jobs3` has 2 jobs on one lane) | an interaction needing three lanes' closures at once; the loss count scales with lanes and is shown at 3 |
| 1 or 2 jobs per lane | starvation among many jobs of a lane (liveness is per lane, by weak fairness) |
| 2 or 3 rungs, `Len(r) = r + 1` | nothing about order (ends stay monotone in the rung); the hour and the doubling's arithmetic are not here |
| `RunLen = 2` | a run broken in the middle by a crash more than once |
| `MaxRetry = 1` | C26's 2 behaves the same per retry |
| 1 crash (2 in `crash2_*`, the join model) | a fault needing three crashes; the Q4 count is shown tight at 2 |
| `MaxBad` | longer adversarial runs; in liveness it *is* the assumption "the server in time answers 2xx" |
| `Cap` (ghost counters saturate at 4, 3 in liveness) | counts above the cap; every bound checked is below it *[superseded: section 8, A1: `WireBound` after two crashes is 4, the cap itself; rechecked with `Cap = 6`]* |

What the ticks cannot tell apart: anything shorter than the shortest closure
(the 200 ms spacing, the one-second buffer, a send's latency, how long a
restart takes, Retry-After against 60 s). A restart may happen in zero ticks,
so "the next lifetime sends at once" means "as soon as it starts".

## 3. Results

Distinct states as TLC reports them; "holds" is within the bounds of its
config. Configs are in `gen.py`'s table, which notes each.

### Question 2: closures

Properties (`Lanes.tla`): `NoSendUnderClosure == ~vUnder` (no send starts on a
lane while a ghost closure over it has ticks left), `NoSecondTrial == ~vSecond`
(no trial starts while the ghost's trial of its scope is at the server), and
the action property `OnlyTrialChanges` (an answer changes no standing
closure of the daemon's but one it was the trial of).

| Config | Reading | Result | States |
| --- | --- | --- | --- |
| `base` | design; running write and send start one step; no crash | holds (all of Q2 and Q4) | 357,254 |
| `flagged` | lane B takes no HEAD | holds | 108,639 |
| `jobs3` | 3 jobs (2 on one lane), one cancel | holds | 9,320,892 |
| `ev3_nocheck` | write, then send, checked only before the write | **violated** `traces/ev3_nocheck.trace` | |
| `ev3_recheck` | write, then send, checked again at the send, the job put back to waiting | holds | 441,505 |
| `crash_under` | design, one crash | **violated** `traces/crash_under.trace` | |
| `crash_under_okstale` | the same, answers lost to the crash all 2xx | **violated** `traces/crash_under_okstale.trace` (the write window alone) | |
| `crash_second` | design, one crash | **violated** `traces/crash_second.trace` | |
| `crash_remedy` | write-ahead "worst", the crash hold, closure file first | holds | 25,845,554 |
| `crash_jobFirst` | the same, job row first | holds | 35,417,673 |
| `crash_free` | the same, either order | holds | 41,499,616 |
| `crash_noWA` | the hold and order, no write-ahead | **violated** `traces/crash_noWA.trace` | |
| `crash_wa_rung` | write-ahead of "none" only (its rung) | **violated** `traces/crash_wa_rung.trace` | |
| `crash_noCSC` | write-ahead, no hold | **violated** `traces/crash_noCSC.trace` | |

The unreadable file (ruling 6), `RestartUnreadable` with `LossBound(K) ==
lossSends <= K` (sends under a ghost closure from that start to the first
answer read):

| Config | Lanes, crashes | Result |
| --- | --- | --- |
| `loss3_K2` | 3, 0 | violated: 3 sends (`traces/loss3_K2.trace`) |
| `loss3_K3` | 3, 0 | holds, 3,907,156 states |
| `loss2_K1` / `loss2_K2` | 2, 1 | violated: 2 per lifetime, and a crash before any answer adds 2 more (`traces/loss2_K2.trace`) |

So: one send per lane with waiting work, the HEAD on each, before one is
answered; each lifetime started before an answer adds as many.

The join model (`Join.tla`, two or three routes of one policy `P`; ghost =
the server's `P`):

| Config | Reading | Result |
| --- | --- | --- |
| `join_lane_nocrash` (any send) | lane-keyed, no flag | **violated**: a route not yet joined sends its HEAD under `P`'s closure |
| `join_lane_flagged_get` (GETs) | both routes flagged | **violated**: the second route's GET under `P`'s closure |
| `join_single_flagged_restart` (GETs) | one flagged route, a restart | **violated**: its own closure does not hold its first GET of the next lifetime |
| `join_single_flagged_restart_routekeyed` | the same, step 1's route key | holds (64 states) |
| `join_route_get` (GETs) | step 1's route key, two routes | **violated**: the other route's GET under the policy's restriction |
| `join_trial_dishonest_headfree_two` / `_three` (GETs) | lane-keyed, no flag, HEAD uncounted, server unconstrained, 2 crashes | holds (3,321 / 15,817) |
| `join_trial_honest_headfree_one` / `_two` / `_three` | the same, server honest | holds |
| `join_any_dishonest_headfree_two` | "only the trial's answer" removed | **violated** |
| `join_dated_*`, `join_mono_*` | two restatements of "only the trial's answer" I tried | **violated** (both worse than the design's rule) |

### Question 3: no wedge

Property: `Served == \A j \in Jobs : <>(djob[j].st \in Terminal)` (every job's
row ends terminal). Fairness, each a conjunct of `LiveSpec`:
`FairTime` (WF of a tick: time advances), `FairAnswer` (WF per lane of an
answer or its deadline, and WF of a request whose daemon died finishing at
the server), `FairRestart` (WF of a start while an open row exists: a daemon
that exited is started again while work waits), `FairDaemon` (WF of picks,
sends and writes per lane). Finitely many jobs (2); finitely many crashes;
`MaxBad = 2` makes "the server in time answers 2xx".

| Config | Dropped or changed | Result | States |
| --- | --- | --- | --- |
| `live` | nothing | holds | 5,712 |
| `live_rung2` | three rungs | holds | 5,589 |
| `live_crash` | one crash | holds | 464,240 |
| `live_flagged_crash` | lane B takes no HEAD, one crash | holds | 83,917 |
| `live_remedy_crash` | the remedies, one crash | holds | 314,985 |
| `live_norestart` | no restart while work waits | **violated** `traces/live_norestart.trace`: exit at the cap, the closure ends, nothing starts |
| `live_notime` | no time | **violated** `traces/live_notime.trace` |
| `live_noanswer` | no answer and no deadline | **violated** `traces/live_noanswer.trace`: the trial on the wire forever |
| `live_bad_unbounded` | no "in time 2xx" (`MaxBad = 99`: no budget) | **violated** `traces/live_bad_unbounded.trace`: blocks forever, the trial a HEAD each rung, the job waiting; right, but it needs the assumption | 56,579 |
| `live_head401_keeps` | 401s forever, a HEAD's 401 not failing its job (item 7 of section 6) | **violated** `traces/live_head401_keeps.trace`: HEAD, 401, HEAD, no closure and no ladder | 76 |
| `live_head401_fails` | 401s forever, a HEAD's 401 failing its job (the reading modelled) | holds: each job fails, no wedge | 125 |

### Question 4: jobs

| Property | Meaning |
| --- | --- |
| `SentOnlyRunning == ~vNotRun` | a job's request reaches the wire only with its row "running" on disk |
| `TerminalStays` (action) | a terminal row never changes: no outcome is lost |
| `Served` (Q3) | no job stays open forever: none is lost |
| `C26Bound` | C26's re-sends (a 429 read with retries left) per job <= `MaxRetry` |
| `ExtraBound == wire[j] <= 1 + c26[j] + crashes` | every send but the first and C26's is owed to a restart |
| `WireBound == wire[j] <= 1 + MaxRetry + crashes` | |
| `BlockedNeverSentAgain` | no job reaches the wire after a block answered it |

| Config | Reading | Result | States |
| --- | --- | --- | --- |
| `base`, `jobs3`, `ev3_recheck` | no crash | all hold, and `WireNoCrash` (<= 1 + MaxRetry) | above |
| `crash_wire` | design, one crash, 2 lanes, kinds ok/429/block/none | `ExtraBound`, `WireBound`, `SentOnlyRunning`, `TerminalStays` hold | 2,983,392 |
| `crash2_wire` | one lane, one job, two crashes, every kind | the same hold | 783,636 |
| `crash2_wire_tight` | the same | `WireTight` violated: 4 sends = 1 + 1 + 2 (`traces/crash2_wire_tight.trace`) | |
| `crash_wire_nocrashbound` | one crash | `WireNoCrash` violated (`traces/crash_wire_nocrashbound.trace`) | |
| `crash_flagged_wire` | both lanes take no HEAD, one crash | `WireNoCrash` holds: no replay on such routes | 25,536 |
| `crash_c26` | one crash | **`C26Bound` violated** `traces/crash_c26.trace` | |
| `crash_blocked` | one crash | **`BlockedNeverSentAgain` violated** `traces/crash_blocked.trace` | |
| `crash_remedy_blocked` | with the closure remedies | **violated** `traces/crash_remedy_blocked.trace` | |
| `crash_remedy2_blocked` | and a running row fails after a crash | `BlockedNeverSentAgain`, `C26Bound` hold | 2,197,823 |
| `crash_remedy2_all` | every invariant of Q2 and Q4, all remedies | holds | 2,197,823 |

Non-vacuity: every invariant above is violated by some config (Q2's and
`C26Bound`, `BlockedNeverSentAgain`, `WireNoCrash` by the design itself under
a crash, `WireTight` by the bound), and the rest by a deliberate fault
(`Mutant`): `m_norunningwrite` breaks `SentOnlyRunning`, `m_uncountedretry`
breaks `ExtraBound`, `m_extraretry` breaks `WireBound`, `m_replaydone`
breaks `TerminalStays`. `NoJobVanishes` is structural (rows are never
deleted in the model) and says nothing.

## 4. Question 5: the guards, each removed alone

Each removal is from the design with no crash (but the disk's, whose point is
a restart). Each guard's witness (`ReachX`, violated when the guard is
reached) shows the removal is no empty experiment.

| Guard | Removed in | Breaking trace | Witness |
| --- | --- | --- | --- |
| the single trial | `g_single`, `g_single_effect` | B's HEAD goes beside A's trial at the end of a block; with B's 2xx ending the closure and A's Cloudflare 5xx, A's GET then goes under it (`traces/g_single_effect.trace`) | `w_single` reached |
| only the trial's answer | `g_onlytrial_effect`; `join_any_dishonest_headfree_two` | B's HEAD, sent before A's block, lands 2xx after it and ends the every-lane closure; A sends at once (`traces/g_onlytrial_effect.trace`); in the join model a not-yet-joined route's HEAD 2xx ends the policy's closure | `w_onlytrial` reached |
| every closure over a send | `g_all` | A's own lane open, the every-lane closure standing: A sends (`traces/g_all.trace`) | `w_all` reached |
| the closure on disk | `g_disk_clean` (clean exits only) | exit at the cap, the next lifetime forgets the block (`traces/g_disk_clean.trace`) | `w_disk`, `w_exit` reached |
| one send in flight per lane | `g_oneinflight_j3` (2 jobs on one lane) | **none within these bounds** *[superseded: section 8, A2: it bounds the unreadable file's loss, `LossBound2`, which this run did not check]*: Q2 and Q4 hold, 6,011,505 states | `w_oneinflight` reached: a second request on the lane is in flight when the first's 429 opens the closure; its answer is ignored as not the trial's. The guard's work is counting (Q1) |
| (rule 5's order) check, write and send as one step | `ev3_nocheck` | see finding F3 | `w_recheck` reached |

Not mine: the 60 s wait of a lane no report reached, the one-second buffer,
the ladder's 60 s, the doubling, the spacing. The ticks here cannot see them.

## 5. Findings (most serious first)

*[F1's remedy is superseded by section 10: the revised design's R2 and R3
replace the write-ahead "worst" and the hold. Round 1's remedy was not
rechecked under section 8's finer time; the attacker's sequence against it (an
answer that arrives later than its send, with a longer Retry-After) is the
kind `rev_known_crash_nopad` and `rev_known_crash_longRA` show against R2.]*

**F1. A crash lets a send start under a standing closure, a block's included,
and lets the next lifetime re-send a trial at once.** Rule 4: "A closure is
kept on disk." "When it ends one send goes, the trial, and nothing else of
its scope until that is answered." "Any other, or none, closes it again at
its rung." The design does not say when the file is written. Three windows:
(a) a closing answer read, the file not yet written, a crash: the next
lifetime's first send (its HEAD) goes into it (`crash_under`, steps 3 to 6;
with a block, `crash_blocked` steps 5 to 8); (b) a trial on the wire or its climbing answer read
and not written, a crash: the file says the closure ended, so the next
lifetime sends a new trial at once, possibly while the first is still at
the server (`crash_second`), and a crash per trial gives one trial per
restart, unpaced by the ladder; (c) an answer the server gave and the
daemon never read. What closed all three within the bounds (`crash_remedy`,
`crash_jobFirst`, `crash_free` hold: the order of the two writes then does not matter), each shown needed: (i) before a trial starts, the
file says the trial's worst outcome (the next rung, and its end), so a lost
or unwritten answer can only shorten it (`crash_wa_rung`: writing "none",
its own rung, is not enough); (ii) a start after a crash (no clean exit)
holds every scope, each lane and every lane, for at least the first rung,
ended by a 2xx alone and climbing on any closing answer, written to the file
before the first send (`crash_noCSC`; and a hold in memory alone is lost at
a later clean exit). The cost: a crash costs one first rung on every lane,
and a crash during a trial one rung more. Likelihood: (a) needs a crash in
the milliseconds between an answer and its write; (b) a crash during a
trial's flight; both rare, but `dispatch.rs`'s `RUNNING_JOB` doc names a
crash that writes no marker (a panic in hyper's connection task), and a
block is the answer the project fears most.

**F2. A block's job is sent again after a crash.** Rule 4: "a block's fails
and is never sent again (invariant 3)". Rule 5: "A crash after the write is
the restore's interrupted job, as now", and as now (`restore_jobs`) a
running row on a route with a HEAD is re-queued. A crash after the block is
read and before the job's failure is written: the job is replayed
(`crash_blocked`: steps 4 to 10; with the closure remedies it goes as the
next trial, `crash_remedy_blocked`). What held it (`crash_remedy2_blocked`):
after a crash, a running row fails as interrupted. The owner's trade: every
job that was running at a crash then fails, for want of knowing its answer.

**F3. Rule 5's three events need a lock or an undo.** Rule 5: "the job's row
is written running, then its send starts ... A stop or a closure leaves it
waiting, its place and its re-sends unspent (C25, with nothing to undo)."
Goal: "One function says when a send may start." If the closures are read
before the write and the send starts after it, a block on another lane
landing during the write puts the send under the every-lane closure
(`ev3_nocheck`, steps 5 to 7: A's job written running, B's HEAD answered
with a block, A's send starts). Either the check, the write and the send start are one step
under a lock the answer's closure also takes (the reading `base` checks: a
disk write held under that lock), or the send start checks again and puts a
job written running back to waiting (`ev3_recheck` holds): an undo, and a
second write.

**F4. Step 2's lane-keyed closures do not hold a flagged route across a
restart.** Rule 1: "A route sends on a lane of its own until a report names
its policy, then on that policy's lane." Rule 4: "A closure is kept on disk."
Not in scope: "any lane state kept on disk". A closure filed under a
policy's lane covers no route in the next lifetime until a report this
lifetime puts the route on that lane; a route that takes no HEAD (profile,
league, the token endpoint: rule 2's flag) sends its first GET or POST on its
own lane, under its own closure (`join_single_flagged_restart`: one route, a
429, a restart, the GET). Step 1's route key holds it
(`join_single_flagged_restart_routekeyed`). The token endpoint is flagged and
has its own policy (`token-request-limit`, RUN-LEDGER), so a token 429's
closure would not hold the next lifetime's first refresh. Mend: keep with
each closure the routes that were on its lane, or key the file by route.

**F5. A route not yet known to share a counter sends under the counter's
closure.** Rule 1: "routes not yet known to share a counter may overlap."
That accepts it for counts; for closures: always its HEAD
(`join_lane_nocrash`; harmless to counts if N24 holds, but HEADs were the
volume of the one block, N2), and its GET when the route takes no HEAD
(`join_lane_flagged_get`). Under step 1's route key, a route of the same
policy sends its GETs under another route's 429 (`join_route_get`), unless
rule 1's count holds the lane from the 429's report: a question for the Rust
search (Q1), whether the count honours a report's active restriction.

**F6. C26's bound does not survive a crash.** C26: "after `MAX_429_RETRIES`
(2) it fails". A crash between a 429 read with retries left and the
re-queue's write loses the count; the next lifetime grants it again
(`crash_c26`). Re-sends by C26 reach `MaxRetry + crashes`. Today's code has
the same window (`requeue_429`, then `persist`).

**F7. Q4's count.** Within the bounds: a job's request reaches the wire at
most `1 + C26's re-sends + crashes` times on a route with a HEAD (tight:
`crash2_wire_tight`, 4 with one re-send and two crashes, one of them a
replay of a job GGG had answered 2xx, its "done" not yet written), and
`1 + C26's` on a route without (`crash_flagged_wire`), which as now fails a
running row at the restore. No job is lost (`TerminalStays`, `Served`), and
none never written running is sent (`SentOnlyRunning`), the second because
the write is synchronous and precedes the send by construction.

**F8. The unreadable file.** One send per lane with waiting work before one
is answered, each its lane's HEAD (3 lanes: 3; `loss3_K3` holds,
`loss3_K2` breaks); every lifetime started before an answer adds as many
(`loss2_K2`). In the daemon, lanes at a start are one per (account, route),
so the count is the routes with waiting work, 200 ms apart; with answers
in about 200 ms (RUN-LEDGER row 3), one or two in practice. This counts
sends, not rungs: the ladder restarts at its first rung.

**F9. Question 3 holds within the bounds under all five assumptions plus
weak fairness of the daemon's own steps and finitely many crashes, and each
of restart, time and answer is needed.** The restart one is not an
abstraction: rule 4 lets a daemon exit at the cap with work waiting, and C3
starts a daemon only when a client asks, so the waiting job is served when
someone next runs a verb after the end, not before.

## 6. Ambiguities and gaps in the briefs

1. Rule 5, "the job's row is written running, then its send starts" with
   "nothing to undo": a closure arriving between the write and the send. F3.
2. Rule 4 does not say when the closure file is written relative to the
   answer, the trial's start, or the job's row. F1, F2.
3. Rule 4, "Only the trial's answer changes a closure": whether a closing
   answer that is not a trial's may *open* a closure where none stands
   (modelled: it may) and must be ignored where one stands (modelled:
   ignored). Two restatements were checked and are worse (`join_dated_*`,
   `join_mono_*`): keep the rule.
4. Rule 4, "A closure has a scope ..., an end and a rung": whether a lane can
   hold a 429's closure and a run's at once, and what "the same answer" is
   for a run's closure, one failed answer or five (modelled: one closure per
   scope; one failed answer).
5. Rule 4, "five in a row": what breaks a run besides a 2xx (a 429, a 401,
   none?) (modelled: only a 2xx).
6. Ruling 3, "A failed HEAD does not close the lane": whether a HEAD's 4xx or
   5xx joins the run (modelled: no); whether a HEAD that is a trial moves the
   ladder (modelled: yes); whether a HEAD's 204 ends a 429's closure while the
   policy is still restricted (rule 4 says a 2xx ends it; what GGG answers a
   HEAD in a restriction is not in the record).
7. Rule 6, "A 401 ... fails its job": a HEAD is no job's request (modelled:
   it fails the job that waited on it). Read the other way, a 401 on a HEAD
   leaves the route unopened and closes nothing, so a lasting 401 sends a
   HEAD and a refresh per turn with no ladder (`live_head401_keeps`).
8. A job's fate on "none" is not said (rule 4 names a block's, a 429's and a
   run's) (modelled: fails).
9. "Any answer of GGG's own": whether the origin's headerless 503 (N35) is
   GGG's own.
10. "the next lifetime sends the trial": a next lifetime exists only when a
    client starts one (C3). F9.
11. Which closures are "over" a send of a route not yet on its policy's lane,
    and what becomes of a closure opened on a route's own lane once a report
    moves the route. F4, F5.
12. Ruling 6, "read as empty": whether the unreadable file is replaced by the
    next write (modelled) or left, to be lost again at every start.
13. Rule 5, "the restore's interrupted job, as now": the code re-queues
    (replays) a running row on a route with a HEAD and fails it on one
    without; "interrupted job" could be read as "fails as interrupted",
    which would make F2 and F7's crash term vanish on every route.
14. lanes-0 question 2, "with a crash or a restart at any instant": an
    answer the server gave and no lifetime read cannot be honoured by any
    rule that writes only after answers; the property is met only by a
    write before the send or a hold after a crash (F1). The question
    should say which it means.
15. lanes-0 question 2, "the file readable or missing": a file deleted after
    a closure was written is the unreadable case; "missing" was modelled as
    "never written".
16. lanes-0 question 4, "is a job ever lost": no definition; modelled as a
    terminal row changed (`TerminalStays`) or a row never terminal
    (`Served`).
17. lanes-design rule 1 says "One send is in flight per lane"; it is needed
    by nothing in questions 2 to 4 within these bounds. *[superseded: section
    8, A2: it is what makes F8's count one per lane.]*

## 7. What the model leaves out

Counts, reports' contents, spacing, the 60 s waits, the padding and the
buckets (questions 1 and 6); Retry-After's value (the first length is one
tick); the hour (the cap is the second or third rung); tokens and their
refresh beyond a 401 as an answer; accounts beyond one; priority (any
waiting job may be taken); a cancel of a running job; parents and children;
the fault marker (C134) and the brief's "fault in the opening step"; the send
ceiling; the journal; the live-run driver; #457's filing of the every-lane
closure. The join model has no rungs and no jobs.

---

# Round 2

Asked by the coordinator after the attacker's read of round 1
(`audits/lanes-2026-12/attack/model-52e06cc2.md`, at repo `a2aa532e`). Part A
mends round 1's model where the attacker is right; part B models the revised
design (R1 to R5); parts C and D check it. Same tools, same limits (ten
minutes, 3 GB, four workers a run), nothing written in the repository.

## 8. Files added in round 2

| File | What |
| --- | --- |
| `Rev.tla`, `MCR.tla` | the revised design (R1 to R5) with finer time; `MCR.tla` holds the constant functions |
| `gen2.py` | writes `cfg/rev_*.cfg` for `MCR.tla`; its table is the list of round-2 checks |
| `runr.sh` | runs `MCR.tla` checks (`-deadlock`, a 590 s timeout), one at a time, waiting for 5 GB available; verdicts HOLDS, VIOLATED, TIMEOUT. Runs before the coordinator's memory cap used four workers, `-Xmx3g` and `meta/<name>` (some two or three at once, so some state counts that timed out were slowed by each other); runs after it (`rev_prec_loss`, `rev_prec_crash2`, `rev_q4_crash`, `rev_q4_failed_j3`, `rev_prec_crash_jumps1`) two workers, `-Xmx2g`, metadir `/var/tmp/lanes-0-tlc/<name>`, deleted after each. `run.sh` and `runj.sh` now use the same caps |
| `findk.sh` | runs `<prefix>_K0`, `_K1`, ... until one holds: the least K that holds |
| `briefr.py` | prints a `Rev.tla` trace one line per step |
| `traces/rev_*.trace`, `traces/r2_*.trace` | round 2's violations |
| `traces/superseded/rev_cost*` | cost traces under an earlier count (every send under a ghost closure, rung lag included), replaced by section 11's |

`Lanes.tla` and `gen.py` gained round-2 configs (`r2_*`), the constant
`BudgetKinds` (A5) and the witness `ReachRun`; `Join.tla` gained `R4` and
`Headerless`. Every round-1 config regenerates with the old meaning
(`BudgetKinds` = every kind but a 2xx; `R4 = FALSE`, `Headerless = FALSE`).

`Rev.tla`'s time: a tick is a request's deadline (`D = 1`); a request may be
on the wire across a tick; the server decides a request at any age up to `D`
while the daemon waits, and up to `SrvMax` after the daemon has stopped
waiting for it (a deadline or a crash). An answer carries one of two first
lengths, `RAs = {1, 2}` (`{1, 3}` where named): a short and a long
Retry-After. Ladder: the next length is the longer of the answer's own and
twice the last, capped at `Cap = 3` (4 with `{1, 3}`). The ghost applies
the ladder to every answer the server gave, dated from the server's decision;
memory from the daemon's reading; the file holds ends that may jump while the
daemon is down (R5).

## 9. Part A: the attacker's points on round 1's model

| Point | Verdict | Check and result |
| --- | --- | --- |
| A1. `wire` saturates at 4, the bound checked | **accepted** | `r2_crash2_wire_headroom` (`Cap = 6`): `ExtraBound`, `WireBound`, `SentOnlyRunning`, `TerminalStays` hold, 783,636 states; `r2_crash2_wire_headroom_tight`: 4 still reached. Round 1's F7 bound stands, now shown with headroom |
| A2. One in flight per lane bounds the unreadable file's loss (attacker section 4) | **accepted, reproduced** | `r2_attack4_on` (J3: two jobs on A, one on B; A flagged; one unreadable start; no crash): `LossBound2` holds, 13,961,947 states. `r2_attack4_off` (guard removed): violated, `traces/r2_attack4_off.trace`: an exit at the cap, an unreadable start, then B's HEAD and A's two GETs, 3 sends under the ghost block before one is answered, as the attacker derived. Round 1's "needed by nothing" was wrong: it checked the removal against Q2's and Q4's invariants only |
| A3. Ticks during a flight; ghost dated from the answer; two Retry-After lengths | **accepted** | built into `Rev.tla` (section 8); not retrofitted into `Lanes.tla`. What it finds against the revised design is section 10 (`rev_known_crash_nopad`, `rev_known_crash_longRA`) |
| A4. Split the trial's write-ahead from its send; `AtomicPickSend=FALSE` with a crash | **accepted** | `Rev.tla`'s `WriteAhead` is its own step, a crash possible on either side (a crash after it and before the send costs a rung and nothing else: the start reads the trial as answered by nothing). `r2_ev3_recheck_crash` (round 1's model, the write then the send, rechecked at the send, one crash, the as-now restore): `SentOnlyRunning`, `ExtraBound`, `WireBound`, `TerminalStays` hold, 3,799,485 states |
| A5. `MaxBad` is a global budget | **accepted; restated** | what round 1's liveness means: "after finitely many answers other than a 2xx, on any lane, every answer is a 2xx". The per-lane restatement fails: `r2_live_sf` (strong fairness of a 2xx per lane, failures unbounded) **violated**, `traces/r2_live_sf.trace`: a block on B's HEAD closes every lane each time A's HEAD has opened A; per-lane 2xx never reaches A's GET. What holds: `r2_live_sf_blocks` (finitely many blocks, strong fairness of a 2xx per lane, 429s and other failures unbounded): `Served` holds, 260,324 states. With one crash (`r2_live_sf_blocks_crash`): not finished in ten minutes (7.8 M states, no violation in TLC's periodic liveness checks) |
| `ExtraBound` charges every crash to every job | **accepted** | it is a weaker statement than its name. Moot under R1 (section 12: no crash term) |
| Daemon and ghost share the ladder | **accepted in part** | a shared mistake would pass every ghost comparison. Round 2 adds two checks that do not use the ghost: `PRec` (the daemon's own records, section 10) and the honest server's own remaining restriction (`HonestRA`, section 11) |
| `lossSends` measures narrowly | **accepted** | superseded by `Rev.tla`'s `underLife`/`underTotal` (section 11), which count every send under an unrecorded ghost closure on every lane |
| `RunLen` unreachable with one job per lane | **accepted for `base` and the crash configs** | witness `ReachRun`: never violated in `r2_w_run` (J2; 357,254 states): no run's closure is reachable there. Reached in `r2_w_run_jobs3` (J3) and `r2_w_run_headjoins`. So round 1's Q2 results about runs rest on `jobs3` (no crash) alone. Not rechecked with a crash |
| `srv` collapses identical old requests (no attempt ids) | **accepted; mended in `Rev.tla`** | each stale request carries its lane and an epoch (`ep`), so two are never one |
| `g_oneinflight` with J2 is vacuous; `g_single` changes two guards | J2: **accepted** (round 1 also ran `g_oneinflight_j3`, which is not); `g_single`: not re-examined in round 2 |
| A deadline releases the client while the server still owns the request | **reproduced** | `Rev.tla` lets the server decide after the deadline (`SrvMax > D`). `rev_second_slow`: the ghost's second trial at the server. Section 10 says which part of it the revised design can be asked to hold |
| A valid old file (power loss, no fsync) | **reproduced** | `Stale`: a crash may leave the file as before its last write. `rev_known_stale`: a closure written, the write undone by the crash, the next lifetime's HEAD under it. Section 13, finding R-F3 |
| Two live senders | **rejected for one world** | excluded by the world lock and the real-mode lock (C83, `crates/acquisition-daemon/src/daemon/start.rs:385`), held for the daemon's lifetime; not modelled. Another tool on the account is a foreign client, out of scope (Q1) |
| Clock jumps | **modelled (R5)** | section 10 |
| A HEAD answered with a headerless 503 opens the route without learning its policy | **reproduced** | `Join.tla` with `Headerless`: `r2_join_headerless` violated, `traces/r2_join_headerless.trace`: A's HEAD 429 names P; B's HEAD gets a headerless 503 and opens B (rule 2); B's GET goes under P's closure. Violated as well with an honest server (`r2_join_headerless_honest`), since a headerless 503 is an answer GGG's origin gives (N35) |
| A foreign hit; a counted request with no report | not modelled | counts are question 1's (the Rust search) |
| The crash cuts table | see section 12 for the job cuts; R3's one ordering point is the "between persistence and transport start" cut, held by construction in `Rev.tla` (`PickSend` is one step) |

## 10. Parts B and C: the revised design (R1 to R5), P-rec and the ghost

### How `Rev.tla` reads each rule

| Rule | In the model |
| --- | --- |
| R1 | at a start, a row found running fails as interrupted on every route (`R1On`; `FALSE` is round 1's as-now restore) |
| R2 | `WriteAhead(s)`, its own step: before a trial of scope `s` starts, the file records it outstanding (`out`). A start that finds one treats it as answered by nothing: the scope stands again at the next rung, dated from that start |
| R3 | `PickSend` is one step: the closure check, the running write and the send start, with no answer between (the shared ordering point). A closure change sets `pendC`; `WriteJob` waits on it (the file before the row). `ROrder = "every"`: no send is admitted while any closure change is unwritten. `ROrder = "closing"`, R3 as worded: only while a *closing* change (a closure opened or lengthened) is unwritten |
| R4 | `Join.tla` (`R4`): each closure keeps the routes that were on its lane, on disk; a route's send needs every closure naming it open |
| R5 | the file's ends are wall-clock: `JumpFwd` (by `JF = 1`) and `JumpBack` (by `JB = 2`) while the daemon is down; a start reads a remainder past the cap as the cap |
| the hold | `Hold`: round 1's, at a start after a crash every scope is held (kind `x`) for at least the shorter first length, ended by a 2xx alone |

Not modelled: parents, cancels and fault-marked jobs (out of R1's scope);
one send in flight per lane (rule 1) holds throughout.

### Properties

| Property | Meaning |
| --- | --- |
| `PRec` | no send starts while a closure over it stands in memory or in the file, and no trial while the file records one outstanding (unless it is this send's own, armed by `WriteAhead`) |
| `GNoSendUnder`, `GNoSecondTrial` | round 1's ghost properties: no send under a closure the ladder makes of every answer the server gave; no trial while the ghost's is still at the server |
| `GNoSendUnderK`, `GNoSecondTrialK` | the same, counted only until something happens that no rule could know: an answer to a request that was not a trial, given by the server and never read (lost to a crash or a deadline), or a closure read and lost to a crash before its write. A trial's own unread answer is *not* excused: it is what R2 is for |

### Results

| Config | Reading | Result | States |
| --- | --- | --- | --- |
| `rev_base` | R1 to R5, no crash, no loss | `PRec`, `GNoSendUnder`, `GNoSecondTrial` and every Q4 property hold | 2,200,527 |
| `rev_prec_crash` | one crash | `PRec` holds | 24,223,453 |
| `rev_prec_crash_hold` | one crash, the hold | `PRec` holds | 23,695,376 |
| `rev_prec_crash_jumps` | one crash, one forward and one backward jump | not finished (ran beside two others, before the memory cap) | |
| `rev_prec_crash_jumps1` | the same, one lane | `PRec` holds | 390,333 |
| `rev_prec_crash2` | two crashes, one lane | `PRec` holds | 154,105 |
| `rev_prec_loss` | one answer lost (deadline or on the way), no crash | `PRec` holds | 25,973,874 |
| `rev_closingonly` | R3 as worded (`ROrder = "closing"`), no crash | `PRec` **violated**, `traces/rev_closingonly.trace`: a trial's answer *ends* the every-lane block in memory; before the file is rewritten (it still says the trial is outstanding), B's HEAD starts. Conservative: a crash there would only re-close at the next rung | |
| `rev_known_closing` | R3 as worded, one crash | `GNoSendUnderK`, `GNoSecondTrialK` hold | 55,505,664 |
| `rev_ghost_crash`, `rev_second_crash` | one crash, the plain ghost | **violated**: a closing answer read, a crash before its write; the next lifetime sends under it (or two trials at the server) | |
| `rev_second_slow` | an answer lost on the way, no crash | `GNoSecondTrial` **violated** | |
| `rev_known_crash_narrow` | R2 as worded, one crash | `GNoSendUnderK` **violated**, `traces/rev_known_crash_narrow.trace` | |
| `rev_known_crash` | R2 mended (below), one crash | `GNoSendUnderK`, `GNoSecondTrialK` hold | 24,223,453 |
| `rev_known_crash_nopad` | the mend without its deadline | **violated**, `traces/rev_known_crash_nopad.trace` | |
| `rev_known_crash_hold_asworded` | R2 as worded, with the hold | **violated**, `traces/rev_known_crash_hold_asworded.trace` | |
| `rev_known_crash_hold` | R2 mended, with the hold | not run (stopped for the memory cap; the owner has ruled the hold out, and `rev_prec_crash_hold` is the one with-hold config) | |
| `rev_known_crash_noR2` | no R2, one crash | `GNoSecondTrialK` **violated**: the trial on the wire at the crash, the next lifetime's trial at once | |
| `rev_known_crash_longRA` | R2 mended, Retry-After 1 or 3 (`Cap = 4`) | `GNoSendUnderK` **violated**, `traces/rev_known_crash_longRA.trace` | |
| `rev_known_stale` | a crash may undo the file's last write | `GNoSendUnderK` **violated**, `traces/rev_known_stale.trace` | |
| `rev_known_jumpF` | one forward jump while down | `GNoSendUnderK` **violated**, `traces/rev_known_jumpF.trace` | |
| `rev_known_jumpB` | one backward jump while down | not finished in ten minutes: no violation in 41,972,614 states | |
| `rev_known_deadline` | the server decides up to two deadlines after the daemon stops waiting (`SrvMax = 3`), no crash | `GNoSendUnderK` **violated**, `traces/rev_known_deadline.trace`: A's trial times out, R4 closes A again at its rung, the server then blocks it, B's HEAD goes under the block | |

### R2 as worded, and its mend

*[superseded in part: the brief at `fb71c8a02` does not take this mend. Its
crash rule re-closes a marked trial's closure at its own rung, not the next
and not every scope over the lane; section 17, C, checks that rule. R-F1's
shape (a lost block of a lane's send) is still there: section 17, C.]*

`rev_known_crash_narrow` (steps 6 to 11): A's 429 closure ends; the file
records A's trial outstanding; the trial (A's GET) starts; a crash; the server
answers the trial with a **block**; the start re-closes A at the next rung, as
R2 says, but the block covers every lane: B's HEAD goes under it. The unread
answer of a trial can close a scope other than the trial's own: a lane's
trial can be blocked (every lane), and the every-lane trial, sent on some
lane, can be answered with that lane's 429 (`rev_known_crash_wide2`).
And the server may answer after the start (`rev_known_crash_nopad`, steps 9
to 14: the block decided a tick after the start outlasts a closure dated from
the start).

What held, within these bounds (`rev_known_crash`, 24,223,453 states), found
step by step (each trace saved under the step it refuted):

1. a start that finds a lane's trial outstanding also closes the every-lane
   scope for a block's longest first length, and one that finds the
   every-lane trial outstanding closes every lane for a 429's
   (`rev_known_crash_narrow`, `rev_known_crash_wide2`);
2. it does so whatever the every-lane scope's state: if a closure stands
   there it is lengthened to at least that, since its own trial may end it
   before the stale answer lands (`rev_known_crash_wide1`);
3. every closure the start makes for an outstanding trial is dated one
   deadline after the start (`rev_known_crash_nopad`): the server may still
   be deciding;
4. R5's clamp reads an end as at most the cap *plus that deadline*
   (`rev_known_crash_clamp`: the clamp cut the padded end of a closure
   already at the cap).

"Longest first length" is a model term: the design knows a block's (N48's
30 s plus its 60 s) but not a 429's, whose Retry-After is the policy's.
For the every-lane trial the honest statement is "each lane for the
policy's longest restriction"; I would instead read R2 as "every scope over
the trial's lane, at its next rung", which is what the checked mend amounts to
when each scope's first length is its longest.

The hold does not replace the mend: with R2 as worded and the hold
(`rev_known_crash_hold_asworded`), the hold's first length (the shorter one)
ends before the unread block's.

### What `rev_known_crash_longRA` says

With a Retry-After longer than twice the rung (`RAs = {1, 3}`), the unread
answer to an outstanding trial would have climbed further than "the next
rung": R2's closure ends a rung early, and the next trial goes under the
closure the answer would have made (steps 22 to 44). No rule that does not
read the answer can know its Retry-After. The cost is one early trial per
lost trial answer, under the design's own ladder, not under GGG's
restriction if the next answer is honest (section 11).

## 11. Part C: P-cost, the sends a crash costs

`underTotal` counts sends that start while a ghost closure over them has
time left **and the daemon holds no closure of that scope** (in memory,
which in `ROrder = "every"` is the file too): the sends under a closure the
daemon has not recorded again. `underLife` is the same per lifetime. K is
the least bound that holds (`findk.sh`: K holds, K-1 breaks). R1 to R5 with
the mend of section 10; Retry-After 1 or 2; no answer lost but to a crash.
"Honest" (`HeadHonest`, `HonestRA`): a HEAD in a restriction is answered
429 (or the block) like a GET, and a 429 or block to a send in a restriction
carries a Retry-After no shorter than what is left of it. Not honest: a HEAD
in a restriction may be answered anything (N24 is silent), and a Retry-After
is any of the two.

| Config | Lanes, crashes, server | K (unrecorded) | K counting every send under the ghost (rung lag too; `traces/superseded/`) |
| --- | --- | --- | --- |
| `rev_costH1_K*` | 1, 1, honest | **1** | 2 |
| `rev_costH2_K*` | 1, 2, honest | **3** | 3 |
| `rev_costH2L_K*` | 2, 1, honest | **4** (40,898,659 states for K = 4) | at least 6 |
| `rev_cost1_K*` | 1, 1, not honest | **3** | 3 |
| `rev_cost2_K*` | 1, 2, not honest | **4** | 5 |
| `rev_cost2L_K*` | 2, 1, not honest | at least 6 (K5 breaks; K6 did not finish in ten minutes) | |
| `rev_cost1hold_K*` | 1, 1, not honest, the hold | **1** | 2 |
| `rev_cost2hold_K*` | 1, 2, not honest, the hold | **1** | 3 |

In plain terms, with an honest server:

- **Per crash, per unread answer.** A crash leaves at most one unread answer
  per lane (one send in flight per lane; and the answers read but not yet
  written). Each unread answer that closed a scope costs the sends that go
  before one of them is answered: on a lane, one (the next send there is
  answered 429 and the daemon records it again: `rev_costH1`, K = 1); for a
  block, one on every lane with work, as they go together
  (`rev_costH2L_K3.trace`: A's block read and not written, B's HEAD at the
  server, a crash; after the start both lanes' HEADs go under the block,
  then B's HEAD from before the crash, still at the server, is answered
  with a block after the next trial has ended the daemon's closure, and B's
  HEAD and A's GET go under that one: 4).
- **It is not per job.** The count is sends, of any job and of HEADs.
- **Across crashes it adds.** A crash during the send that would have
  recorded the closure again leaves the closure unrecorded and adds its own
  unread answer: one lane, two crashes, 3 (`rev_costH2_K2.trace`).
- **Not honest** (a HEAD in a restriction may get a 204 or a block), each HEAD
  that fails to teach the closure is one more: one lane, one crash, 3
  (`rev_cost1_K2.trace`: the HEAD under A's lost 429 is blocked, the
  every-lane trial is a 2xx, then the GET).

*[superseded: section 17, B. With the brief's crash rule (a crash is an
answer of nothing, the run on disk, marks) the loop is bounded by the run
and the ladder, not by restarts.]*

**A crash loop.** Nothing in R1 to R5 bounds the count across crashes: a
daemon that crashes after each send's answer is read and before it is
written sends one request per lane per lifetime into the same closure, for
as long as it is restarted. What bounds it is the number of restarts (C3: a
daemon starts when a client asks, so a crash loop is a client that keeps
asking). The hold changes the shape: every lifetime after a crash waits the
first length before its first send, so the loop sends at most one request
per lane per first length; under the "unrecorded" count it is 1 for one or
two crashes (`rev_cost1hold`, `rev_cost2hold`), because the hold is a record;
counting every send under the ghost it still grows, 2 then 3. Three crashes
were not checked.

**Without the hold**, the unrecorded count is small but grows with crashes
(1, then 3, on one lane, honest server) and with lanes for a block (4 on two
lanes, one crash). **With the hold**, the count of sends a closure the daemon
holds no record of is 1 within these bounds, and the loop is paced by the
hold. Whether the hold is worth its cost (every lane waits a first length
after every unclean start, including one after hours down) is the owner's
call; this is the price list.

### NoSecondTrial at the server, separately

R2 achieves `PRec`'s half ("no second trial while one is recorded
outstanding": `rev_prec_crash` holds). It does not by itself achieve the
ghost's `NoSecondTrial`:

- with an unread answer to a request that was not a trial, the daemon's
  trials and the server's are counted from different starts
  (`rev_second_crash`: a block read, a crash before its write, then two
  HEADs at once, one of them the ghost's trial);
- with the server deciding after the deadline (`rev_second_slow`);
- with the mend of section 10, `GNoSecondTrialK` holds for one crash
  (`rev_known_crash`): R2 mended is what a rule can do. With the server
  deciding after the deadline it does not (`rev_known_deadline`, R-F3).

## 12. Part D: question 4 under R1

`WireR1 == wire[j] <= 1 + c26[j]` (no crash term), `C26Bound`,
`BlockedNeverSentAgain`, `SentOnlyRunning`, `TerminalStays`;
`FailedPerCrash == failedAtStart <= Cardinality(Lanes)` (jobs failed at a
start). Counters saturate at 7, above every bound checked (A1).

| Config | Reading | Result | States |
| --- | --- | --- | --- |
| `rev_base` | no crash | all hold | 2,200,527 |
| `rev_q4_crash2` | one lane, one job, two crashes, every kind, a 429 retry | all hold, `TerminalStays` too | 709,175 |
| `rev_q4_crash` | two lanes, one crash | not finished in ten minutes (25,580,815 states, no violation) | |
| `rev_q4_crash_small` | two lanes, one crash, one Retry-After length, the cap at the second rung | all hold, `TerminalStays` too | 11,714,408 |
| `rev_q4_crash_noR1` | the as-now restore, one crash | `BlockedNeverSentAgain` **violated**, `traces/rev_q4_crash_noR1.trace`: j1's GET at the server, a crash, j1 restored waiting and sent again after the server blocked its first send (round 1's F2, reproduced in `Rev.tla`) | |
| `rev_q4_crash_failed1` | at most one job failed per crash | **violated**, `traces/rev_q4_crash_failed1.trace`: one running job per lane, both fail | |
| `rev_q4_failed_j3` | two jobs on A, one on B: at most one failed per lane | **violated**, `traces/rev_q4_failed_j3.trace`: j1 answered 2xx, its "done" not yet written; A's next job j3 sent; B's j2 sent; a crash: all three fail, j1 among them though GGG served it | |

So under R1, within these bounds: a job reaches the wire at most once plus
C26's re-sends, whatever the crashes (round 1's crash term is gone); C26's
count and "never sent again after a block" hold across crashes, because the
row that could have been replayed is failed instead (one lane, two crashes:
`rev_q4_crash2`; two lanes: see `rev_q4_crash_small` below).

The cost is not "at most one per lane". A crash fails every row still
written running: the job on the wire on each lane, **and every job whose
answer was read but whose outcome row was not yet written**, since nothing
in R1 to R5 orders a job's outcome row before its lane's next send
(`rev_q4_failed_j3`: three failed on two lanes, one of them a GET GGG had
answered 2xx). Mend, if wanted: a lane's next send waits for the previous
job's outcome row (the row is one SQLite write, well inside the 200 ms
spacing, so the cost is small); then a crash fails at most one job per
lane. Not checked with that mend.

## 13. Join (R4, the headerless 503) and the findings against the revised design

| Config | Reading | Result |
| --- | --- | --- |
| `join_single_flagged_restart` (round 1) | one flagged route, lane-keyed, a restart | violated (F4) |
| `r2_join_R4_flagged_restart` | the same with R4 | holds (361 states) |
| `r2_join_R4_two_head` | two routes with a HEAD, R4, two crashes, server unconstrained | holds (5,908 states) |
| `r2_join_R4_two_flagged` | two flagged routes of one policy, R4 | **violated**, `traces/r2_join_R4_two_flagged.trace`: R1's 429 names P; R2 has never been on P's lane, so no closure names it; its GET goes under P's closure. F5 unchanged: R4 keeps what was learned, not what was not |
| `r2_join_headerless` | headerless answers allowed, R4, no crash | **violated**, `traces/r2_join_headerless.trace`: the attacker's sequence |
| `r2_join_headerless_honest` | the same, server honest | **violated** (a headerless 503 is allowed in a restriction) |

### Findings against the revised design, most serious first

**R-F1. R2 as worded does not hold the closure its trial's lost answer
makes.** (`rev_known_crash_narrow`, `_wide1`, `_wide2`, `_nopad`, `_clamp`.)
The outstanding trial's answer can close a scope other than the trial's (a
lane's trial blocked: every lane; the every-lane trial answered with its
lane's 429), and the server may decide it after the start. Mended and
checked (one crash, `rev_known_crash` holds, 24,223,453 states): a start
that finds a trial outstanding closes every scope over the trial's lane
(the trial's own at its next rung, the others for their longest first
length), each dated one deadline after the start, and R5's clamp is the
cap plus that deadline. The hold does not substitute
(`rev_known_crash_hold_asworded`). Likelihood: a crash while a trial is on
the wire (up to 60 s), and the trial answered by a block. Rare; the block is
the answer the project fears most.

**R-F2. The writes R2 and R3 order must be durable before the send they
precede.** (`rev_known_stale`: a closure written, the write lost to the
crash, the next lifetime's HEAD under it.) The design says "the file
records" and "the closure file is written before"; a write that a power
loss can undo (no fsync of the file and of its directory after the rename)
orders nothing. State it in R2 and R3. Likelihood: a power loss or kernel
crash, not a process crash.

**R-F3. A trial answered "none" at the deadline may still be blocked at the
server.** (`rev_known_deadline`, no crash, the server deciding after the
daemon stopped waiting.) Rule 4 closes the trial's scope again at its rung;
the late block covers every lane. The same mend as R-F1 would apply to a
trial that times out. Likelihood: low; whether GGG or Cloudflare decides a
request after 60 s is not in the record.

**R-F4. A forward clock jump while the daemon is down ends closures
early.** (`rev_known_jumpF`.) R5 guards a backward jump (an end past the cap
reads as the cap) but not a forward one: wall-clock ends cannot tell a jump
from real downtime. No cheap mend; state it as an accepted exception.

**R-F5. A crash still costs sends under closures the daemon never recorded
(section 11).** Not a fault of R1 to R5: an unread answer cannot be honoured
by a rule. Honest server: about one send per lane per unread answer, more for
a block (every lane), and it adds across crashes; a crash loop is bounded
only by restarts.

**R-F6. R3 as worded fails P-rec, in the safe direction only.**
(`rev_closingonly`.) Only a closing change is written before later sends; an
ending change is not, so the file can say "closed" while memory has opened
and sent. Against the ghost R3 as worded holds (`rev_known_closing`). Either
loosen P-rec (the file may be stricter than memory) or write every closure
change first (`ROrder = "every"`, checked).

**R-F7. A long Retry-After on a lost trial answer.**
(`rev_known_crash_longRA`.) R2's "next rung" is short when the answer's
Retry-After exceeds twice the rung: one early trial, under the design's
ladder, not under GGG's restriction if the next answer is honest.

**R-F8. R4 does not cover a route not yet learned, and a headerless 503
opens a route without teaching it.** (Section 13's table; F5 stands.)

**R-F9. A crash fails jobs GGG already served, more than one per lane.**
(`rev_q4_failed_j3`, section 12.) Under R1 a row found running fails; a job
whose 2xx was read but whose "done" row was not yet written is such a row,
and its lane may already have sent its next job. A user's cost, not GGG's:
ranked here by that, though more likely than R-F1 to R-F4 (it needs only a
crash after an answer). Mend: a lane's next send waits on the previous
job's outcome row.

*[superseded in part: section 17, D. The brief took this mend; round 3
checks it (at most one job failed a lane a crash) and finds no wedge.]*

### What part B's rules are not needed for, and what is

R1 is needed for Q4 (`rev_q4_crash_noR1`). R2 is needed
(`rev_known_crash_noR2`) and not enough as worded (R-F1). R3's one ordering
point is built into the model (`PickSend` is one step; round 1's
`ev3_nocheck` is the counterexample without it); R3's "file before row" was not
removed alone (`WriteJob` always waits on the file). R4 is needed for a known
flagged route (F4) and holds it. R5's clamp is needed for a backward jump; a
forward jump is R-F4. The hold is not needed by P-rec (`rev_prec_crash`
holds without it) and lowers P-cost (section 11); the owner has ruled it out.

## 14. Round 2: what I did not check, and what I would restate

Not checked: three crashes; two lanes with two crashes (`rev_cost*` two-lane
runs are one crash); the dishonest two-lane cost past K = 6 (`rev_cost2L_K6`
did not finish); the mended R2 with a lost answer *and* a crash together;
`rev_known_jumpB` to the end (no violation in 42 M states); liveness of the
revised design (no `Served` run on `Rev.tla`) and A5's restated liveness
with a crash (not finished); runs' closures in `Rev.tla` (no `RunLen`; R1 to
R5 do not touch them); cancels, parents, fault-marked jobs, tokens; the
attacker's crash cuts "during restore" (the start is one step here) and "a
write that fails" (writes always succeed here); a foreign client; counts.

What I would loosen or restate:

- `PRec`: "no send while a closure stands in memory, and none while the file
  holds one *the daemon has not since ended by an answer it read*", so R3 as
  worded meets it (R-F6); or keep `PRec` and adopt `ROrder = "every"`.
- `NoSecondTrial` at the server: not a property a rule can hold against
  unread answers; ask for `GNoSecondTrialK` (counted until something
  unknowable happens), which the mended R2 meets for one crash.
- P-cost: state it per unread answer, not per crash: "with an honest server,
  each closing answer the daemon never read costs, on each lane it closes,
  the sends that go before one of them is answered and read: one per lane,
  unless a crash takes that answer too". It matches every count in section
  11 (`rev_costH2_K2.trace`: the re-learning HEAD's own answer lost to the
  second crash); the numbers are the evidence, the sentence my reading.
- Liveness: "finitely many blocks, and each lane's server in time answers
  2xx" (A5), not a global budget.

---

# Round 3

The brief at `fb71c8a02` (`roadmap/briefs/lanes-design.md`), its new crash
rule: rule 4's file paragraph and the table's third row, rule 5's second
paragraph, rule 2's mark. Read with `audits/lanes-2026-12/README.md` at the
same commit. Questions A to G are the coordinator's. Same limits, run under
the memory cap: one TLC at a time, `-Xmx3g`, four workers, metadir on disk
(`/var/tmp/lanes-0-tlc/<name>`, deleted after each run).

## 15. Files and the model

*[N3 and N4 as read here are superseded by section 20: the coordinator's
restated rule, one record a lane of its send out.]*

| File | What |
| --- | --- |
| `R3.tla`, `MCR3.tla` | the brief's rules with the crash rule; `MCR3.tla` holds the constant functions |
| `gen3.py` | writes `cfg/r3_*.cfg`; its table is the list of round-3 checks |
| `run3.sh`, `findk3.sh` | run `MCR3.tla` checks one at a time; the least K that holds |
| `briefr3.py` | prints an `R3.tla` trace one line per step (marks print as `lane:HEAD{scopes}` or `lane:trial{scopes}`, `(sent)` once the send started) |
| `traces/r3_*.trace` | round 3's violations |

The waits in `run3.sh`, `runr.sh`, `run.sh` and `runj.sh` now match only a
`java` process (`ps -eo comm=,args=`): a pattern on the command line also
matched the shell that had launched the script, which never ends.

`R3.tla` keeps `Rev.tla`'s time (a tick is a deadline, about 60 s; a request
may fly across a tick), its ghost, one send in flight per lane, R1, R3 in
the "every" order (`WriteFile` must run before any send and any outcome row
after a change), the check, the running write and the send start as one
step, and R5's clamp. It drops clock jumps, the stale file, the hold and
round 2's mend of R2 (not taken by the brief). New:

| Brief | In `R3.tla` |
| --- | --- |
| N1, the table's third row | `RunLen` answers in a row of kind `f` (a 5xx, or a 4xx of GGG's but 401 and 429) or `none` (no answer) close the lane (kind `r`, first length `RunRA` = one tick: no Retry-After, 60 s). A 2xx or a 429 resets the run; a block leaves it (the brief names no rule for it); a 401 is not modelled. A HEAD's answers join the run (`HeadJoinsRun`; the brief's crash rule counts a HEAD's mark, so I read its live answers as joining too). The trial of a run's closure: a 2xx ends it, `f` climbs it, anything else re-closes it at its rung |
| N2 | `run` (memory) and `drun` (the file), written with the closures and the marks by `WriteFile` |
| N3 | `Mark(l)`: before a lane's trial or opening HEAD starts, the file holds a mark (`dmk[l]`) naming the HEAD and the scopes whose trial it is. A mark is written only when the send could start ("about to start"); a scope's trial has one mark at a time across lanes. `HeadMark = FALSE` marks only trials |
| N4 | `Restart`: each row found running fails; each running row and each mark is one no-answer on its lane's run (`DoubleCount = TRUE`, as worded: a marked GET trial is two; `FALSE`, one); a run that reaches `RunLen` closes the lane; a marked scope whose closure has ended stands again at its rung (`SameRung`) or the next, its length from the start; the file is written whole |
| N5 | `Ladder`: a trial answered `none` closes again at its rung |
| R-F9's mend | `WaitRow`: no mark and no send on a lane while one of its outcome rows is owed |

Bounds for every run below unless named: two lanes `A`, `B` (or one, `A`),
one job a lane (`J2A`: two on `A`; `J3`: two on `A`, one on `B`), Retry-After
1 or 2 ticks, cap 3, deadline 1, the server deciding a dead daemon's request
within a tick, `RunLen = 2` for the brief's five, `MaxRetry` 0 (1 in the job
checks). The ghost is kept only where read (`Ghost`). Counters saturate at 7.

New properties:

| Property | Meaning |
| --- | --- |
| `PRec` | round 2's: no send while a closure over it stands in memory or the file, and no trial of a scope while another lane's mark in the file names that scope |
| `LoopBound` | B: `cons[l]` counts sends started on lane `l` since an answer outside the run (a 2xx, a 429, a block) last *reached the file*; once `cons[l] >= RunLen`, no send starts on `l` in the same tick as the last one. In words: after `RunLen` sends in a row with no answer read but failures, at most one send a tick (a first length) on that lane, whatever the crashes |
| `FailedPerLane` | D: no start finds more than one row running on a lane (each fails) |
| `CostTotal(K)` | C: as section 11, sends under a ghost closure the daemon has no record of; with `CountAny`, every send under a ghost closure (the rung's lag included) |
| `Served` | F: every job's row ends terminal |

## 16. Round 3 results

Every run: `run3.sh`, `-Xmx3g`, four workers, at most 590 s. "Holds" is an
exhaustive search of the bounds named; "timeout" is a search cut at ten
minutes with no violation found.

| Config | Bounds (beyond section 15's) | Result | Distinct states |
| --- | --- | --- | --- |
| `r3_prec_c1` | two lanes, one crash | `PRec` holds | 26,965,016 |
| `r3_prec_c2_one` | one lane, two crashes | `PRec` holds | 31,622 |
| `r3_prec_c2_small` | two lanes, two crashes, Retry-After 1, cap 2 | `PRec` holds | 19,759,184 |
| `r3_prec_c0` | two lanes, no crash, ghost kept | timeout (11,256,010); subsumed by `r3_prec_c1` (a crash may not happen) | |
| `r3_mut_prec` | mutation `MCR3m`: a send reads only its lane's closure | `PRec` **violated** at once (B's HEAD under A's block): `PRec` is not vacuous | |
| `r3_w_runclose` | witness | a run closure is reached (two failures, `r` closure) | |
| `r3_w_loop` | witness | `RunLen` sends with no reset are reached | |
| `r3_loop_c1` .. `_c4` | one lane, only failures and no answers, 1 to 4 crashes | `LoopBound` holds | 229; 942; 2,375; 4,381 |
| `r3_loop_c3_jobs2` | two jobs on one lane, 3 crashes | holds | 6,309 |
| `r3_loop_c3_all` | one lane, every kind of answer, 3 crashes | holds | 61,710 |
| `r3_loop_c3_two` | two lanes, failures, 3 crashes | holds | 875,985 |
| `r3_loop_next_c3` | next rung instead of same, 3 crashes | holds | 2,436 |
| `r3_single_count_loop_c3` | a marked GET trial counted once, 3 crashes, every kind | holds | 62,106 |
| `r3_noreclose_loop_c3`, `_q` | N4's re-close removed | `LoopBound` **violated**, `traces/r3_noreclose_loop_c3_q.trace` | |
| `r3_nomark_loop_c2`, `_c3` | the HEAD's mark removed (trials still marked) | `LoopBound` **violated**, `traces/r3_nomark_loop_c2.trace` | |
| `r3_w_cleanmark_one` | one lane: a mark left at a clean exit | not reached | 1,811 |
| `r3_w_cleanmark` | two lanes: the same | **reached**, `traces/r3_w_cleanmark.trace` | |
| `r3_cost_{same,next}_*` | P-cost, honest server, `findk3.sh` | section 17, C | |
| `r3_any_{same,next}_*` | every send under a ghost closure | section 17, C | |
| `r3_q4_c2_one` | one lane, two jobs, two crashes, a re-send | `FailedPerLane`, `WireR1`, `C26Bound`, `BlockedNeverSentAgain`, `SentOnlyRunning`, `TerminalStays` hold | 944,374 |
| `r3_q4_c1_small` | two lanes (`J3`), one crash, no block, Retry-After 1, cap 2 | all hold | 10,011,298 |
| `r3_q4_c1` | two lanes (`J3`), one crash, every kind | timeout, none violated (35,033,054) | |
| `r3_q4_c1_nowait` | R-F9's mend removed | `FailedPerLane` **violated**, `traces/r3_q4_c1_nowait.trace` | |
| `r3_live_one` | one lane, two crashes, at most 3 answers but 2xx | `Served` holds | 20,243 |
| `r3_live_jobs2` | two jobs on one lane, two crashes, at most 3 answers but 2xx | `Served` holds | 14,848 |
| `r3_live_two` | two lanes, one crash, at most 2 answers but 2xx | `Served` holds | 304,052 |
| `r3_live_unbounded` | no 2xx promised | violated, as it must be (blocks and no answers forever) | |

## 17. Round 3, per question

**A. P-rec.** Holds with N1 to N5 and R-F9's mend: two lanes and one crash
(27.0M states), one lane and two crashes, two lanes and two crashes on a
smaller ladder (19.8M). Not vacuous (`r3_mut_prec`). Strength: exhaustive at
these bounds; the two-lane, two-crash run has one Retry-After length and a
cap of two first lengths.

**B. The crash loop.** Property `LoopBound`: once a lane has started
`RunLen` sends since an answer outside the run (a 2xx, a 429, a block) last
*reached the file*, no second send starts on it within one tick (the first
length, 60 s), whatever the crashes. Holds for one lane with 1 to 4 crashes
(only failures and no answers), 3 crashes with every kind of answer
(a 2xx read and then lost to a crash counts as no reset), two jobs, and two
lanes. The three placements all occur in the checked traces:

- after the answer is read, before the file is written:
  `traces/r3_noreclose_loop_c3_q.trace` steps 3 to 6 (a 429 read and lost;
  the mark still in the file counts it) and, with the HEAD's mark removed,
  `traces/r3_nomark_loop_c2.trace` steps 3 to 5 (nothing counts it);
- after the mark, before the send (a phantom: counted, never sent): the
  first trace, steps 7 to 9 (the run reaches 2 and closes the lane);
- with the send on the wire: the first trace, steps 12 to 14.

Both parts of N4 are load-bearing: without the re-close, a crash during the
trial of an ended closure lets the next lifetime send the trial again at
once, so the loop is bounded by restarts until the run fills again
(`r3_noreclose_loop_c3_q`, steps 12 to 16: the trial, a crash, the trial again in the same tick). Without the HEAD's mark, E below.

Not covered: `RunLen` is 2, not five (the argument does not depend on the
number); the bound is "one send a first length", not the climbing rung (the
rung stays when the trial meets no answer, N5, so one a minute is the bound
for a dead network or a crash per send, as the brief says); clock jumps; a
crash inside the write of the file itself (writes are atomic here, R-F2's
durability assumed); the token refresh before a send (rule 6) is not a send
in the model.

**C. Same rung or next.** P-cost K, honest server (least K that holds):

| Count | 1 lane, 1 crash | 1 lane, 2 crashes | 2 lanes, 1 crash |
| --- | --- | --- | --- |
| unrecorded (section 11's), same rung | 1 | 2 | at least 4 (K3 violated, K4 timeout) |
| unrecorded, next rung | 1 | 2 | not run (the same size) |
| every send under a ghost closure, same | 3 | 4 | not run |
| every send under a ghost closure, next | 3 | 4 | not run |

`LoopBound` holds for both. At these bounds "next" buys nothing measurable.
In words, what "same" loses: when a crash eats a trial's answer and that
answer was the one that climbs (the same 429, block or failure again), the
next trial comes one rung early, after the rung's length instead of twice
it; an honest server answers that early trial with the same restriction and
its Retry-After, so it costs one send a crash-during-a-trial. What "next"
loses: when the eaten answer was the 2xx (the likeliest answer to a trial
after a restriction ends) or no answer (N5 keeps the rung for that), "next"
waits a rung longer than the server asks. "Same" is also the rule a reader
already holds: a crash is no answer, and no answer keeps the rung. Caveat:
the model's ladder is short (first lengths 1 or 2, cap 3), so same and next
often meet at the cap; a longer ladder could separate them by at most one
send a crash.

The 1-lane, 2-crash unrecorded trace (`r3_cost_same_1L2C_K1`): the HEAD's
block is read and the daemon crashes before the file holds it; the next
lifetime's HEAD goes under the block it never recorded (1), crashes on the
wire, and its run closure's trial goes under it too (2). Each crash that
eats a block costs one send; no rule can know an answer never read. The
2-lane count (at least 4, `r3_cost_same_2L1C_K3`) is R-F1's shape plus a
dead lifetime's request answered after the next lifetime ended the block.

**D. FailedPerLane with the mend.** At most one job failed a lane a crash:
holds for one lane, two crashes (944k states) and two lanes, one crash on a
smaller ladder (10.0M); the full two-lane run timed out at 35.0M states with
none violated. Without the mend it breaks (`r3_q4_c1_nowait`: j1's 2xx read,
its done row unwritten, j3 sent, a crash: two rows running on A). No wedge:
`Served` holds with two jobs on one lane and two crashes; a crash drops the
owed rows from memory and the start fails the rows still running, so no
lane waits on a row that cannot come. Not covered: an outcome row whose
write fails without a crash (a full disk): the lane then waits for good,
which is the safe side, and the brief does not say what the daemon does.

**E. The HEAD's mark.** With it, a HEAD whose answer breaks the daemon every
time is bounded as in B (`r3_loop_c3_all`: the HEAD's answer read and lost
to a crash counts by its mark). Without it (`r3_nomark_loop_c2`): the HEAD's
failure is read, the daemon crashes before the file, nothing on disk says a
HEAD went, the next lifetime sends the HEAD again at once. A HEAD that
breaks the daemon is then sent once a lifetime, bounded only by restarts,
which is the loop the crash rule exists to stop. The mark is needed.

**F. Liveness.** `Served` holds (one lane, two crashes, three answers but
2xx; two jobs on one lane; two lanes, one crash, two such answers), under
A5 restated: finitely many crashes and finitely many answers other than a
2xx, with every request answered or timed out within a deadline. With no
2xx promised it fails, as it must. Phantom counts alone cannot keep a lane
closed for good: a phantom needs a start (one count a mark a start), and
starts are finite when crashes are finite and a clean exit needs a closure
at the cap, which needs answers other than a 2xx. A crash between a mark
and its send, repeated forever, keeps the lane closed forever with nothing
sent: that is B's bound working, not a fault.

**G. The rule itself.** Section 18.

## 18. Round 3 findings, most serious first

**R3-F1. A mark outlives a send that never started, and the next start
counts it.** *[Answered by the restated rule; unreachable there, section 20.]* (`traces/r3_w_cleanmark.trace`.) The file holds B's HEAD mark,
"about to start"; A's block closes every lane before B starts; the daemon
exits cleanly at the cap with B's mark still in the file; the next start
counts it as a no-answer on B. A trial's stale mark also re-closes its
closure at its rung for nothing sent, an hour at the cap. GGG loses
nothing; a user loses a count, or an hour on an every-lane trial.
Likelihood: needs two lanes and a block between one lane's mark and its
send; rare, and harmless to the relationship. Simplest mend, and a rule
fewer: the mark is written in the step that starts its send (the step that
already joins the check, the running row and the start), so a mark exists
only for a send that started or a crash inside that step.

**R3-F2. "It and each mark" counts a GET trial twice.** *[Answered by the restated rule, section 20.]* A GET trial has a
running row and a mark; N4 as worded makes them two no-answers for one
send. The loop bound holds either way (`r3_single_count_loop_c3`); the run
fills one count early on every crash during a GET trial. Likelihood: every
such crash; cost: availability only. Restate: "each send found unanswered,
a running row or a HEAD's mark, is one no-answer". Better still (fewer
things to hold): the HEAD gets a row like a job's, and a row says whether
its send is a trial; then N3 and N4 are one sentence about rows, and the
mark goes as a separate thing (R3-F1 goes with it).

**R3-F3. What resets the run is not fully named.** The table says five in
a row of three kinds; the coordinator's reading resets on a 2xx, a 429 and
a 401. The brief does not say whether a block breaks the row (the model
leaves the run as it is), nor that a HEAD's live answers join the run (the
crash rule counts a HEAD's mark; the model counts its answers too). And for
a run's closure, rule 4's "the same answer" that climbs is unnamed: a 5xx
for a run of 5xx, any of the five kinds, or none (the decision says no
answer keeps the rung; the model climbs on a failure and keeps the rung on
no answer). Likelihood: a builder's question on day one. State: "any
answer of GGG's own outside the three kinds resets the run; a trial of a
run's closure climbs on a 5xx or a GGG 4xx and keeps its rung on no
answer".

**R3-F4. R-F1's shape remains.** A lane's send whose block is read (or
decided) but never written costs one send under the block a crash; with two
lanes the other lane's HEAD or GET goes under it (`r3_cost_same_2L1C_K3`).
The brief neither mends nor names it among its costs. Likelihood: a crash in
the window between reading a block and syncing the file; rare. Name it.

Nothing in N1 to N5 was found unnecessary: removing the re-close or the
HEAD's mark breaks B; removing R-F9's mend breaks D; N2 (the run on disk)
is what makes a crash between answer and write count at all.

## 19. Round 3: what I did not check, and what I would restate

Not checked: `RunLen` 5; P-rec with two crashes on the full ladder; the
two-lane Q4 to the end (timeout at 35M); the two-lane next-rung cost; a 401
(not modelled), the token refresh, the spacing, the reports and windows of
rule 1; clock jumps and the stale file (rounds 1 and 2 only); clean
restarts' "the next lifetime sends the trial" at the cap; liveness with
more than two crashes or two lanes.

Restate: N3 and N4 as rows (R3-F1, R3-F2); the run's reset and the run
closure's climb in words (R3-F3); R-F1 named as a cost (R3-F4). Keep the
same rung.

## 20. Round 3b: the crash rule restated as one record of a lane's send out

The coordinator's restatement, replacing N3 and N4 (N1, N2, N5 and R-F9's
mend stand): the file holds each lane's send out (nothing, or one record:
HEAD or not, and which closures it is the trial of), written for **every**
send in the start step (check, record, running row, start); the answer's
one file write carries its closure and run changes and takes the record
out; at a start each record is one no-answer on its lane's run and
re-closes its trials at their rung, then the records are cleared; a row
found running fails and counts nothing. The run counts every send, the
HEAD's too; a 2xx or a 429 ends it, a block leaves it; a run closure's
trial ends on a 2xx, climbs on a 5xx or a GGG 4xx, keeps its rung otherwise
(as `R3.tla` already read it).

Model: `R3b.tla` (from `R3.tla`: the separate `Mark` step is gone;
`SendCommon` writes the record to memory and file in the start step;
`NoAns(l)` is the record alone; switch `FailRunning`), `MCR3b.tla`,
`gen3b.py`; run with `MOD=MCR3b ./run3.sh <name>`. In `briefr3.py`'s output
a plain GET's record prints as `trial{}` (no scopes).

| Config | Bounds | Result | Distinct states |
| --- | --- | --- | --- |
| `r3b_prec_c1` | two lanes, one crash | `PRec` holds | 24,034,885 |
| `r3b_prec_c2_one` | one lane, two crashes | `PRec` holds | 31,438 |
| `r3b_loop_c1` .. `_c4` | one lane, failures and no answers | `LoopBound` holds | 165; 541; 1,246; 2,292 |
| `r3b_loop_c3_all` | one lane, every kind, 3 crashes | holds | 56,383 |
| `r3b_loop_c3_two` | two lanes, 3 crashes | holds | 147,916 |
| `r3b_loop_c3_jobs2` | two jobs on one lane, 3 crashes | holds | 4,123 |
| `r3b_w_runclose`, `r3b_w_loop` | witnesses | reached | |
| `r3b_q4_c2_one` | as `r3_q4_c2_one` | `FailedPerLane`, `WireR1`, `C26Bound`, `BlockedNeverSentAgain`, `SentOnlyRunning`, `TerminalStays` hold | 987,903 |
| `r3b_q4_c1_small` | as `r3_q4_c1_small` | all hold | 6,339,195 |
| `r3b_live_one`, `_jobs2`, `_two` | as round 3 | `Served` holds | 16,505; 11,206; 187,088 |
| `r3b_w_cleanmark` | R3-F1's witness, two lanes, no crash | **unreachable** (holds) | 6,351,046 |
| `r3b_w_cleanmark_c1` | the same, one crash | **unreachable** | 24,034,885 |
| `r3b_w_lostrow` | a 2xx on file, the daemon down before its done row | reached, `traces/r3b_w_lostrow.trace` | |
| `r3b_nofail_loop_c3_all`, `_jobs2` | a row found running waits again instead of failing | `LoopBound` holds | 143,658; 5,532 |
| `r3b_nofail_prec_c2_one` | the same, one lane, two crashes | `PRec` holds | 68,543 |
| `r3b_nofail_prec_c1` | the same, two lanes, one crash | timeout, none violated (43,229,438) | |
| `r3b_nofail_q4` | the same | `WireR1` **violated**, `traces/r3b_nofail_q4.trace`: the job sent twice | |

Per item:

1. `PRec` holds (two lanes one crash; one lane two crashes).
2. `LoopBound` holds at every round-3 bound. The record alone now carries
   every count a crash makes; nothing else is counted.
3. `FailedPerLane` and the job properties hold at `r3_q4_c2_one`'s and
   `r3_q4_c1_small`'s bounds; `Served` holds at the three `r3_live_*` bounds.
4. R3-F1's witness is unreachable with two lanes, with no crash and with
   one: a record exists only for a send that started, and the answer's write
   takes it out before a clean exit (which needs every write done).
   *[Superseded in part by section 23: in `R3b.tla` the start step was one
   transition, so no crash fell inside it. With the step split, a record can
   exist for a send that never reached the wire, after a crash inside the
   step; at a clean exit it is still unreachable.]*
5. The crash between the answer's file write and the job's outcome row is
   reached (`r3b_w_lostrow`); no property breaks there (every check above
   lets a crash fall anywhere). *[Section 23: anywhere but inside the start step, which
   `R3b.tla` made one transition; split there, nothing breaks either.]* Its cost is the coordinator's reading: the
   job fails though GGG answered it and the closures recorded the answer;
   it is never sent again; at most one a lane a crash (the mend). No cost to
   GGG. One more user cost to name: a 429 recorded so, whose row would have
   gone back to waiting for its re-send (C26), fails instead.
6. "A row found running fails" is not needed for `PRec` or `LoopBound`
   (with it replaced by "waits again", both hold at the bounds that
   finished; the two-lane `PRec` timed out unviolated). It is needed for the
   job's own guarantees: without it a job is sent twice (`WireR1` broken),
   which is R1's "never sent again". Also now unnecessary: the "about to
   start" mark and its separate write, the HEAD's special case (every send
   has a record), the double count (R3-F2), and `RowsOn` in any count.
   R-F9's mend is still needed for `FailedPerLane` (round 3,
   `r3_q4_c1_nowait`); not re-run here.

Not checked in 3b: the P-cost tables (not asked; section 21 has the
one-lane counts beside 3c's), the full two-lane Q4, a run of five.

## 21. Round 3c: the "trial only" variant

The coordinator's smaller variant: the file holds the closures and nothing
else, each closure saying whether its trial is out (set in the start step,
cleared by the write of the trial's answer); the run is in memory only and
a crash or any restart forgets it; no record for a plain send or a HEAD; at
a start a running row fails, a closure whose trial was out stands again at
its rung, nothing is counted. N1, N5, R-F9's mend and the write order stand.

Model: `R3c.tla` (from `R3b.tla`: the record is written only for a send
with trials; `NoAns` is 0; the run starts at 0 in every lifetime; a counter
`hd` of HEADs a lane a lifetime, property `HeadPerLife`), `MCR3c.tla`,
`gen3c.py`; `MOD=MCR3c ./run3.sh <name>`. Both `R3b.tla` and `R3c.tla` gain
`GGGOnly`: P-cost counted only under GGG's closures (a 429's, a block's),
not under a run's closure, which is the rule's own and not a restriction of
GGG's.

| Config | Bounds | Result | Distinct states |
| --- | --- | --- | --- |
| `r3c_prec_c1` | two lanes, one crash | `PRec` holds | 18,689,342 |
| `r3c_prec_c2_one` | one lane, two crashes | `PRec` holds | 19,812 |
| `r3c_q4_c2_one` | as round 3 | job properties and `FailedPerLane` hold | 875,423 |
| `r3c_q4_c1_small` | as round 3 | all hold | 7,216,335 |
| `r3c_live_one`, `_jobs2`, `_two` | as round 3 | `Served` holds | 17,294; 20,430; 195,502 |
| `r3c_loop_c1` .. `_c4`, `_c3_all` | as round 3 | `LoopBound` **violated**, `traces/r3c_loop_c1.trace` (9 steps) | |
| `r3c_head_life` | one lane, 3 crashes, no block | `HeadPerLife` holds: one HEAD a lane a lifetime | 10,013 |
| `r3c_head_life_two` | two lanes, 2 crashes, no block | holds | 1,482,052 |
| `r3c_w_head_block` | with blocks | violated, as it must be: a block leaves the route unopened, so its trial is a second HEAD (under the ladder) | |
| `r3c_w_cleanmark` | two lanes | unreachable | 1,016,287 |

P-cost, honest server, least K, one lane (round 3's `R3.tla` beside):

| Count | 1 crash | 2 crashes |
| --- | --- | --- |
| round 3 (N3/N4), every ghost closure the daemon has no record of | 1 | 2 |
| 3b, the same | 1 | 2 |
| 3c, the same | 3 | 5 |
| 3b, GGG's closures only | 1 | 2 |
| 3c, GGG's closures only | 1 | 3 |

Per item:

1. `PRec` holds (two lanes one crash; one lane two crashes).
2. `FailedPerLane`, the job properties and `Served` hold at round 3's
   bounds.
3. `LoopBound` fails. Shortest trace (`r3c_loop_c1`, 9 steps): the HEAD's
   5xx is read, a crash before the write, the next lifetime's HEAD at once,
   its 5xx, the job's GET in the same tick. What holds: a lane has one send
   in flight, so a lifetime that reads no answer starts at most one send a
   lane; reading only the HEAD's answer, the HEAD and one GET; a further GET
   needs the previous one's answer read and its row written (the mend).
   One HEAD a lane a lifetime (`HeadPerLife`, no block). Each GET started
   consumes its job (R1, `WireR1` holds): a crash with a GET out, or after
   its answer is read, fails that job. So a crash loop consumes a job a
   crash, except a crash with the opening HEAD out or its answer unwritten,
   and that loop is unbounded but for restarts: one HEAD a lane a lifetime,
   for as long as the daemon is restarted.
4. P-cost (above): 3 and 5 against 3b's 1 and 2; under GGG's closures only,
   1 and 3 against 1 and 2. `traces/r3c_gcost_1L2C_K2.trace`: a block is
   read, a crash before the write; the next HEAD under it (1); a crash with
   that HEAD on the wire, which no record notes; the third lifetime's HEAD at
   once (2); 3b's records would have closed the lane by its run instead.
5. Not named yet: **the run is forgotten at a clean restart too**, not only
   at a crash (`traces/r3c_cost_1L1C_K2.trace`, steps 14 to 34: no answers
   across two clean exits at the cap, each lifetime's run starting at 0,
   while the server's run reaches the closure). A daemon that lives for one
   command (C3: it exits when idle) never fills a run, so a dead network or
   a failing endpoint is asked once a lifetime, bounded by how often a user
   or an agent starts one, not by the ladder. The same holds for jobs: a
   client that resubmits each failed job feeds the crash loop a job a crash.
   Nothing else broke.

## 22. Side by side

- Both: `PRec`; at most one job failed a lane a crash; every job served
  under A5; a trial's closure re-closed at its rung after a crash; R3-F1
  unreachable.
- 3b (every send recorded, two file writes a send): a lane's sends with no
  answer are bounded by the ladder across crashes and restarts (five, then
  one a rung); P-cost 1 and 2.
- 3c (trial only): sends with no answer are bounded by the ladder within a
  lifetime only; across lifetimes, one HEAD a lane and a job a GET a
  lifetime, without end while the daemon is restarted; P-cost 3 and 5 (1
  and 3 under GGG's closures).

## 23. Round 3d: 3b's start step split in three

The outside review's finding: `R3b.tla` made the check, the file write of
the send out, the running row and the wire one transition, so no crash fell
between them. `R3d.tla` (from `R3b.tla`; `MCR3d.tla`, `gen3d.py`,
`MOD=MCR3d ./run3.sh`) splits it: `Admit` (the check, the trial flags, the
record written to the file; phase `filed`, a HEAD straight to `rowed`),
`Row` (the job's row running; `rowed`), `Wire` (the request leaves; the
ghost, the loop count and the wire count move here; `idle`). A crash may
fall after any of them (the phase is kept until the start, for the
witnesses). Admission is serialized: while any lane is between `Admit` and
`Wire`, no other admission and no tick; `Wire` waits for any file write
owed. Other lanes' answers are **not** read between (1) and (3) by default
(`Interleave = FALSE`): the daemon is read as holding one admission path
from the check to the start. `Interleave = TRUE` lets them in, to see what
that costs. The answer side was already two events (`WriteFile`, then
`WriteJob`, with a crash between: `r3d_w_lostrow` reached).

| Config | Bounds | Result | Distinct states |
| --- | --- | --- | --- |
| `r3d_prec_c1` | two lanes, one crash | `PRec` holds | 25,898,215 |
| `r3d_prec_c2_one` | one lane, two crashes | holds | 35,241 |
| `r3d_loop_c1` .. `_c4` | one lane | `LoopBound` holds | 354; 1,291; 2,934; 5,109 |
| `r3d_loop_c3_all`, `_jobs2`, `_two` | as 3b | hold | 63,346; 7,962; 666,598 |
| `r3d_q4_c2_one` | as 3b | `FailedPerLane`, `WireR1`, `C26Bound`, `BlockedNeverSentAgain`, `SentOnlyRunning`, `TerminalStays` hold | 1,290,840 |
| `r3d_q4_c1_small` | as 3b | all hold | 13,842,916 |
| `r3d_live_one`, `_jobs2`, `_two` | as 3b | `Served` holds | 22,526; 18,342; 267,829 |
| `r3d_w_recnowire` | (a) a record on file, the send never on the wire, a crash | reached | |
| `r3d_w_trialnowire` | (b) the same for a trial | reached, `traces/r3d_w_trialnowire.trace` | |
| `r3d_w_rownowire` | (c) a row running, the request never left, a crash | reached, `traces/r3d_w_rownowire.trace` | |
| `r3d_w_cleanmark` | a record at a clean exit, two lanes | unreachable | 6,636,338 |
| `r3d_il_prec_c0` | `Interleave = TRUE`, no crash | `PRec` **violated**, `traces/r3d_il_prec_c0.trace` | |

1. Every property that held in 3b holds with the step split.
2. (a), (b) and (c) are all reached. At the next start, (a) is one
   no-answer on its lane, (b) also stands its closure again at its rung, and
   (c) fails the job.
3. Restated: a record exists for a send that started, **or for one cut by a
   crash inside the start step**. R3-F1 is unreachable at a clean exit and
   reachable at a crash inside the step, which is (a). "At most one failed
   job a lane a crash" still holds with (c): the mend keeps one row a lane.
4. Nothing that held before breaks. If other lanes' answers are read
   between the check and the wire, `PRec` breaks with no crash (7 steps: B
   is admitted, A's block is read and written, B's HEAD goes under it). The
   rule needs "admission holds the closures from the check until the request
   leaves" (or a check again at the wire). The other order (row, then file)
   does not change this; for (a) and (c) it would swap which one a crash in
   the middle leaves (a row with no record: the job fails, nothing counted).
   Not modelled.
5. Costs. To GGG: nothing in (a), (b) or (c); nothing was sent. To a user:
   (a) a run one count early; (b) the closure again at its rung, an hour at
   the cap, for nothing sent; (c) a job failed that GGG never saw, never
   sent again; the user resubmits it.

## 24. Round 3e: the ruled form, 3c's file with 3d's split start

The owner ruled the "trial only" form (#507, `lanes-design.md`, ruling 11).
Section 21 checked it with the start step as one transition, the fault
section 23 mended for 3b alone. `R3e.tla` is `R3d.tla` (the start split into
`Admit`, `Row` and `Wire`, each a crash point; admission serialized) with
3c's four changes: the record is written only for a send that is a trial,
`NoAns` is 0, a start closes no lane by its run, and the run starts at 0 in
every lifetime. `MCR3e.tla`, `gen3e.py`; `MOD=MCR3e ./run3.sh <name>`. Not
carried over: 3c's counter of HEADs a lane a lifetime, and the P-cost counts,
which stand as section 21 gives them (the start step one transition).

| Config | Bounds | Result | Distinct states |
| --- | --- | --- | --- |
| `r3e_prec_c1` | two lanes, one crash | `PRec`, `NoPlainRec` hold | 5,306,646 |
| `r3e_prec_c2_one` | one lane, two crashes | hold | 20,865 |
| `r3e_q4_c2_one` | as 3d | `FailedPerLane`, `WireR1`, `C26Bound`, `BlockedNeverSentAgain`, `SentOnlyRunning`, `TerminalStays` hold | 1,085,851 |
| `r3e_q4_c1_small` | as 3d | all hold | 9,506,395 |
| `r3e_live_one`, `_jobs2`, `_two` | as 3d | `Served` holds | 18,415; 24,468; 223,472 |
| `r3e_loop_c1` | one lane, one crash | `LoopBound` **violated**, as 3c's, `traces/r3e_loop_c1.trace` | |
| `r3e_w_runclose` | no crash | reached: within a lifetime a run still closes its lane | |
| `r3e_w_trialnowire` | (b) a trial on file, never on the wire, a crash | reached, `traces/r3e_w_trialnowire.trace` | |
| `r3e_w_rownowire` | (c) a row running, the request never left, a crash | reached, `traces/r3e_w_rownowire.trace` | |
| `r3e_w_lostrow` | a 2xx read, the daemon down before its done row | reached | |
| `r3e_w_cleanmark` | a record at a clean exit, two lanes | unreachable | 1,070,049 |
| `r3e_il_prec_c0` | `Interleave = TRUE`, no crash | `PRec` **violated**, `traces/r3e_il_prec_c0.trace` | |

1. Every property that held in 3c holds with the step split, and
   `LoopBound` fails as it did there: the ladder bounds a lane's sends with
   no answer read within a lifetime only.
2. `NoPlainRec`: the file never holds a record for a send that is no trial.
   Section 23's (a), a record on file for a plain send that never left, does
   not exist in this form; (b) and (c) are reached and cost what section 23
   says. A crash inside a plain send's start before the row leaves nothing
   on disk, and the job is still waiting at the next start.
3. The guard of section 23 is needed here too: with other lanes' answers
   read between the check and the wire, `PRec` breaks with no crash.
4. The state counts are smaller than 3d's and 3c's. By the session's
   reading, not checked: the run and the plain records no longer cross a
   restart, and 3c carried the HEAD counter.
