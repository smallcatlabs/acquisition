# lanes-2a — A lane's count: the last report and the sends since

Builds the first part of #528: rules 1 and 7 of `lanes-design.md`
and its ruling 10 (a full window frees one period after the report,
in place of the padding). C219 (the count) and C220 (a 2xx keeps its
body) state them, `Unbuilt`. Closes #504; takes #474's row.

Step 2 is three builds, since its readers
(`audits/lanes-2026-12/step-2-readers.md`) are more than one brief
holds (C174, a brief's size). This is 2a. 2b is the gate's
replacement: one send in flight per lane and the spacing (rule 3),
under invariant 1's new words (#529). 2c is the opening HEAD (rule
2). Each gets its brief from the tree the one before leaves.

## Threat model

GGG's safety is the daemon's. A case that needs a hand-made state or
a rare interleaving is answered by an error message or a log line,
never by more machinery. Weigh each finding by how likely it is in
real use (`lanes-1c.md`, the same).

## Goal

A wait comes from what GGG last reported and what the daemon has
sent since, never from a history of its own hits padded by a bucket.
A body GGG sent is never thrown away for its headers.

## Inputs

- `lanes-design.md`: rule 1, rule 7, ruling 10, "What goes".
- `audits/lanes-2026-12/rust/src/lane.rs`, rule 1 as pure functions
  under the record's search: `accepts`, `added`, `count`, the
  saturation term of `count_deadline_report_only` (its margin 100 ms,
  no penalty, no restriction term) and `unreached_wait`. Port the
  arithmetic, not its clock comparisons (decision 3).
- `audits/lanes-2026-12/step-2-readers.md`, tables (b), (e), (f):
  the readers of what this step changes. Its rows for the gate, the
  probe and the wire's removals are 2b's and 2c's. The read is of
  `ad3bc0d13`; check each row against the tree.
