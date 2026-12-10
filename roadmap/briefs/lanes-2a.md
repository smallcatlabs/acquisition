# lanes-2a — A lane's count: the last report and the sends since

Builds the first part of #528: rules 1 and 7 of `lanes-design.md`
and its ruling 10 (a full window frees one period after the report,
in place of the padding). C219 (the count) and C220 (a 2xx keeps its
body) state them, `Unbuilt`. Closes #504; takes #474's row.

Step 2 is three builds, since its readers
(`audits/lanes-2026-12/step-2-readers.md`) are more than one brief
holds (C174, a brief's size). This is 2a. 2b is the gate's
replacement: one send in flight per lane and the spacing (rule 3),
under invariant 1's new words. 2c is the opening HEAD (rule 2). Each
gets its brief from the tree the one before leaves.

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
- `audits/lanes-2026-12/rust/src/lane.rs`: rule 1 as pure functions
  under the record's search: `accepts`, `added` (the
  `InFlightToo` reading is the rule's words), `count`, the
  `ReportOnly` arm of `count_deadline` with its margin at 100 ms and
  no penalty, and `unreached_wait`. Port the arithmetic; the record is
  no dependency.
- `audits/lanes-2026-12/step-2-readers.md`, tables (b), (e) and (f)
  and its M4 to M6: every reader of what this step changes, each with
  what it must become. Check each row against the tree; the read is
  of `ad3bc0d13`.
- `audits/lanes-2026-12/main-limiter-f1.diff`: #504's two tests.
- Held: invariants 1 to 5; the gate and its width (2b's); C216 and
  C217 (the ladder); C26 (a 429's fate); C87 (a 401).
- CI at `ad3bc0d13`: Gate (Linux) 48466320203 and Gate (Windows)
  48466320209, both `success`.

## Decisions

1. **A lane is today's state key** (`ChokePoint::serial_key`). The
   gate still holds one live send per key, so "none of its
   unanswered" holds as it is; this step changes the count alone.
2. **Sends have ids.** `Limiter` issues a send id, rising in start
   order, at the instant `acquire_send` or `acquire_head` admits,
   under the lock the admission check holds: one call, no `.await`
   between. The id rides in the permit beside the ladder's ticket,
   and the answer hands it back with the instant the report came. A
   permit dropped with its id unanswered ends that send with no report
   at the drop, as a deadline's cut does (C161, a send's deadline).
3. **Per policy state**: the held report (its request's id and start,
   when it came, each window's count) and the sends since (id, start,
   end, counted). A report from an older request is dropped. A send
   ending with no usable report stays counted and moves the report's
   time to its end; `note_lost_send` and `assume_counted` go into
   that one rule. A HEAD has an id and is never counted (N24, a HEAD
   counts nothing).
4. **The wait.** A window whose report count plus its sends since is
   at its limit is full until the report's time plus its period plus
   100 ms; from then only its unanswered sends count. A restriction
   is the ladder's (C216), as now. The padding, its constants and
   `bucket_for` go.
5. **A lane no report has reached** waits 60 s after a counted send
   that brought none, a declared policyless route aside. It replaces
   the token route's hold (`floor_holds`) on every route.
6. **A report naming another policy (#474).** The route moves to the
   named policy's state, whose report it is, and the next send there
   goes when that state allows; the send stays counted on the state
   it started on, as one with no report there. `PolicyMismatch`
   stays as the log's reason.
7. **A report of a new shape** replaces the held report; the sends
   since stay, since GGG still counts them (N9, a new definition replaces).
8. **Rule 7.** A 2xx with unusable rate-limit headers returns its
   body; `SendError::Protocol` for a 2xx and `keep_protocol_body` go.
   Its journal line keeps `ok: false` and its `error`, as a token
   POST's does today, and its job is done.
9. **The ETA is the wait run forward**: each simulated send starts
   when the state allows and is answered at once by a report of the
   count it makes. One implementation; a cross-check against a second
   goes with the second.
10. **Live** (`Limiter::is_live`, the idle verdict) is a wait not yet
    over or a send unanswered; the own-hit clause goes.
11. **The wire.** `WindowStatus.bucket_secs` and
    `PolicyStatus.history_len` leave the protocol, and
    `REFRESH_PLAN_SCHEMA` steps, since a quote rides in a stored plan
    (`Quote`'s doc). `last_observed_seconds_ago` is the report's time.
12. **The registry, in the build's first commit.** C18 says C219's
    wait and no padding. C19 retires to C219, its 429 pin moved to
    C26. C131 keeps its tokens and loses its hold and its "a GET's
    protocol failure keeps nothing". C32 says C220's exception. Each
    retired test by C154's line.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-daemon/src/ratelimit/limiter.rs crates/acquisition-daemon/src/ratelimit/choke.rs crates/acquisition-daemon/src/ratelimit/tests/spec.rs crates/acquisition-daemon/src/daemon/tests/harness.rs`:
  the rulings the files cite.
- `git grep -nE 'RETRY_BUCKET_PAD|SUSTAINED_BUCKET|INITIAL_BUCKET|bucket_for|window_frees_at|push_history|note_lost_send|assume_counted|floor_holds|keep_protocol_body|history_len|bucket_secs|full_hold_ms' -- crates tools .cargo TESTING-NOTES.md`:
  each use of what goes.
- `grep -nE 'limiter\\.rs|choke\\.rs' .cargo/mutants.toml` and
  `grep -n 'choke\|limiter' tools/arch-check-breakers.sh`:
  exclusions at a line and column, and anchors on source text; both
  fail on the first edit that moves them.
- `git grep -n 'eta_keeps_local_hits' -- AGENTS.md decisions`:
  invariant 2's pin that ruling 1 turns round.

## Done when

- C219 and C220 lose `Unbuilt`, each pinned by a test whose name
  carries its id. C18, C19, C131 and C32 read as decision 12 says.
- #504's two tests pass with their last assertions turned round, and
  `spec.rs` has #474's row.
- The pacing table's rows are re-derived from report times, and the
  harness's pacing oracle judges by C219.
- Invariant 2's *Pinned* names the turned test by its new name; its
  words are unchanged.
- The `git grep` of "Find first" prints nothing outside `tools`.
- `tools/arch-check-breakers.sh` passes on the step's tree, and the
  gate is green.

## Not in scope

- The gate, its width, the spacing, the journal's start instant: 2b.
- The probe job, a degraded route, the opening HEAD, #346: 2c.
- The mock's windows (#505); the oracle's lane (#520).
- `tools/tracer-verify.py`'s bound by a bucket: looser than C219 and
  still sound, it is read again for the live run after 2b.
- Rules 5 and 6 (step 3); the ladder.

## Rules

`TEMPLATE.md`.

## Report

`TEMPLATE.md`.
