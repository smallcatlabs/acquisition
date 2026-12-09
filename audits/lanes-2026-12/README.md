# lanes-0 — the record

Step 0 (`roadmap/briefs/lanes-0.md`): the six questions' answers, each
beside what shows it, and what `roadmap/briefs/lanes-design.md` points
at: what each event costs under ruling 9, the guards shown needed,
each constant's reason, and what was restated as the work went. The
detail is in the instruments' own records:

- `tla/README.md`: questions 2 to 4 and the closures' share of 5, the
  checked model, three rounds; the brief's crash rule is sections 21
  and 24.
- `rust/README.md`: questions 1, 5 and 6, the search, and the replay
  of the owner's journals, four rounds.
- `attack/`: the outside read of the first model.
- `fit-check.txt`, `bucket-probe-2026-12-09.txt`: how GGG counts a
  hit (ground truth N62), from the journals and from a timed run.
- `PREDICTIONS.md`: the designer's, to stand beside what was found
  when the step closes.

## The six questions

Each answer is for the design as `lanes-design.md` now states it.
"None" means none within the bounds named, never a proof.

1. **Over, by how many.** By the daemon's own sends alone, never,
   against the server as measured (N62) and against one whose windows
   slide. Three events take a window one hit over, and each needs a
   new event of its kind to do it again: another client's hits not
   yet in a report; a route not yet known to share its counter; and
   a lifetime's first GET on a route with no HEAD, which cannot see
   the last lifetime's hits. Against a server that kept a hit longer
   than its period, which the run refutes, one hit over a window (two
   on the token's) before each 429.
   - Shown by `rust/run_r4.sh` (results in `rust/results/r4/`, each
     file's first line its command): every event sequence to depth 10
     to 12 on synthetic limits, one or two routes, up to two foreign
     hits, with the margin at nothing and at the brief's 100 ms; and
     50,000 random cases on the policies seen, at nothing.
   - The restart: `rust/README.md`, F4 (`rust/results/F4-restart.txt`).
   - The sequences that changed the rule: F1 (#504), F2 and F6 there.
2. **Closures.** No send starts under a closure the daemon has
   recorded, in memory or on disk, and no second trial starts beside
   one recorded, with a crash at any instant: two lanes and one
   crash; one lane and two crashes. A crash may fall between the
   file's write, the row's and the request's leaving. Against every
   answer the server gave, read or not, each bound is of its own
   model and count:
   - Sends that start under a closure of GGG's the daemon has no
     record of, over a whole run, the brief's crash rule (`R3c.tla`),
     one lane: one with one crash, three with two. Counting also the
     closures a run kept across a crash would have made: three and
     five. Two lanes are not checked on that model. On an earlier
     round (`R3.tla`, the mark), two lanes and one crash: more than
     three, and four ran out of time.
   - A file that cannot be read (`Lanes.tla`): one send a lane with
     waiting work, counted from that start to the first answer read.
     Each further start before an answer is read adds as many
     (`tla/traces/loss2_K2.trace`).
   - Shown by `MOD=MCR3e tla/run3.sh r3e_prec_c1 r3e_prec_c2_one`
     (5.3 million states for the first); the counts by
     `tla/findk3.sh` (`tla/README.md`, sections 17, C, and 21); the
     file by section 9, A2.
   - Breaking sequences, each a guard removed: `tla/traces/`.
3. **No wedge.** Every job is served, given finitely many crashes,
   finitely many answers other than a 2xx, and every request answered
   or cut at its deadline: one lane and two crashes, two jobs on one
   lane, two lanes and one crash. With no 2xx ever promised it fails,
   as it must.
   - Shown by `MOD=MCR3e tla/run3.sh r3e_live_one r3e_live_jobs2
     r3e_live_two`; the failing case `tla/run3.sh r3_live_unbounded`.
4. **Jobs.** A job never written running is never sent. A job's
   request reaches the wire once, and again only where C26 sends it
   again, whatever the crashes. A crash fails the job whose row was
   written running, at most one a lane, and it is never sent again:
   that job is the one thing lost, whether its request was out, was
   already answered or had not yet left.
   - Shown by `MOD=MCR3e tla/run3.sh r3e_q4_c2_one r3e_q4_c1_small`;
     the full two-lane run was cut at ten minutes and 35.0 million
     states with nothing violated, under round 3's wording alone.
   - Breaking sequences: `tla/traces/rev_q4_crash_noR1.trace` (the
     restore as it is on `main` sends a blocked job again),
     `r3_q4_c1_nowait.trace` and `r3b_nofail_q4.trace`.
5. **Which guards are needed.** The table below. Needed: one send
   unanswered a lane; the 60 s wait of a lane no report has reached;
   the single trial. Needed by no limit: the spacing. The one-second
   buffer went with the padding; what the pacing rule needs in its
   place is one millisecond, and it has 100. The ladder's 60 s and
   its doubling were not reached: the model's time is too coarse to
   tell them from their absence, and they are the owner's (ruling 2).
6. **Tightness.** `rust/README.md`, "Q6 with B and B2"
   (`rust/results/r4/q6-floor.txt`): 60 runs a cell, two hours each,
   one route, no other client.

   | Stash | First hour | Second hour |
   | --- | --- | --- |
   | the limiter on `main` (burst, then stall) | 300 | 300 |
   | the pacing rule ruled (ruling 10) | 360 | 330 |
   | the most any rule can, knowing GGG's grid and clock | 360 to 390 | 360 |

   The ruled rule's hours differ because whole bursts fall into whole
   hours: its cycle is 30 sends in 315.8 s, which is about 342 an
   hour, a figure worked from the cycle and not measured.

   The most is a safe schedule and a matching bound, proved for the
   model (`rust/README.md`, "(d), the upper bound"). Reaching it
   needs the grid's phase and a clock within 250 ms of GGG's, which
   the ruled rule does without. Even pacing reaches the bound in a
   sustained hour and loses part of the first window.

Not answered: question 1 for a restart under the ruled rule in the
exhaustive search (F4 was found under the padding and rests on what a
new lifetime cannot know, which the rule does not change); and what
`tla/README.md`, section 19, lists.

## The replay

`rust/README.md`, "Replay". 11,616 distinct requests of the owner's,
August to December 2026, from the Rust daemon, its spikes and the
C++ app's captures. Exact: a report counts its own request (10,154
pairs); a stash HEAD reports and is not counted (the data hold no
league HEAD, and N39 records one that was counted); one policy name
is one counter (19 reports); rule 1's count never under-counts (5,269
sends). Bounded:
when a hit left a window, by the bucket fit, then measured outright
by the timed run. Not reachable from the journals: a 429, a
restriction and `Retry-After`, none of which occurs in them. Another
client's hits: none is visible, which a report's total cannot rule
out.

## The predictions

`PREDICTIONS.md`, each word for word, beside what was found.

| Prediction | Found |
| --- | --- |
| P1. "Question 1 holds but for the two cases rule 1 names, a route joining a lane late and another client's hit, one hit over each." | Those two stand, one hit each. A third was found, a lifetime's first GET on a route with no HEAD. Two faults were found in the rule as written and mended: the padding's dating of its own hits (F1, #504) and a count that left out a send unanswered when the report's request started (F2). |
| P2. "The checker finds at least one sequence that changes a rule's wording, most likely in the trial after a restart." | Right, and there: a crash with a trial or any send out changed rules 4 and 5 three times over three rounds, ending in one rule for a crash. Elsewhere too: the check, the row and the send had to be one step (F3). |
| P3. "One send in flight per lane is needed for the order of reports and not for the count. The one-second buffer over the bucket is needed by nothing in the model. No question needs the spacing: what it bounds is outside the model." | Wrong on the first: it is needed for the count (`S0d,L0,S0,S0`), and it bounds what an unreadable file costs. Half right on the buffer: nothing needed a second, and a boundary instant needs a millisecond. Right on the spacing. |
| P4. "Burst-then-stall is within one bucket's padding of the most any rule can send, and even pacing is no faster under the adversarial reading, against N26's note." | True by the cycle and misleading by the rate: one bucket's padding on a 300 s window is a sixth of the hour, 300 against 360. Even pacing does reach the bound in a sustained hour, so N26's note stands there. The adversarial reading itself was refuted by measurement (N62). |

## The count

`count/COUNT.md`, by a session that did not write the design and was
told nothing of what was expected: each item named, today's at its
`file:line` in the daemon at fb71c8a0, the design's at its rule.

| Kind | Today | The design |
| --- | --- | --- |
| kinds of stop | 17 | 12 |
| places a job is parked | 5 | 1 |
| paths that need an undo | 17 | 9 |
| files and marks on disk | 10 | 8 |
| duties several paths must each keep | 13 | 4 |
| rules a reader must hold | 41 | 31 |

- **Where it falls most**: places, undos and duties. No person and no
  verb clears a stop, no halt is carried through six error types, and
  a job is running only once its send starts, where today it can be
  running for minutes in any of four places before GGG sees it.
- **Where it falls least**: the rules, by a quarter, and the new ones
  are denser.
- **Against the design**: the crash rule as counted writes the
  closures' file at every send's start and at every answer, where
  today's file is written on a rare event. That is two of the
  design's eight marks, the two widest of its four duties and its
  subtlest rule. The count is of the design before ruling 11, which
  answers this finding (the next section). By this session's reading
  and not the counter's, the ruled form takes a lane's run off the
  disk and leaves of the send out a closure's own flag, eight marks
  to seven, and the two duties fall on a trial alone.
- **What the brief left unsaid**, and where each is now said: a
  restriction a report shows (rule 4's table: it closes the lane
  whatever the status, so a 2xx that reports one keeps its body and
  its job is done, and a trial so answered closes its closure again;
  no model has an answer of two kinds, and step 1's tests pin it);
  the job waiting while its token is refreshed (rule 6); which file
  is written first (rule 4). Left to the steps' briefs: what a quote estimates from once the
  history of own hits is gone (the one function, run forward); the
  log's words for a closure and its end; which lane's send is an
  every-lane closure's trial (the first due); a route's own run when
  a report moves it to a shared lane (dropped; its closures stand,
  naming it); and the reset verb's removal outside the daemon.

Lines, second: `python3 -I ../../simpler-daemon-2026-12/lines.py
ranges fb71c8a02 sweep.tsv`, from `count/`. Of the daemon's 18,015
production lines, 1,753 exist only for what goes. That is a ceiling,
since some ranges need a smaller replacement. The counter's estimate
of what the design adds is 900 to 1,600, so the net is between
about 150 and 850 lines fewer: the concepts move further, and more
surely, than the lines.

## The crash rule's two forms

The count's finding against the design was the price of one property:
a lane's sends with no answer read stay bounded by the ladder across
crashes and restarts. Both forms were checked (`tla/README.md`,
sections 20 to 22), and the owner ruled the second (#507, ruling 11:
"yes, take the smaller form"). The brief holds it, and section 24
checks it with a crash inside a send's start.

| | Every send on file | A trial alone on file (the brief's) |
| --- | --- | --- |
| the file is written | at every send's start and every answer | on a rare event, as today |
| no send under a closure on record; one failed job a lane a crash; every job served | holds | holds |
| a lane's sends with no answer read, across crashes and restarts | five, then one a rung | one HEAD and one job's GET a lane a lifetime, for as long as something starts the daemon |
| a failing endpoint or a dead network, across restarts | the run is kept: five, then one a minute | the run is forgotten at every exit, a clean one too |
| sends under a closure of GGG's that no lifetime recorded, one lane, one crash and two | 1 and 2 | 1 and 3 |

The run in the model is two long, which flatters the first column:
the brief's five allow five such sends before the lane closes. The
second form's loop spends a job at each crash but where the crash is
on the opening HEAD, which GGG does not count (N24).

What the property would buy, weighed for the ruling:

- **A run is forgotten only at an exit, and a closure never.** The
  daemon exits an hour after its last activity (C3), so the commands
  of one sitting meet one daemon and its run. A run that reached five
  is a closure, on file in both forms. What the ruled form forgets is
  a run of one to four: at most four more sends a lane a lifetime to
  an endpoint that is failing.
- **The daemon on `main` already forgets it.** Its run is in memory
  (`crates/acquisition-daemon/src/rails.rs`, `runs`) and counts no 5xx
  (C190).
- **The journals hold no run.** The replay's 15,740 rows (11,616
  distinct requests in 52 files, August to December 2026:
  `rust/README.md`, "Replay") hold five 503s and four sends with no
  answer, in seven of the files, never two in a row.
- **Nothing starts the daemon but a command.** No supervisor restarts
  it, the MCP server starts none in real mode (C13), and a command
  whose daemon is gone says so and sends nothing again. A crash loop
  runs at the pace of whoever starts it, each crash failing a job in
  front of them, and `RUN-LEDGER.md` records no crash of the daemon.

What would reopen it is in the brief's "Not in scope".

## What each event costs

The design's safety is ruling 9's: each named event costs a stated
number of requests, and none repeats without a new event of its kind.

| Event | Cost | Shown in |
| --- | --- | --- |
| another client on the account | one hit over, each time its hits are not yet in a report | `rust/README.md`, "Q1 for B and B2" (`UnseenForeign`) |
| a route not yet known to share its counter | one hit over, until a report names its policy | the same (`Unshared`); `tla/README.md`, F5 |
| a restart, on a route with no HEAD or after a HEAD that failed | the lifetime's first GET is blind to the last lifetime's hits: one over | `rust/README.md`, F4 |
| a closing answer no lifetime read (a crash, a deadline), a trial's too | one send on each lane it would have closed, until one is answered and read, and one more for a second crash with that send out; a crash that eats a block costs one send a lane with waiting work | `tla/README.md`, sections 11, 17 (C) and 21 (item 4), R-F1, R-F3, R-F5, R3-F4 |
| a closure file that cannot be read (ruling 6) | one send a lane with waiting work, and as many again for each start before an answer is read | `tla/README.md`, section 3 (`loss2_K2`), F8 and section 9, A2 |
| a crash with a send on the wire | its job fails and is not sent again, one a lane; nothing is counted toward its lane's run, which starts at none | `tla/README.md`, sections 12, 17 (D) and 21 |
| a crash inside a send's start, after a trial's write to the file or the row's and before the request leaves | nothing is sent. A trial's closure stands again at its rung, an hour at the cap; after the row's write the job fails though GGG never saw it | `tla/README.md`, section 24 (`r3e_w_trialnowire`, `r3e_w_rownowire`) |
| a crash after an answer is read and before its job's row | that job fails though GGG answered it, a 429's too, whose row would have waited for its re-send; nothing more is sent | `tla/README.md`, sections 20 (item 5) and 24 (`r3e_w_lostrow`) |
| a crash at every start (a send or an answer that breaks the daemon) | at most one HEAD and one job's GET a lane in each lifetime that crashes, the GET spending its job, for as long as something starts the daemon | `tla/README.md`, section 21, item 3 (`r3c_loop_c1`, `r3c_head_life`) |
| a network that answers nothing | a lane's first five jobs fail, then one send a minute a lane until one is answered; the rest of the queue waits. A run short of five is forgotten at an exit, a clean one too, so a lifetime may send four more a lane before its fifth closes the lane | `tla/README.md`, sections 17 (B, F) and 21 (item 5) |
| a job's row that cannot be written (a full disk) | no send: the daemon takes no work until a restart, as today (C6) | `crates/acquisition-daemon/src/daemon/queue.rs`, `trip_queue_failure` |
| a clock set forward while the daemon is down | its closures end early by the jump | `tla/README.md`, R-F4 |
| GGG keeping a hit for longer than its period (N62 no longer true) | one hit over a window before each 429, two on the token's; 429s in two hours: two to nine on stash, up to 61 on character, about 80 on the token, until the probe is run and the rule changed | `rust/README.md`, "Rounding up: the cost" (`rust/results/r4/q6-exclusive.txt`) |

The last row is the price of ruling 10. A fall back to the padding
after a 429 nobody predicted would cut it to one 429 a lane a
lifetime on every policy but the token's, where the search still
counts about 60 in two hours (`rust/results/r4/q6-exclusive-fallback.txt`;
the model gives the token a 60 s bucket there and the fall back adds
5 s). It is not built, since the run that would call for it is the one N62's
run refuted, a 429 is in the journal, and `tools/bucket-probe.py` asks
GGG again.

## The guards shown needed

Each by the sequence that breaks without it.

| Guard | Shown in |
| --- | --- |
| one send unanswered a lane | `rust/README.md`, "Q5 for B"; `tla/README.md`, section 9, A2 |
| the 60 s wait of a lane no report has reached | `rust/README.md`, "Q5 for B": 60 s holds, 59.999 s breaks |
| the single trial; only the trial's answer changes a closure; every closure over a send; the closure on disk | `tla/README.md`, section 4 |
| a trial's send on file as it starts, and its closure standing again after a crash | `tla/README.md`, sections 13 (`rev_known_crash_noR2`) and 17, B (`r3_noreclose_loop_c3`) |
| a row found running fails | `tla/README.md`, section 20, item 6: needed for a job sent once, and for no closure |
| a lane's next send waiting for the last job's outcome row | `tla/README.md`, section 17, D (`r3_q4_c1_nowait`) |
| the check, the row and the send as one step | `tla/README.md`, F3 (`ev3_nocheck`) |
| no answer read into a closure between that check and the request's leaving | `tla/README.md`, sections 23 and 24 (`r3d_il_prec_c0`, `r3e_il_prec_c0`): another lane's HEAD goes under a block, with no crash |
| a row found running fails and is not sent again | `tla/README.md`, section 12 (`rev_q4_crash_noR1`) |

Guarding no limit: the 200 ms spacing (ruling 4, a courtesy to the
origin) and the padding's one-second buffer, which goes with the
padding.

Shown needed for one property and given up with it (ruling 11): a
HEAD's send on file as it starts (`tla/README.md`, section 17, E,
`r3_nomark_loop_c2`), and a lane's run and every send's record on
file (section 21). Without them a lane's sends with no answer read
are bounded by the ladder within a lifetime only.

## The constants

- **100 ms** over the period in rule 1. One millisecond is needed,
  against a window that still counts a hit at the instant its period
  ends (`rust/README.md`, "Q5 for B"); the rest covers the distance
  between a hit's arrival and its report's. Every time in the rule is
  the daemon's own clock, so GGG's clock does not enter.
- **60 s** for a lane no report has reached: the slowest window seen
  allows one hit a minute (character-list, 5 per 300 s), and the
  search holds at 60 s and breaks at 59.999 s on a window of one per
  60 s (`rust/README.md`, "Q5 for B").
- **60 s** over `Retry-After`, the doubling and the **hour's** cap:
  the owner's (ruling 2).

## Restated as the work went

`lanes-0.md` lets a question, a guard or an assumption be restated at
a checkpoint, its reason recorded.

- **The padding**, which the brief took as it was. The journals and
  then a timed run showed the reading it guards does not occur (N62),
  and the owner ruled the pacing by one period from a full report
  (ruling 10, 2026-12-09).
- **Rule 1's count** takes in a send not yet answered when the held
  report's request started (`rust/README.md`, F2).
- **"No send under a closure"** is asked of what the daemon has
  recorded, on disk or in memory, since no rule can honour an answer
  nobody read; what such an answer costs is counted instead
  (`tla/README.md`, sections 10 and 11).
- **A crash** became one rule, an answer of nothing, in place of a
  hold, the restore's second send and C134's marker. The model's
  third round holds it at its bounds (`tla/README.md`, sections 16
  and 17) and found each part needed.
- **The mark before a trial or a HEAD** became each lane's send out,
  written in the step that starts the send and taken out in the write
  that records its answer. A mark written ahead of its send could
  outlive a send that never started (R3-F1), and a trial's mark and
  its row counted one send twice (R3-F2). The restated rule holds
  every property the marks held, with a crash allowed between the
  file's write, the row's and the request's leaving (`tla/README.md`,
  sections 20 and 23). A send on file that never left is reachable
  only by a crash inside that step.
- **The send out became a trial's alone** (ruling 11, #507). The
  file holds a closure's trial out and no other send, and a lane's
  run is in memory. Every property of the form before it holds but
  the ladder's bound on a lane's sends with no answer read, which now
  holds within a lifetime only, and a second crash costs one send
  more (question 2), with a crash allowed
  between a trial's write, the row's and the request's leaving
  (`tla/README.md`, sections 21 and 24). A trial on file that never
  left is reachable only by a crash inside that step.
- **What ends a run, and what climbs a run's closure**, were unnamed
  and are now in rule 4's words (R3-F3).
- **A crash during a trial keeps the rung.** The next rung was tried
  and is no safer at the model's bounds; it waits a rung longer than
  GGG asks when the lost answer was a 2xx (`tla/README.md`, section
  17, C).
