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
- CI: on `31e0deade`, which carries 2a's close, Gate (Linux)
  48703739643 and Gate (Windows) 48703739693, in progress when written.

## Decisions

1. **A send counts against the lane its route is on now**, a HEAD's
   too: a report that moves a route moves its unanswered send, as
   C222 says. The count keeps 2a's decision 7 (counted where it
   started). This ends 2a's P1 by construction.
2. **One start step.** `ChokePoint::start(route, counted, wanted)`
   loops: `wanted` (it may take `shared`), then under the limiter's
   lock the rails' halt, `Limiter::admit(endpoint, now)` (busy, a
   wait, or go), `Ladder::admit`, and on `Go`
   `Limiter::hand_off(endpoint, counted, now)`, which sets the last
   start. The rails' and ladder's locks nest under the limiter's, a
   new edge in `Daemon`'s lock-order doc. A busy lane waits on a
   `tokio::sync::Notify` each send's end signals, enabled before the
   step; a wait sleeps on the clock, clamped as today. `acquire_send`,
   `acquire_head`, `mapping_is_current` and the recheck go.
3. **The token is read after the step**, outside the limiter's lock.
   A stale bearer withdraws the send (`Started::withdraw`,
   `Limiter::withdraw`): out of the unanswered and the sends since, no
   send; its ticket drops as today; the spacing stays spent.
4. **`Started`** replaces `SendPermit`, `Handed` and the ticket beside
   them. Only the step makes one; `carry` and `body_by` borrow it;
   `record_completed` consumes it: the rails record, the ladder
   answers, a 401 of GGG's own reaches the bearer, then the send ends
   in the limiter at its exchange's end and signals. Dropped, it is an
   answer of nothing (C161). A step after an end meets what the answer
   made, with no recheck.
5. **The spacing is the limiter's last start**, read by `wait_for`, so
   admission, the dispatcher's hint, `is_live` and the ETA read one
   wait.
6. **The HEAD takes the same step.** N18's exclusion goes.
7. **The journal's `start`**: the clock's wall face at the step, in
   `ts`'s form, on every line. `wait_ms` keeps its meaning and includes
   the spacing.
8. **The oracles.** The pacing oracle's limiter hands off at `start`
   and hears at `ts`, events in instant order. On every journal the
   harness checks each lifetime's starts at least 200 ms apart, and no
   start on a lane the replay holds busy, the one overs below aside. A
   wait is excused by the spacing when the send was ready within 200
   ms of the previous start.
9. **The wire.** `in_flight` is the sends unanswered; `max_in_flight`
   reads 0 and joins step 2's one wire removal (2a's decision 12);
   `acq daemon status` prints "in flight: N".
10. **The registry, in the build's first commit.** C21 retires to
    C222. C22's adaptations: token traffic on its own lane, a lane's
    order the dispatcher's, a 200 ms spacing. C87, C128, C130, C216,
    C218 and daemon.md's C31 lose "gate" and "permit". Invariant 1's
    *Pinned* moves with its tests. P-B and N18 each gain a line naming
    C222; `GLOSSARY.md`'s send gate becomes a lane.

## Accepted, not built

- **The discovery one over** and **the policy-change one over**: two
  sends already out when a report joins their lanes (C219, C222).
- **Rule 1's row clause** on a route excused from a probe that learns
  its policy mid-job: its sends never overlap, but another job of the
  lane may start before its row is written. 2c's (M1).
- **A token read before another lane's 401 was published** lands 401,
  as C87 says of a send on the wire.
- **No order across lanes**, and **the spacing is a lifetime's**.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-daemon/src/ratelimit/choke.rs crates/acquisition-daemon/src/ratelimit/limiter.rs crates/acquisition-daemon/src/gate.rs crates/acquisition-daemon/src/rails.rs crates/acquisition-daemon/src/daemon/tests/harness.rs`.
- Retirement:
  `git grep -nwE 'SendGate|SendPermit|MAX_ACTUAL_SENDS|acquire_head|rekey_policy|mapping_is_current|actual_send_occupancy|Handed' -- crates tools .cargo TESTING-NOTES.md GLOSSARY.md`.
- Words: `git grep -nE 'the gate|gate (permit|slot)|the permit|its permit|send gate' -- crates decisions AGENTS.md GLOSSARY.md TESTING-NOTES.md docs/design .cargo tools`.
- Parks on the width of two:
  `git grep -nE 'under_the_gate|left the gate|two wide|parked_in_the_gate' -- crates`.
- Waits and sleepers: `git grep -nE 'wait_ms|sleepers\(\)' -- crates/acquisition-daemon/src`.
- Journal readers: `git grep -n 'wait_ms' -- crates/acquisition-client/tests crates/acquisition-cli/tests crates/acquisition-verbs/tests tools`.
- `git grep -n in_flight -- crates`; `grep -nE 'gate|limiter|choke' .cargo/mutants.toml tools/arch-check-breakers.sh`.

## Done when

- C222 loses `Unbuilt`, pinned by `c222_` tests; the registry reads as
  decision 10 says.
- At the limiter: a busy lane refuses, another admits, a report moving
  a route onto a busy lane makes it busy and frees the old, a
  withdrawn send is no send, a start 199 ms after another waits 1 ms.
- At a scripted transport: a second send on a lane reaches the
  transport only after the first's body completes; two lanes' sends
  both reach it, 200 ms apart; P1's moved route holds its new lane
  until its body ends; the next send on a lane meets a 401's cleared
  token, a met ceiling and a closure its predecessor's answer made.
- Every journal line has `start`; decision 8's checks run on every
  journal.
- Each literal wait the diff changes moves by what the spacing
  explains; the report counts them.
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