- `audits/lanes-2026-12/main-limiter-f1.diff`: #504's two tests.
- Held: invariants 1 to 5; the gate, its width and its rekey (2b's);
  C216 and C217 (the ladder); C26 (a 429's fate); C87 (a 401).
- CI: `gh run list --branch main --commit ad3bc0d13`: Gate (Linux)
  48466320203 and Gate (Windows) 48466320209, both `success`.

## Decisions

1. **A lane is today's state key** (`ChokePoint::serial_key`), and
   the gate stays as it is: at most one live send per key, except the
   two that meet when routes learn they share a policy (the design's
   "one over"), and a route GGG moves from one policy to another
   while its body is read. Both are rare and 2b's gate replaces them.
2. **A send has an id from its handoff.** `Limiter` issues the id,
   rising in handoff order, when `carry` hands a prepared request to
   the transport, so a send refused before it (`StaleBearer`) is no
   send. The ladder's ticket keeps its own semantics. The answer
   hands the id back. A permit dropped with its id unanswered ends
   that send with no report, as a deadline's cut does (C161).
3. **Order is by events, never by clock readings.** Under the
   limiter's lock, a send records which ids were unanswered at its
   handoff; "unanswered when the report's request started" reads that
   set, so a send answered before the next handoff is never added
   twice. A report from an older request is dropped. Counts are
   saturating.
4. **Two instants.** A usable report's time is when its headers came.
   A counted send with no usable report ends when its exchange ends:
   its body complete, or cut. That end moves the report's time, and
   dates decision 6's 60 s.
5. **The wait.** A window whose report count plus its sends since is
   at its limit is full until the report's time plus its period plus
   100 ms; from then only its unanswered sends count. A restriction
   is the ladder's (C216), as now. The padding, its constants,
   `bucket_for` and `HISTORY_CAP` go; `note_lost_send` and
   `assume_counted` become decision 4's one rule. A HEAD has an id and
   is never counted (N24).
6. **A lane no report has reached** waits 60 s after a counted send
   that brought none, a declared policyless route aside. It replaces
   the token route's hold (`floor_holds`) on every route.
7. **A report naming another policy (#474).** The route moves to the
   named policy's state, whose report it is; the send stays counted
   on the state it started on, as one with no report there.
   `PolicyMismatch` stays as the log's reason.
8. **A report of a new shape** replaces the held report; the sends
   since stay (N9, a new definition replaces).
9. **Rule 7.** A 2xx with unusable rate-limit headers returns its
   body to its caller; `SendError::Protocol` for a 2xx and
   `keep_protocol_body` go. Its journal line keeps `ok: false` and its
   `error`, as a token POST's does, and its job is done.
10. **The ETA is the wait run forward**: each simulated send starts
    when the state allows and is answered at once by a report of the
    count it makes. One implementation.
11. **Live** (`Limiter::is_live`, the idle verdict) is a wait not yet
    over or a send unanswered.
12. **The wire stays.** `bucket_secs` reads 0 and `history_len` the
    sends since held; their removal is one plan-schema event for all
    of step 2, at its end.
13. **The registry, in the build's first commit.** C18 says C219's
    wait. C19 retires to C219, its 429 pin moved to C26. C131 keeps
    its tokens and loses its hold and "a GET's protocol failure keeps
    nothing". C22's token-only exception to D8 and C32's "only on a
    declared route" give way to C220. Each retired test by C154's line.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-daemon/src/ratelimit/limiter.rs crates/acquisition-daemon/src/ratelimit/choke.rs crates/acquisition-daemon/src/ratelimit/tests/spec.rs crates/acquisition-daemon/src/daemon/tests/harness.rs`.
- The retirement grep, each use of what goes:
  `git grep -nwE 'RETRY_BUCKET_PAD|SUSTAINED_BUCKET|INITIAL_BUCKET|BUFFER|HISTORY_CAP|bucket_for|bucket_for_policy|window_frees_at|push_history|note_lost_send|assume_counted|floor_holds|install_token_floor_hold|keep_protocol_body|full_hold_ms' -- crates .cargo TESTING-NOTES.md`.
- The padding's other readers: `git grep -n '16_000\|pads for it' -- crates/acquisition-daemon/src`.
- `grep -nE 'limiter\\.rs|choke\\.rs' .cargo/mutants.toml` and
  `grep -nE 'CHOKE|LIMITER|choke|limiter' tools/arch-check-breakers.sh`:
  exclusions at a line and column, and anchors on source text.
- `git grep -n 'eta_keeps_local_hits' -- AGENTS.md decisions`:
  invariant 2's pin that ruling 1 turns round.

## Done when

- C219 and C220 lose `Unbuilt`, each pinned by a test whose name
  carries its id; the registry reads as decision 13 says.
- #504's two tests pass with every old admission time replaced by
  C219's (25100 ms, and 75237 and 79100 ms), each checked refused just
  before and admitted at it; `spec.rs` has #474's row.
- At a scripted transport: a held body's two instants (decision 4), a
  same-instant pair counted once and a maximum reported count plus one
  send (decision 3), and a GET whose headers are unusable delivering
  its body to its job's consumer while its line names the failure.
- The pacing table is re-derived from report times, and the harness's
  oracle judges by C219 only what the journal's lines show.
- Invariant 2's *Pinned* names the turned test by its new name.
- The retirement grep prints nothing; `tools/arch-check-breakers.sh`
  passes on the step's tree, and the gate is green.

## Not in scope

- The gate, its rekey, the spacing, the journal's start instant: 2b.
- The probe job, a degraded route, the opening HEAD, #346: 2c.
- The wire's removals; the header grammar; a lane's sends on file.
- The mock's windows (#505); the oracle's lane (#520);
  `tools/tracer-verify.py`'s bucket bound, still sound.
- Rules 5 and 6 (step 3); the ladder.

## Rules

`TEMPLATE.md`.

## Report

`TEMPLATE.md`.
