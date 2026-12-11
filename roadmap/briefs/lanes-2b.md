# lanes-2b — One send in flight per lane, and the 200 ms spacing

Builds the second part of #528: rule 3 of `lanes-design.md` and rule
1's one send in flight per lane, in place of the gate of two, under
invariant 1's words (#529). C222 (a send's start) states it,
`Unbuilt`. Closes #373. 2c, the opening HEAD, is briefed from the tree
this step leaves. Threat model: `lanes-2a.md`'s.

## Goal

One step under one lock admits a send, and the send is one value that
holds its lane until its answer is heard. No cap across lanes; no two
starts within 200 ms; the journal shows each start.

## Inputs

- `lanes-design.md`, rules 1 and 3; C222; C219 (a lane's count) and
  its one over; C216 (the ladder); C87 (a 401's token is dead); C218
  (the ceiling); C160 (one clock).
- `audits/lanes-2026-12/step-2-readers.md`, tables (a), (d), (g) and
  M1, M3, M8, M9: a read of `ad3bc0d13`, so check each row against
  the tree; its probe rows are 2c's.
- `roadmap/reviews/lanes-2a-fixes-f6fa475f5.md`, P1; `c1f3bdbe4`'s
  "Left open".
- Held: invariants 2 to 5; the probe job (2c's); the stale bearer's
  retry (step 3's).
- CI: `gh run list --branch main --workflow "Gate (Linux)" --limit 1`,
  and `Gate (Windows)`: on `31e0deade`, which carries 2a's close, runs
  48703739643 and 48703739693, in progress when written.

## Decisions

1. **A send counts against the lane its route is on now**, a HEAD's
   too (C222). The count keeps 2a's decision 7 (counted where it
   started). This ends 2a's P1 by construction.
2. **The step's go is the handoff.** `ChokePoint::start` loops: it
   reads `wanted` and the token and prepares and authorizes the
   request, each of which may take `shared` or fail, then takes one
   step under the limiter's lock: the rails' halt,
   `Limiter::admit(endpoint, now)` (busy, a wait, or go),
   `Ladder::admit`, and on `Go` `Limiter::hand_off`, its instant read
   after the ladder's write. `carry` follows with no lock and nothing
   that can fail, so no admitted send is withdrawn. The rails' and
   ladder's locks nest under the limiter's, a new edge in `Daemon`'s
   lock-order doc. `acquire_send`, `acquire_head`,
   `mapping_is_current` and the recheck go.
3. **C87 by the loop.** Each turn reads the token afresh, and a 401
   is published before its send ends, so a send that waited on its
   lane reads the cleared token. A stale bearer is refused before the
   step, as today: no send.
4. **`Started`** replaces `SendPermit`, `Handed` and the ticket beside
   them. Only the step makes one; `carry` and `body_by` borrow it;
   `record_completed` consumes it: the rails record, the ladder
   answers, a 401 of GGG's own reaches the bearer, then the send ends
   in the limiter at its exchange's end. Dropped, it is an answer of
   nothing (C161). Across lanes each check is ordered at its own lock,
   as under the gate (C216, C218: a send already admitted lands).
5. **A lane frees at a report or an end.** Every `heard` and every end
   signals a `tokio::sync::Notify`; a busy lane waits on it, enabled
   before the step. A wait sleeps on the clock, clamped as today.
6. **The spacing is the limiter's last start**, read by `wait_for`, so
   every reader of the wait, the ETA too, sees it.
7. **The HEAD takes the same step.** N18's exclusion goes.
8. **The journal's `start`**: the clock's wall face at the handoff, in
   `ts`'s form, on every send's line; the header line is unchanged.
   `wait_ms` keeps its meaning and includes the spacing. (Fix round:
   `heard` beside it, the wall face when the headers came, `null` for
   a send that never landed.)
9. **The oracle**, on every journal (second fix round: safety only).
   The journal's events, each send's `start`, `heard` and `ts`, are
   replayed in instant order through the daemon's own limiter and
   ladder, at an equal instant ends and reports before starts; at each
   start the replayed state must admit the send: its lane not busy,
   the spacing kept, the count's wait zero, no closure over it. Exact
   on both clocks, with no ready instant and no tolerance. That no send
   waited longer than asked is not the replay's: a millisecond journal
   establishes neither readiness nor the step's polls, so each scenario
   pins its literal waits.
10. **The wire.** `in_flight` is the sends unanswered; `max_in_flight`
    reads 0 and joins step 2's one wire removal (2a's decision 12);
    `acq daemon status` prints "in flight: N".
11. **The registry, in the build's first commit.** C21 retires to
    C222. C22's adaptations: token traffic on its own lane, a lane's
    order the dispatcher's, a 200 ms spacing. Each entry the words grep
    finds claiming the send gate or its permit says the step and the
    lane instead. Invariant 1's *Pinned* moves with its tests. P-B and N18 each gain a line naming
    C222; `GLOSSARY.md`'s send gate becomes a lane.

## Accepted, not built

- **The discovery one over** and **the policy-change one over**: two
  sends already out when a report joins their lanes (C219, C222); a
  HEAD with a held body among them, uncounted (N24).
- **A token read before a 401 was published**, on another lane or on
  its own in the instant that 401 lands, lands 401 too, as C87 says of
  a send on the wire; nothing guards the instant.
- **No order across lanes**, and **the spacing is a lifetime's**.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-daemon/src/ratelimit/choke.rs crates/acquisition-daemon/src/ratelimit/limiter.rs crates/acquisition-daemon/src/gate.rs crates/acquisition-daemon/src/rails.rs crates/acquisition-daemon/src/daemon/tests/harness.rs`.
- Retirement, Rust and tooling only:
  `git grep -nwE 'SendGate|SendPermit|MAX_ACTUAL_SENDS|acquire_head|rekey_policy|mapping_is_current|actual_send_occupancy|Handed' -- '*.rs' '*.sh' '*.toml'`.
- Candidates to read for the rewording, the quality gate among them:
  `git grep -nE 'the gate|gate (permit|slot)|the permit|its permit|send gate' -- crates decisions AGENTS.md GLOSSARY.md TESTING-NOTES.md docs/design .cargo tools`.
- Parks on the width of two:
  `git grep -nE 'under_the_gate|left the gate|two wide|parked_in_the_gate|common_gate_caps|third waits at the gate' -- crates AGENTS.md decisions`.
- Waits: `git grep -nE 'wait_ms|journal_waits\(|sleepers\(\)' -- crates/acquisition-daemon/src`.
- Journal readers: `git grep -nE 'wait_ms|provenance_matches_journal' -- crates/acquisition-client/tests crates/acquisition-cli/tests crates/acquisition-verbs/tests tools`.
- `git grep -nE 'in_flight|in flight:' -- crates`; `grep -nE 'gate|limiter|choke' .cargo/mutants.toml tools/arch-check-breakers.sh`.

## Done when

- C222 loses `Unbuilt`, pinned by `c222_` tests; the registry reads as
  decision 11 says.
- At the limiter: a busy lane refuses, another admits, a report moving
  a route onto a busy lane makes it busy and frees the old, a start
  199 ms after another waits 1 ms.
- At a scripted transport, bodies held: a second send on a lane
  arrives only after the first's body completes; three lanes' sends
  all arrive, 200 ms apart, before any body is released; P1's moved
  route holds its new lane until its body ends, and a waiter already
  parked on its old lane arrives meanwhile; a token that is no header
  value keeps its GET's and HEAD's outcomes; the next send on a lane
  meets a 401's cleared token, a met ceiling and a closure its
  predecessor's answer made.
- Every send's journal line has `start`; decision 9's checks run on
  every journal, with fixtures for a busy lane, a lost spacing and a
  wait past its bound.
- Each literal wait the diff changes moves by what the spacing
  explains; the commit message counts them by the command it names.
- The retirement grep prints nothing; `gate.rs` and its explorer are
  gone; the breakers pass; the commit closes #373; the gate is green.

## Not in scope

- The probe, the opening HEAD, a degraded route, #346, and rule 1's
  row clause for a route that learns its policy mid-job (M1): 2c.
- The wire's removals: step 2's end.
- Rules 5 and 6, the stale bearer's retry: step 3.
- The journal's lane and the oracle's (#520); the mock's windows (#505).

## Rules

`TEMPLATE.md`. Run `tools/arch-check-breakers.sh` before the push.

## Report

`TEMPLATE.md`.
