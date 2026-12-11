# lanes-2c — The HEAD is a lane's opening step, and the probe job goes

Builds the third part of #528: rule 2 of `lanes-design.md` (ruling 3:
"the HEAD becomes the lane's private opening step"; "a failed HEAD does
not close the lane"). C223 (a route's opening) states it, `Unbuilt`.
Supersedes #346. 2d is step 2's one wire removal (`bucket_secs`,
`history_len`, `max_in_flight`, `degraded_endpoints`, the `probe`
kind), briefed from the tree this step leaves. Threat model:
`lanes-2a.md`'s. The brief's review and its answer:
`roadmap/reviews/lanes-2c-brief-29c812016.md`.

## Goal

The dispatcher knows nothing of a route's opening. A job on a route
not yet opened sends its HEAD and then its GET in its own turn, both
through the one start step and the one answer path every send takes.
No answer closes a route: a route is opened or not, and on a lane.

## Inputs

- `lanes-design.md`, rule 2 and ruling 3; C223; C222 (a send's
  start); C219 (a lane's count); C216 (the ladder); C129 (a block);
  C87 (a 401's token is dead); C26 (a 429); C190 (a lane's run); C218
  (the ceiling); C32 (declared route knowledge).
- `audits/lanes-2026-12/step-2-readers.md`, table (c), M1, M2, M7,
  M10 and section 3's Q2, Q6, Q8, Q11: a read of `ad3bc0d13`, so
  check each row against the tree; its wire rows are 2d's.
- 2b's build reviews, each raising the HEAD finding decision 2 ends:
  `git ls-tree --name-only HEAD roadmap/reviews/ | grep lanes-2b- | grep -v -- -brief-`.
- CI on 2b's close: `gh run list --commit 35ec4b6b1`.

## Decisions

1. **The step chooses the HEAD.** A route's opening is limiter state,
   read under the step's lock: at admission the step hands off a HEAD
   when the route is neither opened this lifetime nor excused by the
   route table (`NO_PROBE_ROUTES`, the token route), else the GET. A
   job's GET call loops through `start` until its GET goes, so a
   second job on a route whose HEAD is out waits for the lane and then
   meets it opened. The probe kind, `PROBE_PRIORITY`, `ensure_probe`,
   `probe_pending`, `route_probes`, the `"probe"` scheduling key and
   the dispatcher's arms on `EndpointState` go.
2. **One answer path.** A HEAD's answer goes where a GET's does: its
   report heard when its headers come (C219), the rails, the ladder,
   the bearer. It stays uncounted (N24). `observe_probe`,
   `observe_probe_429`, `fail_probe`, `ProbeAt` and `ProbeError` go.
   This ends 2b's HEAD finding by construction: a held or failed HEAD
   body keeps the report its headers brought.
3. **A HEAD's answer, three facts apart.**
   - *Its lane*, as any send's: a report teaches the lane whatever its
     status; a 429 closes it (C216); a failed answer joins its run
     (C190); a block closes per C129; under a live run's ceiling, a
     429 or a block meets it (C218).
   - *Its route*: opened by the record that frees the HEAD's lane, when
     the HEAD was handed off and answered by anything but a block or a
     401, or by nothing. A HEAD never handed off (a halt, a cancel, a
     stale bearer, a bearer that is no header value) opens nothing.
   - *Its job*: a block fails it, never sent again (C129); a 401 is a
     GET's (C87). Any other answer leaves the job to its GET, which
     waits for its lane as any send does. A HEAD's 429 re-queues
     nothing and spends none of C26's retries, and its failed answer
     fails no job.
4. **Two facts of a route**: opened, a lifetime's; and its lane, own
   until a report names a policy. The quote reads `opened` to say a
   HEAD is due, never policy knowledge. `Degraded`, `PROBE_COOLDOWN`,
   `degrade`, `degrade_for`, `probe_failed`, `name_closure` and
   `forget_degraded` go; a login has nothing to forget.
5. **Running includes the HEAD.** The job's row is written running
   before its HEAD; a full window the HEAD reads is waited out
   running, with no ETA (M7). Rule 5's running at the wire is step 3's.
6. **What closed a route closes nothing.** An off-origin bearer is
   refused before any send and fails its job (C128); a token missing
   for the HEAD fails its job as for a GET; a 3xx on a HEAD is any
   other answer (C130).
7. **The restore.** A queue file's `probe` rows, from a daemon before
   this one, are dropped as today; a fault marker naming one is
   dropped with it, and C134 loses its probe arm.
8. **The wire stays for 2d**: `degraded_endpoints` reads empty, and
   the protocol keeps the `probe` kind so an old queue row parses.
9. **The oracles, one rule.** A send is a HEAD exactly when its
   account-qualified route is unopened then: not excused, and no HEAD
   of it this lifetime answered but by a block or a 401. The client
   harness's `Send` keeps the journal's `block` so
   `assert_journal_holds` can read it; `assert_wire_contract` says the
   same; check 11's copies are unchanged. `assert_paced` replays a HEAD
   as any send, its report at `heard`; its probe branch goes.
10. **The registry, in the build's first commit.** C20 retires to
    C223. C26 says its 429 is a GET's; C190 that a HEAD's failed answer
    joins the run and fails no job; C128, C130 and C134 say decisions 6's and
    7's words; C32's pin moves with its test.

## Accepted, not built

- **A crash between a HEAD's block and its job's failure**: the next
  lifetime re-queues the running job, and once the closure ends its
  HEAD is the trial, the wire today's probe gives. A GET's block has
  the same window now; step 3's crash rule ends both.
- **A job picked under its route's own key** while another's HEAD
  teaches a shared lane: sends never overlap (C222), but another job
  on the lane may start before its row is written (M1).
- **Which send is a closure's trial** is C216's: the first eligible,
  not the job whose HEAD drew the 429.
- **A HEAD per lifetime per route**, as today; a block or a 401 on it
  costs one more at the next job.
- **`ACQ_MOCK_DEGRADED_HEAD`** now opens its route, the first GET
  teaching; its README row says so.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-daemon/src/ratelimit/choke.rs crates/acquisition-daemon/src/ratelimit/limiter.rs crates/acquisition-daemon/src/daemon/routes.rs crates/acquisition-daemon/src/daemon/dispatch.rs crates/acquisition-daemon/src/daemon/kinds.rs crates/acquisition-daemon/src/daemon/queue.rs crates/acquisition-daemon/src/daemon/quote.rs crates/acquisition-daemon/src/daemon/tests/quote.rs crates/acquisition-daemon/src/daemon/tests/dispatch.rs`.
- Retirement:
  `git grep -nwE 'ensure_probe|probe_pending|route_probes|PROBE_PRIORITY|PROBE_COOLDOWN|observe_probe|observe_probe_429|fail_probe|ProbeAt|ProbeError|Degraded|degrade|degrade_for|probe_failed|name_closure|forget_degraded|PROBE_FAULT_WORDS' -- '*.rs' '*.sh' '*.py' '*.toml'`;
  the rest of the daemon's: `git grep -niE 'probe|degrad' -- crates/acquisition-daemon/src`.
- The kind's readers: `git grep -nE '"probe"|kind == .probe|probe_sent|Job::probe|probes_in_order' -- crates/acquisition-daemon crates/acquisition-protocol crates/acquisition-client crates/acquisition-cli crates/acquisition-plan tools`.
- Words to reread: `git grep -niE 'probe|degraded|cooldown' -- crates/acquisition-cli/src crates/acquisition-plan/src README.md CLI-REFERENCE.md TESTING-NOTES.md .claude/skills/live-run tools/*.py decisions`.
- Goldens: those with a probe row or its words,
  `git grep -lniE 'probe|first-contact' -- crates/*/tests/goldens`,
  and every golden whose job ids or totals shift: regenerate all and
  read each diff.
- `grep -nE 'probe|degrad|choke|limiter' .cargo/mutants.toml tools/arch-check-breakers.sh`.

## Done when

- C223 loses `Unbuilt`, pinned by `c223_` tests; C20 is a retired line;
  the commit says `closes #346`, superseded by ruling 3.
- The retirement grep prints nothing in production code.
- At a scripted transport, one job a row: a route's first job sends
  its HEAD then its GET; a HEAD reporting a full window holds the GET
  until it frees; a HEAD's 429 closes the lane and the GET goes after
  it; a block fails the job and the next job sends a HEAD; so does a
  401, by C87; a 403, a 503 (one with a full report holding the GET),
  partial headers and no answer each open the route and the GET goes;
  a bearer that is no header value opens nothing, and the next job
  sends a HEAD; an excused route sends no HEAD; a HEAD whose body is
  held or fails after a full report holds another route's GET on that
  lane.
- Two jobs on one route, the HEAD's body held: `HEAD, GET, GET`.
- At the door: the job is running, with no ETA, through its HEAD's
  wait, and the queue holds no probe row; a quote after a headerless
  HEAD and a headerless GET names no HEAD due.
- Each regenerated golden's diff is read: the probe rows gone, each
  later id lower by the rows removed before it, the words of decision
  3; the commit says which.
- The gate is green; the breakers pass.

## Not in scope

- The wire's removals and the `probe` kind's: 2d.
- Rules 5 and 6 (running at the wire, a crash, the stale bearer's
  retry): step 3.
- A live run: after step 2.
- A route table of declared limits; the mock's windows (#505).

## Rules

`TEMPLATE.md`. Run `tools/arch-check-breakers.sh` before the push.

## Report

`TEMPLATE.md`.
