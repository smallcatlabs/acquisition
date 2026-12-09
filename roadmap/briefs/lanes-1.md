# lanes-1 — The ladder: one rule for a block, a 429 and a run of failures

Builds #509: rule 4 of `lanes-design.md` and the owner's rulings 2, 5
to 8 and 11 there. Invariant 3's words wait on #511.

## Goal

Every stop GGG's answers cause is a closure, made, held and ended by
one type under one lock. Nothing is left for a person to clear, and
a block is as bounded as a 429.

## Inputs

- `lanes-design.md`, rule 4 with its table and "Decisions": the rule.
  C216 (the ladder) and C217 (its file, and a crash) state it,
  `Unbuilt`.
- `audits/lanes-2026-12/README.md`, "What each event costs" and "The
  guards shown needed"; `tla/README.md` there, sections 21 and 24.
- Held: invariants 1, 2, 4 and 5; `Verdict::of`; C24 (a dead grant's
  mark); C87 (a 401); C131 (a token 2xx keeps its tokens).
- CI at `82c9e98b1`: Gate (Linux) 48340052494 and Gate (Windows)
  48340052846, both `success`.

Drafts, recorded before the code in one commit that carries the
owner's words on #511:

- **C190 — Five failed answers in a row on a lane close it (C216, the ladder), and the run is the lifetime's.** A failed answer is a 5xx, Cloudflare's too, a 4xx of GGG's own other than 401 and 429, or no answer, on any method. Any other answer of GGG's own ends the run, and a block (C129, what a block is) neither joins nor ends it. Each job of a run fails. *Why:* as now, and: a 403 for a scope not granted would answer every job.
- C129, from "it admits no further send" to its *Why:*, becomes: "it
  closes every lane (C216, the ladder), and its job fails and is
  never sent again. Cloudflare's 5xx, by status alone (520-527, 530)
  or by a marker with no policy header, is no answer of GGG's own and
  joins its lane's run (C190, what a run counts)."
- C26: "the limiter's hold" becomes "its lane's closure", and "its
  route keeps C19's hold" becomes "its lane is closed all the same
  (C216, the ladder)".
- C25's third sentence becomes: "A halted daemon with only waiting
  jobs idles out, and the send ceiling, the one halt that is no exit,
  ends with the lifetime."
- C20: "and nothing is sent after it" becomes ": it closes every lane
  (C216, the ladder)". C19 loses its sentence on a landed 429. C24
  loses "with or without the tripwire". C211: "a closed route (C190,
  a route closes itself)" becomes "a closure's routes (C216, the
  ladder)".
- A *Pinned:* follows its tests in the commit that renames or retires
  them, and C216 and C217 lose `Unbuilt` there.

## Decisions

1. **One type, two calls, one lock.** A `Ladder` in a file of its own
   holds the closures and the runs behind one mutex. `admit(route)`
   answers how long to wait, or go, with a ticket naming the closures
   this send is the trial of. `answer(ticket, heard)` is the only
   other writer. Each writes the file inside the lock, synced, so
   C217's orders are the lock's. `rails.rs` keeps the journal, the
   ceiling, the exit's stop and the dead grant's mark.
2. **Admission is the last act before the transport**: where
   `acquire_send` and `acquire_head` check again under the permit,
   with no `.await` from there to `carry`'s call. The daemon's runtime
   is one thread (`start.rs`), so no answer enters between.
3. **A ticket dropped is an answer of nothing**: a deadline, a cut
   at the exit, a stale bearer after admission and a crash are one
   case.
4. **One table, one pure function.** The choke point says what it
   heard: a block, GGG's own or not, limited, a 2xx, failed, nothing.
   An answer may be two, as a 2xx that reports a restriction is. A
   function from a closure's kind and that to end, twice as long or
   again as long is rule 4's table, tested as one. Nothing else of the
   ladder reads a status or a method: a HEAD joins a run and may be a
   trial.
