# lanes-1 — The ladder: one rule for a block, a 429 and a run of failures

Builds #509: rule 4 of `lanes-design.md` and its "Inputs" 2, 5, 6
and 11, the owner's rulings. Its 7 and 8 are #512.

## Goal

Every stop GGG's answers cause is a closure, made, held and ended by
one type under one lock, and no person clears one.

## Inputs

- `lanes-design.md`, rule 4 with its table and "Decisions". C216 (the
  ladder) and C217 (its file, and a crash) state it, `Unbuilt`.
- `audits/lanes-2026-12/README.md`: each event's cost, the guards
  needed; `tla/README.md` there, sections 21 and 24.
- Held: invariants 1, 2, 4 and 5; `Verdict::of`; C24 (a dead grant's
  mark); C87 (a 401); C131 (a token 2xx keeps its tokens).
- CI, by `gh run list --branch main --commit 82c9e98b1`: Gate (Linux)
  48340052494 and Gate (Windows) 48340052846, both `success`.

Drafts, recorded in one commit before the code:

- Invariant 3, ruled (#511: "For 511 I agree with option A."), after
  its headline: "The job a block answers is never sent again, and
  nothing is sent while the block's closure stands. When it ends, one
  send goes alone as the trial, and a trial blocked again closes it
  for twice as long, up to an hour. No person and no verb ends a
  closure, and it outlives the daemon." Then its last sentence.
- **C190 — Five failed answers in a row on a lane close it (C216, the ladder), and the run is the lifetime's.** A failed answer is a 5xx, Cloudflare's too, a 4xx of GGG's own other than 401 and 429, or no answer, on any method. Any other answer of GGG's own ends the run, and a block (C129, what a block is) neither joins nor ends it. Each job of a run fails. *Why:* as now, and: a 403 for a scope not granted would answer every job.
- C129, from "it admits no further send" to its *Why:*: "it closes
  every lane (C216, the ladder), and its job fails and is never sent
  again. Cloudflare's 5xx, by status alone (520-527, 530) or by a
  marker with no policy header, is no answer of GGG's own and joins
  its lane's run (C190, what a run counts)."
- C26, C25, C20 and C211 say a closure (C216, the ladder) where they
  say the limiter's hold, the block's mark, an unreachable origin or
  a closed route, and change nothing else. C19 loses its sentence on
  a landed 429.
- A *Pinned:* follows its tests in the commit that renames or retires
  them (C154, the retirement rule); C216 and C217 lose `Unbuilt`.

## Decisions

1. **One type, two calls, one lock.** A `Ladder` in a file of its own
   holds the closures and the runs behind one mutex. `admit(route)`
   answers wait this long, or go, with a ticket naming the closures
   the send is the trial of. `answer(ticket, heard)` is the only other
   writer: what an answer ends, lengthens and makes is one write.
2. **A send starts at `admit`'s return.** `acqd`'s runtime has several
   workers (`tokio::main`, `main.rs`), so only the lock orders a start
   and an answer: an answer taken first holds the send, and one taken
   after met a send started. The ticket rides in the send's permit,
   which `carry` requires, and no `.await` or I/O stands from
   `acquire_send`'s or `acquire_head`'s last check to `carry`'s call.
3. **A trial's ticket dropped is an answer of nothing**, as a crash
   is: a deadline, a cut at the exit, a stale bearer. Any other ticket
   dropped counts nothing.
4. **One table, one pure function.** The choke point says what it
   heard: a block, GGG's own or not, limited, a 2xx, failed, nothing.
   An answer may be two, as a 2xx that reports a restriction is. A
   function from a closure's kind and that to end, twice as long or
   again as long is rule 4's table, tested as one. No method is read:
   a HEAD joins a run and may be a trial.
5. **A closure names routes, never a lane**: every lane, or the
   endpoint keys the limiter maps to the closing route's policy then,
   else the route alone. A run's key is `serial_key`. An every-lane
   closure's trial is the first send admitted after its end.
6. **A closure is a wait, where a closed route's is today** (`check`);
   `halted()` keeps the trip, the ceiling and the exit. The idle
   verdict (`judge`, `server.rs`) leaves out a job whose route is
   under a closure at the cap. A login is refused at its start, in the
   closure's words, only while one over the token's route has not
   ended; after, the token's send is its trial.
7. **A file of its own**, beside the rails state in the world, its
   type the ladder's, written only when a closure or its trial
   changes. A trial whose write fails does not start, and asks again.
   An answer's write that fails is logged, and memory stands. An end
   read is at most the cap from now. The rails state keeps the trip
   and the dead grants, and drops an earlier build's mark and closed
   routes unread.
8. **What goes**, each by C154's line: the block's mark, the
   unreachable-origin halt, the closed routes, and the limiter's 429
   hold and its deadline from `restricted_secs` (the count's pacing
   and the token floor stay). `reset-tripwire` clears the trip alone
   and says so.
9. **The status** gains `closures` in place of `closed_routes`: each
   its kind, its routes (none: every lane), since when, how long,
   until when, whether its trial is out. `of_account` keeps one of
   every lane, or naming a route of the account or of no account. The
   log has one line for a closure made, lengthened or ended, each
   wording in one golden.

## Find first

- `git grep -n -E 'closed_for|closed_routes|RouteClosure|ClosedRoute|closure_words|route_news|retry_hold|restricted_secs|\.unreachable|_REMEDY' -- crates`:
  what the ladder replaces, and its readers.
- `git grep -n -E 'halted\(\)|Halted|reset_tripwire|RailsState' -- crates`:
  where a halt or the reset names the mark or a closed route.
- `grep -n -B2 -A8 rails .cargo/mutants.toml`: the globs a new file
  must join.
- `git grep -n -A30 'pub fn write' -- crates/acquisition-store/src/world.rs`:
  the write to copy, and whether it syncs before its rename.

## Done when

- The drafts stand in a commit before the code.
- The wire table (`c158_the_wire_table_through_the_door`) holds rule
  4's by rows: what makes each kind, its first length, the trial alone
  in its scope, a trial answered each of the three ways. A 2xx that
  reports a restriction keeps its body, its job done, and the trial
  goes at the closure's end, no other pacing in force. A block's trial
  answered a 429 of GGG's own opens the other lanes and closes its
  own, in a second lifetime too.
- A block's job, its row written, is never sent again, and no lane
  sends until the closure's end.
- A start over a file whose trial is out sends nothing until that
  closure has run again as long; over one that cannot be read it
  logs and sends. A trial whose write fails starts no transport.
- A send that waits for its permit while another lane's block lands
  does not go.
- Over an earlier build's rails state, its mark holds nothing and its
  dead grant stays dead.
- A daemon whose only work waits under closures at the cap idles out.
- `git grep -n -E 'closed_for|RouteClosure|ClosedRoute|retry_hold|_REMEDY' -- crates`
  prints nothing.
- The gate is green on the step's tree.

## Not in scope

- The tripwire, the reset verb, `verify_state`, the journal, the
  drivers and the live-run skill: #512.
- Rules 1 to 3 and 7 (the gate, the spacing, the probe as a job and
  its cooldown, a send with no report): step 2.
- Rules 5 and 6 (where a job waits, the stale bearer, a row found
  running): step 3. Until then a crash between a block's write and
  its job's row sends that job again.
- Logins, sessions and the keyring, but for decision 6's refusal.
- Where an every-lane closure is filed (#457); what a block is (#207).

## Rules

`TEMPLATE.md`. The wire shapes that move are filed at the close as
taken under delegation (C179, what reaches him). Its cold review:
`roadmap/reviews/lanes-1-brief-86fa862e6.md`.

## Report

`TEMPLATE.md`.
