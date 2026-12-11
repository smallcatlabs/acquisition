# lanes-2c — The HEAD is a lane's opening step, and the probe job goes

Builds the third part of #528: rule 2 of `lanes-design.md` (ruling 3:
"the HEAD becomes the lane's private opening step"; "a failed HEAD does
not close the lane"). C223 (a route's opening) states it, `Unbuilt`.
Closes #346, which ruling 3 supersedes. 2d is step 2's one wire removal
(`bucket_secs`, `history_len`, `max_in_flight`, `degraded_endpoints`,
the `probe` kind), briefed from the tree this step leaves. Threat
model: `lanes-2a.md`'s.

## Goal

The dispatcher knows nothing of a route's opening. A job on a route
not yet opened sends its HEAD and then its GET in its own turn, both
through the one start step and the one answer path every send takes.
No answer closes a route: a route is opened or not, and on a lane.

## Inputs

- `lanes-design.md`, rule 2 and ruling 3; C223; C222 (a send's
  start); C219 (a lane's count); C216 (the ladder); C129 (a block);
  C87 (a 401's token is dead); C32 (declared route knowledge).
- `audits/lanes-2026-12/step-2-readers.md`, table (c), M1, M2, M7,
  M10 and section 3's Q2, Q6, Q8, Q11: a read of `ad3bc0d13`, so
  check each row against the tree; its wire rows are 2d's.
- 2b's three reviews under `roadmap/reviews/lanes-2b-*`: the HEAD
  finding each raised, which decision 2 ends.
- CI: `gh run list --branch main --workflow "Gate (Linux)" --limit 1`,
  and `Gate (Windows)`, on 2b's close.

## Decisions

1. **The send path opens its route.** `ChokePoint`'s GET, on a route
   neither opened this lifetime nor excused by the route table
   (`NO_PROBE_ROUTES`, the token route), first sends one HEAD on the
   route's lane through `start`, then the GET. The probe kind,
   `PROBE_PRIORITY`, `ensure_probe`, `probe_pending`, `route_probes`,
   the `"probe"` scheduling key and the dispatcher's arms on
   `EndpointState` go.
2. **One answer path.** A HEAD's answer goes where a GET's does: its
   report heard when its headers come (C219), the rails, the ladder,
   the bearer. `observe_probe`, `observe_probe_429`, `fail_probe`,
   `ProbeAt` and `ProbeError` go. This ends 2b's HEAD finding by
   construction: a held or failed HEAD body keeps the report its
   headers brought.
3. **The HEAD's answer and its job.** A block fails the job and it is
   never sent again (C129); a 401 is a GET's 401 (C87). Either leaves
   the route unopened, so its next job sends a HEAD. Any other answer,
   or none, opens the route: a 429's report closes its lane (C216) and
   the GET waits for it as the closure's trial; a 4xx, a 5xx, partial
   headers or no answer opens it unlearned, and the first GET teaches.
   A HEAD's failed answer joins its lane's run (C190).
4. **Two facts of a route**: opened, a lifetime's; and its lane, own
   until a report names a policy. `Degraded`, `PROBE_COOLDOWN`,
   `degrade`, `name_closure` and `forget_degraded` go; a login has
   nothing to forget.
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
9. **The oracles.** A route's first send in a lifetime is a HEAD
   unless the table excuses it, or it follows a HEAD answered by a
   block or a 401: `assert_wire_contract` and the client harness's
   `assert_journal_holds` say so (check 11's copies unchanged).
   `assert_paced` replays a HEAD as any send, its report at `heard`;
   its probe branch goes.
10. **The registry, in the build's first commit.** C20 retires to
    C223. C128, C130 and C134 say decision 6's and 7's words; C32's
    pin moves with its test.

## Accepted, not built

- **A job picked under its route's own key** while its HEAD teaches a
  shared lane: its sends never overlap (C222), but another job on the
  lane may start before its row is written (M1).
- **A HEAD per lifetime per route**, as today; a block or a 401 on it
  costs one more at the next job.
- **`ACQ_MOCK_DEGRADED_HEAD`** now opens its route, the first GET
  teaching; its README row says so.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-daemon/src/ratelimit/choke.rs crates/acquisition-daemon/src/ratelimit/limiter.rs crates/acquisition-daemon/src/daemon/routes.rs crates/acquisition-daemon/src/daemon/dispatch.rs crates/acquisition-daemon/src/daemon/kinds.rs crates/acquisition-daemon/src/daemon/queue.rs`.
- Retirement:
  `git grep -nwE 'ensure_probe|probe_pending|route_probes|PROBE_PRIORITY|PROBE_COOLDOWN|observe_probe|observe_probe_429|fail_probe|ProbeAt|ProbeError|Degraded|degrade|name_closure|forget_degraded|PROBE_FAULT_WORDS' -- '*.rs' '*.sh' '*.py' '*.toml'`.
- The kind's readers: `git grep -nE '"probe"|kind == .probe|probe_sent|Job::probe|probes_in_order' -- crates tools`.
- Words to reread: `git grep -niE 'probe|degraded|cooldown' -- crates/acquisition-cli/src crates/acquisition-plan/src README.md CLI-REFERENCE.md TESTING-NOTES.md .claude/skills/live-run tools/*.py decisions`.
- Goldens with a probe row or its words:
  `git grep -lniE 'probe|first-contact' -- crates/*/tests/goldens`.
- `grep -nE 'probe|degrad|choke|limiter' .cargo/mutants.toml tools/arch-check-breakers.sh`.

## Done when

- C223 loses `Unbuilt`, pinned by `c223_` tests; C20 is a retired line;
  #346 is closed by the commit, superseded.
- The retirement grep prints nothing in production code.
- At a scripted transport, one job a row: a route's first job sends
  its HEAD then its GET; a HEAD reporting a full window holds the GET
  until it frees; a HEAD's 429 closes the lane and the GET is its
  trial; a block fails the job and the next job sends a HEAD; so does
  a 401, by C87; a 403, a 503, partial headers and no answer each open
  the route and the GET goes; an excused route sends no HEAD; a HEAD
  whose body is held or fails after a full report holds another
  route's GET on that lane.
- Each regenerated golden's diff is read: a probe row gone, later ids
  one lower, the words of decision 3; the commit says which.
- The gate is green; the breakers pass.

## Not in scope

- The wire's removals and the `probe` kind's: 2d.
- Rules 5 and 6, the stale bearer's retry: step 3.
- A route table of declared limits; the mock's windows (#505).

## Rules

`TEMPLATE.md`. Run `tools/arch-check-breakers.sh` before the push.

## Report

`TEMPLATE.md`.
