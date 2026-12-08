# lanes-0, questions 2 to 4 (and the closure share of 5): the TLA+ model

The modeller's record for `roadmap/briefs/lanes-0.md`, checking
`roadmap/briefs/lanes-design.md` at main `3ad101ae`. Written before reading
`audits/lanes-2026-12/PREDICTIONS.md` (not read).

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
| `Cap` (ghost counters saturate at 4, 3 in liveness) | counts above the cap; every bound checked is below it |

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
| one send in flight per lane | `g_oneinflight_j3` (2 jobs on one lane) | **none within these bounds**: Q2 and Q4 hold, 6,011,505 states | `w_oneinflight` reached: a second request on the lane is in flight when the first's 429 opens the closure; its answer is ignored as not the trial's. The guard's work is counting (Q1) |
| (rule 5's order) check, write and send as one step | `ev3_nocheck` | see finding F3 | `w_recheck` reached |

Not mine: the 60 s wait of a lane no report reached, the one-second buffer,
the ladder's 60 s, the doubling, the spacing. The ticks here cannot see them.

## 5. Findings (most serious first)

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
    by nothing in questions 2 to 4 within these bounds.

## 7. What the model leaves out

Counts, reports' contents, spacing, the 60 s waits, the padding and the
buckets (questions 1 and 6); Retry-After's value (the first length is one
tick); the hour (the cap is the second or third rung); tokens and their
refresh beyond a 401 as an answer; accounts beyond one; priority (any
waiting job may be taken); a cancel of a running job; parents and children;
the fault marker (C134) and the brief's "fault in the opening step"; the send
ceiling; the journal; the live-run driver; #457's filing of the every-lane
closure. The join model has no rungs and no jobs.
