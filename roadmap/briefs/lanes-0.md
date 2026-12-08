# lanes-0 — The model: six questions asked of the design before it is built

## Goal

Before any step of `lanes-design.md` is built, its rules are a model
that a checker has searched and Rust functions that a search has run,
and `audits/lanes-2026-12/README.md` answers the questions below,
each beside the command that shows it. The work is exploratory: what it finds decides how far it goes, and
what it leaves unanswered holds the steps resting on it.

## Inputs

- `lanes-design.md`: the seven rules and the owner's rulings.
- The server as the record knows it: N5 (the header contract), N6
  (same-name policies share counters), N11 to N13 (the timing
  buckets), N24 (a free HEAD), N25 (a report counts its own request),
  N31 (the boundary reading, a model choice), N23 (another client's
  hits), N35 (an answer with no headers), N48 (Cloudflare's
  `Retry-After`). The policies seen: `grep -n -E
  '[0-9]+:[0-9]+:[0-9]+' RUN-LEDGER.md`.
- In the tree: `gate/tests/explore.rs` (a search of every event
  sequence to a depth), `tools/tracer-verify.py` (a journal read by
  lifetime and window), `audits/hindsight-2026-12/poc/mock_ggg.py` (a
  server that counts in buckets).
- `audits/lanes-2026-12/PREDICTIONS.md`: the designer's predictions,
  committed before anything ran, and kept from the modeller and the
  attacker until the model is recorded.
- CI: `gh run list --branch main --workflow "Gate (Linux)" --limit
  1`, and the same for `Gate (Windows)`.

## The six questions

1. **Over, by how many.** Against a server that keeps its own and foreign
   arrivals apart in each window and counts in buckets by the
   adversarial reading, with a send lost or answered with no report
   and routes joining a lane late in either order of their reports:
   by how many hits can the daemon's own sends take a window past
   its limit less the foreign hits last reported, in which events,
   and by which sequence.
2. **Closures.** Does a send ever start under a closure the daemon
   has recorded, a second trial beside one recorded, or an answer
   that is not the trial's change a closure, with a crash or a
   restart at any instant? Against every answer the server gave,
   read or not: how many sends can start under a closure after a
   crash, a restart and a file that cannot be read (ruling 6).
3. **No wedge.** Is every job that stays eligible in time served?
   The record states what it assumes: time advances, an answer comes
   or its deadline passes, the server in time answers 2xx, a daemon
   that exited is started again while work waits, finitely many
   jobs.
4. **Jobs.** The row written running, the send on the wire and the
   row written with its outcome are three events, and a crash may
   fall between any two. Is a job ever lost, is one never written
   running ever sent, and how many times can one job's request reach
   the wire across restarts, counted apart from C26's re-sends.
5. **Which guards are needed.** Each taken out alone: one send in
   flight per lane; the 60 s wait of a lane no report has reached;
   the single trial; the one-second buffer; the ladder's 60 s; the
   doubling; the spacing. Each removal runs against the same
   properties in the instrument that holds them, at ticks that can
   tell the guard from its absence, with a sequence that reaches the
   guard: the breaking sequence, or "none within these bounds".
6. **Tightness.** For each policy seen, from an empty window and in
   a sustained hour, with the bucket's phase unknown to the client:
   what burst-then-stall (`next_safe_send`) sends, what even pacing
   sends, and the most any rule can. "The most" needs a safe schedule
   and a matching upper bound; without both the record gives the rate
   reached and the gap left.

The property is ruling 9's: questions 1 and 2 answer with a number
for each named event and what keeps it from repeating without bound.
The record lists the model's assumptions about the server, each with
its claim or "a model choice", and says which the replay tested.

## Decisions

- **Three instruments.** A TLA+ model checked by TLC for questions 2
  to 4. Rules 1, 3 and 4 as pure Rust functions, searched over every
  event sequence to a depth and property-tested, for questions 1 and
  6. Then the replay of recorded journals (`find runs -name
  sends.jsonl`, and any the owner hands over).
- **The replay says what it can see.** A journal line is written at
  an exchange's end with no start, and a report is a total. The
  record says which comparisons are exact, which bounded and which
  cannot be made, and its coverage.
- **A prover is a later decision.** Lean, or a prover of Rust, is
  weighed only where a question needs every limit and window size:
  said at a checkpoint, the owner's to decide.
- **Three roles, none judging its own work.** A modeller works from
  the two briefs, the claims above and the registry entries they
  cite. An attacker of another model family adds what the world can
  do: a crash, a lost answer, a foreign hit, a clock that jumps. A
  porter writes the Rust.
- **A breaking sequence is reproduced before it changes anything**,
  against the Rust functions and the server. A fault in the model is
  mended there. A fault in a rule changes `lanes-design.md`, the
  owner's where it touches his ruling.
- **Small constants**, each with what it could hide.
- **Checkpoints, no deadline** (C181, a date is advisory). After each
  question the session tells the owner what it found and what it
  would do next, and he ends or turns the work at any. After two
  rounds that find no hole, take out no guard and settle no
  assumption, it says so.
- **A question, a guard or an assumption may be loosened or restated**
  at a checkpoint, its reason recorded. The owner: "if we find that a
  question or constraint could be loosened or restated as we go, we
  are willing to consider it".
- **The tools stay outside the tree's build**: TLC and the crate as
  the record's two `README.md` name them.
- **The count is of concepts**, today's design beside this one, by a
  session that did not write it: kinds of stop, places a job is
  parked, paths that need an undo, files and marks on disk, duties
  several paths must each keep, rules a reader must hold: the
  owner's "complexity, understandability, and maintainability".
  Lines second: `python3 -I audits/simpler-daemon-2026-12/lines.py
  ranges <base> <sweep.tsv>`.

## Find first

Each hit classed by the behaviour that goes, not by the word:

- `git grep -n -E 'halted\(\)|Halted|Parked|turned_away|ResetTripwire|reset_tripwire|reset-tripwire|verify_state' -- crates`:
  where a stop is asked, carried or cleared.
- `git grep -n -E '"probe"|ensure_probe|Degraded|StaleBearer|assume_counted|note_lost_send|keep_protocol_body|rekey' -- crates`:
  the probe as a job, and what rules 1, 6 and 7 replace.

## Done when

- **Complete**: questions 1 to 4 are answered, each with its command,
  its bounds and any breaking sequence as a file; the replay's
  coverage and the count are recorded; each prediction stands beside
  what was found. Questions 5 and 6 are answered or named as not
  reached.
- **Stopped** short of that: the record says so, names each question
  unanswered and the steps of `lanes-design.md` it holds, unless the
  owner's word, quoted, changes that.
- The commit gives each result's command.
- The gate is green on the step's tree.

## Not in scope

- Production code; any dependency or stage of the gate.
- Anything sent to GGG; live evidence is the owner's.
- Sessions, the keyring, logins; the padding arithmetic and the
  header grammar, taken as they are.
- Where a closure of every lane is filed (#457): the model's file is
  readable, missing or unreadable.

## Rules

`TEMPLATE.md`. Its one cold review (C176, the count of reviews):
`roadmap/reviews/lanes-0-brief-9bf4734c.md`. The record is reviewed
cold once (C175, what is reviewed) before a step builds on it.

## Report

`TEMPLATE.md`, and the checkpoints above.
