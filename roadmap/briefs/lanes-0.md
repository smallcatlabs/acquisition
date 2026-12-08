# lanes-0 — The model: six questions asked of the design before it is built

## Goal

Before any step of `lanes-design.md` is built, its rules are a model
that a checker has searched and Rust functions that a search has run,
and `audits/lanes-2026-12/README.md` answers the six questions below,
each beside the command that shows it. No production code changes.
The work is exploratory: what it finds decides how far it goes.

## Inputs

- `lanes-design.md`: the seven rules and the owner's rulings.
- The server as the record knows it: N5 (the header contract), N6
  (same-name policies share counters), N11 to N13 (the timing
  buckets), N25 (a report counts its own request), N31 (the boundary
  reading is a model choice), N23 (another client's hits), N35 (an
  answer with no headers), N48 (Cloudflare's `Retry-After`).
- What the tree already does: `gate/tests/explore.rs` (a search of
  every event sequence to a depth, against a model of its own) and
  `audits/hindsight-2026-12/poc/mock_ggg.py` (a server that counts in
  buckets).
- The designer's predictions, written before anything ran. The record
  keeps each word for word beside what was found:
  - P1. Question 1 holds but for the two cases rule 1 names, a route
    joining a lane late and another client's hit, one hit over each.
  - P2. The checker finds at least one sequence that changes a rule's
    wording, most likely in the trial after a restart.
  - P3. One send in flight per lane is needed for the order of
    reports and not for the count. The one-second buffer over the
    bucket is needed by nothing in the model. No question needs the
    spacing: what it bounds is outside the model.
  - P4. Burst-then-stall is within one bucket's padding of the most
    any rule can send, and even pacing is no faster under the
    adversarial reading, against N26's note.
- CI: each gate's last run on `main` (`gh run list`), at the commit.

## The six questions

1. **Never over.** Against a server that counts each window in
   buckets by the adversarial reading, with another client's hits, a
   send lost or answered with no report, and a route joining a lane
   late: do the daemon's own sends ever take a window past its limit
   less the foreign hits last reported? Where they can, how many
   hits, and by which sequence.
2. **Closures.** Does a send of a closure's scope ever start while it
   stands, or a second trial beside the first, with a crash, a
   restart or an unreadable file at any instant? Ruling 6's one send
   is the only exception allowed.
3. **No wedge.** With a server that in time answers 2xx, is every
   waiting job in time sent? Every closure ends, every lane admits
   again, a trial that is lost, cancelled or cut by a crash frees its
   scope, and the token's lane holds no other lane for ever.
4. **Jobs.** With a job running only at the wire and a crash at any
   instant: is a job ever lost, is one never marked running ever
   sent, and how many times can one job's request go out.
5. **Which guards are needed.** For each of these, taken out of the
   model alone: one send in flight per lane; the 60 s wait of a lane
   no report has reached; the single trial; the one-second buffer;
   the ladder's 60 s; the doubling; the spacing. Which question
   breaks, by which sequence, or that none does.
6. **Tightness.** Under the same server, the most sends an hour any
   rule can make safely on the policies the ledger records, how far
   today's burst-then-stall is from it, and what even pacing gives.

Beside the answers the record lists the model's assumptions about the
server, each with its claim or the words "a model choice", and says
which the journals' replay tested.

## Decisions

- **Three instruments, in this order.** A TLA+ model, checked by TLC,
  for questions 2 to 5. Then rules 1, 3 and 4 as pure Rust functions,
  searched over every event sequence to a depth as the gate's search
  is, with property tests, for questions 1 and 6. Then the replay:
  before each send in a recorded journal (`find runs -name
  sends.jsonl`; the owner's own are his to hand over) the model's
  count is one less than its reply reported.
- **A prover is a later decision.** Lean, or a prover of Rust, is
  weighed only where a question needs every limit and window size and
  the search cannot give it; the session says so at a checkpoint and
  the owner decides.
- **Three roles, none judging its own work.** A modeller writes the
  model from the two briefs alone. An attacker of another model
  family, where one is installed, adds what the world can do: a
  crash, a lost answer, a foreign hit, a clock that jumps when a
  laptop sleeps, an unreadable file. A porter writes the Rust.
- **Small constants, each stated.** Limits of two or three, two
  windows, two lanes and the token's, two or three jobs, time in
  ticks. The record says of each bound what it could hide.
- **Checkpoints, no deadline** (C181, a date is advisory). After each
  question the session tells the owner what it found and what it
  would do next, and he ends or turns the work at any of them. It
  goes on while a round finds a hole in a rule, takes out a guard or
  settles an assumption, and after two rounds that do none of those
  it says so.
- **A finding changes the design brief.** A sequence that breaks a
  rule is kept as a file and brought as a change to that rule: the
  owner's where it touches a ruling of his, the session's otherwise.
- **The tools stay outside the tree's build.** TLC is fetched to the
  session's scratch, its version and hash recorded; the Rust is a
  crate of its own under the record's directory, no member of the
  workspace, built in scratch. No stage of the gate changes.
- **The count stays here**, by a session that did not write the
  design: `python3 -I audits/simpler-daemon-2026-12/lines.py ranges`
  over a sweep of what goes, beside an estimate of what is written.

## Find first

- `git grep -n 'halted()\|Halted\|Parked\|turned_away\|reset_tripwire\|verify_state' -- crates`:
  where a stop is asked, carried or cleared.
- `git grep -n -i 'probe\|degrad\|StaleBearer\|assume_counted\|note_lost_send\|keep_protocol_body\|rekey' -- crates/acquisition-daemon/src`:
  the probe as a job, and the patches rules 1, 6 and 7 replace.
- `java -version`, and the current release of TLC and of each prover
  the session weighs, read at its source before any is relied on.

## Done when

- The record answers each question it reached, with its command, its
  bounds and each breaking sequence as a file, and names each
  question it did not reach and why.
- Each prediction stands beside what was found.
- A finding that changes a rule is a commit of its own to
  `lanes-design.md`, with the owner's word where the rule is his.
- The model, the Rust and the scripts are under
  `audits/lanes-2026-12/`, and the gate is green on the step's tree.

## Not in scope

- Production code, and any dependency or stage of the gate.
- Anything sent to GGG: every `acq` is in a mock world.
- A model of sessions, the keyring or logins.
- A proof kept current with the code: the search in Rust is what a
  later step carries into the gate.

## Rules

`TEMPLATE.md`. The record is reviewed cold once (C175, what is
reviewed) before a step builds on it.

## Report

`TEMPLATE.md`, and the checkpoints above.