5. **A closure names routes, never a lane**: every lane, or the
   endpoint keys the limiter maps to the closing route's policy then,
   else the route alone. A run's key is `serial_key`. Nothing is
   rewritten when a report joins lanes. An every-lane closure's trial
   is the first send admitted after its end.
6. **A closure is a wait, where a closed route's is today**
   (`check`). `halted()` keeps the ceiling and the exit. The idle
   verdict (`judge`, `server.rs`) leaves out a job whose route is
   under a closure at the cap. A login is refused at its start under
   a closure over the token's route, in the closure's words: its code
   would not outlive the wait.
7. **The file is the world's rails state**, beside the dead grant's
   marks. An earlier build's trip, mark and closed routes are dropped
   unread, which costs what an unreadable file costs: one send a lane,
   and one refused refresh for each dead grant. An end read from it is
   at most the cap from now.
8. **What goes**, each by C154's line (the retirement rule): the
   block's mark, the unreachable-origin halt, the tripwire,
   `verify_state`, the limiter's 429 hold (the token floor's stays),
   and `reset-tripwire` in the daemon, the protocol, the
   client, the CLI and the store. A daemon started with
   `ACQ_TRIPWIRE` set logs that it arms nothing. The status gains
   `closures` in place of `tripwire_enabled` and `closed_routes`.
9. **The words.** The log has one line for a closure made, lengthened
   or ended: its kind, its routes or every lane, its length, when its
   trial goes. The journal line of an answer that made or lengthened
   one carries `closed`. One golden holds each wording.
10. **A driver stops by the journal.** `tracer-rung.sh` and
    `persist-check.sh` stop their daemon at the first line with a 429
    or `closed`, as `bucket-probe.py` judges lines now. The live-run
    skill says so, in the tripwire's place.

## Find first

- `git grep -n -E 'halted\(\)|Halted|Parked|turned_away|ResetTripwire|reset_tripwire|reset-tripwire|verify_state' -- crates`:
  each hit goes, or stays for the ceiling and the exit.
- `git grep -n -E 'closed_for|closed_routes|RouteClosure|ClosedRoute|closure_words|route_news|retry_hold|unreachable|[Tt]ripwire|tripped' -- crates`:
  what the ladder replaces, and its readers.
- `git grep -n -i -E 'tripwire|rails\.halted|closed_routes' -- tools .claude .cargo '*.md' ':!roadmap' ':!audits' ':!HISTORY.md' ':!RUN-LEDGER.md'`:
  the drivers, their breakers, the mutants' patterns, the documents.
- `python3 -I tools/bothy.py pack --path` over `rails.rs`,
  `ratelimit/choke.rs` and `daemon/tests/dispatch.rs`.
- `RailsState::write` (`acquisition-store/src/world.rs`): whether it
  syncs before its rename.

## Done when

- The drafts and invariant 3's words stand in a commit before the code.
- The wire table (`c158_the_wire_table_through_the_door`) holds rule
  4's by rows: what makes each kind, its first length, the trial alone
  in its scope, and a trial answered each of the three ways. A 2xx
  that reports a restriction keeps its body, its job done, and closes
  its lane.
- A block fails its job for good, nothing starts on any lane until
  its end, and a second lifetime holds it.
- A start over a file whose trial is out sends nothing until that
  closure has run again as long. Over a file that cannot be read it
  starts, logs and sends.
- A send that waits for its permit while another lane's block lands
  does not go.
- A daemon whose only work waits under closures at the cap idles out.
- The first three "Find first" commands print nothing that goes. The
  two drivers' `--mock` runs, `bucket-probe.py selftest` and each
  changed tool's breakers pass.
- The gate is green on the step's tree.

## Not in scope

- Rules 1 to 3 and 7: the gate, the spacing, the probe as a job and
  its cooldown, a send with no report. Step 2.
- Rules 5 and 6: where a job waits, a row found running, the stale
  bearer. Step 3.
- Where an every-lane closure is filed (#457); what a block is (#207).
- A live run: after step 2.

## Rules

`TEMPLATE.md`. The wire shapes that move are filed at the close as
taken under delegation (C179, what reaches him).

## Report

`TEMPLATE.md`.
