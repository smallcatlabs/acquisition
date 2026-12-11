# lanes-2b — One send in flight per lane, and the 200 ms spacing

Builds the second part of #528: rule 3 of `lanes-design.md` and rule
1's one send in flight per lane, in place of the gate of two, under
invariant 1's words (#529). C222 (a send's start) states it,
`Unbuilt`. Closes #373. 2c, the opening HEAD, is briefed from the tree
this step leaves. Threat model: `lanes-2a.md`'s.

## Goal

Whether a send may start is decided in one step under one lock, and
the send it admits is one value that holds its lane until its answer
has been heard. Nothing caps sends across lanes; no two start within
200 ms; the journal shows each start, so both are checked on GGG's
side.

## Inputs

- `lanes-design.md`, rules 1 and 3; C222; C219 (a lane's count) and
  its one over; C216 (the ladder); C87 (a 401's token is dead); C218
  (the ceiling); C160 (one clock).
- `audits/lanes-2026-12/step-2-readers.md`, tables (a), (d), (g) and
  M1, M3, M8, M9: a read of `ad3bc0d13`, so check each row against
  the tree; its probe rows are 2c's.
- `roadmap/reviews/lanes-2a-fixes-f6fa475f5.md`, P1; 2a's close
  `c1f3bdbe4`, "Left open".
- Held: invariants 2 to 5; the probe job (2c's); the stale bearer's
  retry (step 3's).
- CI: `gh run list --branch main --workflow "Gate (Linux)" --limit 1`,
  and `Gate (Windows)`: on `31e0deade`, which carries 2a's close, runs
  48703739643 and 48703739693, in progress when written.

## Decisions

1. **A send counts against the lane its route is on now**, a HEAD's
   too: a report that moves a route moves its unanswered send, as
   C222 says. The count keeps 2a's decision 7 (counted where it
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
3. **C87 across the gap.** A token read before the step is checked in
   it: an atomic count of the 401s published, read with the token,
   unchanged in the step, else the loop reads the token again. A 401
   is published before its send ends, so a step after that end sees
   it. A stale bearer is refused before the step, as today: no send.
4. **`Started`** replaces `SendPermit`, `Handed` and the ticket beside
   them. Only the step makes one; `carry` and `body_by` borrow it;
   `record_completed` consumes it: the rails record, the ladder
   answers, a 401 of GGG's own reaches the bearer, then the send ends
   in the limiter at its exchange's end. Dropped, it is an answer of
   nothing (C161). A step after an end meets what the answer made. On
   another lane each check is ordered at its own lock: a send admitted
   before an answer's publication is one already admitted (C218) or on
   the wire (C216), as under the gate.
5. **A lane frees at a report or an end.** Every `heard` and every end
   signals a `tokio::sync::Notify`; a busy lane waits on it, enabled
   before the step. A wait sleeps on the clock, clamped as today.
6. **The spacing is the limiter's last start**, read by `wait_for`, so
   admission, the dispatcher's hint, `is_live` and the ETA read one
   wait.
7. **The HEAD takes the same step.** N18's exclusion goes.
8. **The journal's `start`**: the clock's wall face at the handoff, in
   `ts`'s form, on every send's line; the header line is unchanged.
   `wait_ms` keeps its meaning and includes the spacing.
9. **The oracles**, on every journal. Starts in a lifetime are at
   least 200 ms apart. An overlap on a lane is flagged only where every
   header instant the lines allow puts both sends on it (the journal
   has no header instant). A send that waited starts at the last of
   its ready instant, the lifetime's previous start plus 200 ms, the
   end of its lane's previous send and C219's or a closure's bound:
   exactly on the manual clock, within `PACING_FLOOR` on a real one.
10. **The wire.** `in_flight` is the sends unanswered; `max_in_flight`
   reads 0 and joins step 2's one wire removal (2a's decision 12);
   `acq daemon status` prints "in flight: N".
11. **The registry, in the build's first commit.** C21 retires to
    C222. C22's adaptations: token traffic on its own lane, a lane's
    order the dispatcher's, a 200 ms spacing. Each entry the words grep
    finds claiming the send gate or its permit says the step and the
    lane instead. Invariant 1's
    *Pinned* moves with its tests. P-B and N18 each gain a line naming
    C222; `GLOSSARY.md`'s send gate becomes a lane.

## Accepted, not built

- **The discovery one over** and **the policy-change one over**: two
  sends already out when a report joins their lanes (C219, C222). A
  HEAD is learned at its drain, so one with a held body is a discovery
  too, and GGG does not count it (N24).
- **A send on another lane that started before a 401 was published**
  lands 401, as C87 says of a send on the wire.
- **No order across lanes**, and **the spacing is a lifetime's**.

## Left to 2c

- **Rule 1's row clause** on a route excused from a probe that learns
  its policy mid-job: its sends never overlap, but another job of the
  lane may start before its row is written (M1).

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

- The probe, the opening HEAD, a degraded route, #346, the
  dispatcher's key mid-job: 2c. The wire's removals: step 2's end.
- Rules 5 and 6, the stale bearer's retry: step 3.
- The journal's lane and the oracle's (#520); the mock's windows (#505).

## Rules

`TEMPLATE.md`. Run `tools/arch-check-breakers.sh` before the push.

## Report

`TEMPLATE.md`.
