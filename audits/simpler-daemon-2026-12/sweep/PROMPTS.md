# What each reader was told

Four readers ran at once, each a fresh agent of the session's own model
family with no account of the programme but its paper. Each was told to
read `RULES.md` first and whole, then given the text below, whose
starting points are shortened here to what they named. They wrote
their tables and notes in the session's scratch folder, and the files
were copied here unchanged but for that folder's path, which three
lines named. The "what stays" in each text is the session's reading of
the programme paper, so a row's class rests on it as much as on the
reader.

## Give-up 1

Your give-up is number 1 of `roadmap/briefs/simpler-daemon.md`: "A queue
that outlives the daemon". The proposal: the job queue is in memory
only. Today it persists (retired ruling C6: a `jobs` table in a
per-daemon `daemon.db`, written at every state change and read back at
start), an observer with no daemon reads the queue from the ledger on
disk (retired ruling C45), and a client reattaches by job id "answered
across daemon restarts" (C27's last clause; C27's rule that a client's
exit cancels nothing STAYS). What stays: jobs, their ids, states and
priorities in memory; parents and children; the facts store; the send
journal; the block and dead-grant marks; the account index; the keyring.

Starting points (verify, then go wider; these are where the thing is
made, not the whole reach): the brief's grep for `restore_jobs`,
`evict_tree` and `ended_elsewhere`; `bothy show C6` and `show C45` for
their holders; the store's side, `crates/acquisition-store/src/jobs.rs`
and whatever opens `daemon.db`; the frontends' offline ledger read in
the CLI and the verbs; `tools/persist-check.sh`. Rulings to read before
judging: C6, C45, C27, C50, C25, C83, C133 and C134 (they hand work to
C6's replay: note where, but the drain and the fault marker are other
readers'), and the not-doing line at `decisions/daemon.md:57`.

Take care over memory eviction (`evict_tree`, `tests/evict.rs`): decide
from the code whether it serves the stored queue or the in-memory one,
and class it accordingly. Also say, from the code, what today reads job
rows from disk while a daemon IS running, since that would need an
in-memory answer.

## Give-ups 2 and 4

Give-up 2, "A breaking body sent once, by a marker a job" (C134). Today:
a panic is logged through a handle that takes no lock, a marker names
the job it ran in, and the process aborts; the next lifetime fails that
job as faulted instead of replaying it, and a probe's marker also
closes its route for the cooldown. Proposed: a panic logs and aborts
(that STAYS), and a start after repeated crashes in a short time
refuses until a reset ("one breaker for every cause", which is not
built and not yours to design). So what goes is the per-job marker:
writing it, reading it at start, failing the marked job as faulted, the
faulted probe closing its route. C134's other half, "a listener failure
never ends the process", stays. Starting points: the brief's grep for
the marker; `bothy show C134`; the panic hook; a `Faulted` failure kind
in the protocol crate and its wire fixtures; how frontends word a
faulted job.

Give-up 4, "The bounded drain" (C133). Today the daemon has one exit
that every cause reaches: submits are refused as stopping; a job parked
before its send returns to waiting; the jobs past admission, the token
refreshes and a pending login have 15 s of wall-clock time to land and
be recorded; at the bound the drain ends; a second signal, or an exit
not gone 3 s past the bound, ends the process at once. Proposed: "A
stop finishes the one send in flight, records it and exits." This
give-up rests on give-up 6. What goes is the bound and what exists only
for it: the 15 s deadline and its timer, the hard-exit thread 3 s past
the bound, the second-signal path if it exists only for the bound, the
lifecycle machine's rows that exist for the bound (C157's `Life`
table). What stays: one exit path that every cause reaches, refusing
submits while stopping, a parked job returning to waiting (C25),
finishing and recording the send in flight, the idle exit (C3). Much of
this will be `may-stay`: say so rather than forcing rows into `goes`.
Starting points: the brief's grep for `begin_exit`; `bothy show C133`;
`crates/acquisition-cli/tests/daemon_signal_exit.rs`; the `Exit` type
in `daemon.rs`; the deadlines C137 names for the exit's drain; C148's
clauses about the drain waiting for a save in flight.

## Give-ups 3 and 7

Give-up 3, "Replacing a mismatched daemon whatever it is doing" (C10,
C84). Today: the handshake is single-version; a client uses a daemon
only when its provider and runtime identity match what it would itself
spawn; the identity is TWO values, the shared-contract revision and the
daemon artifact (C84), each reported by name on a mismatch; a use verb
may replace a mismatch, an observation verb never spawns or replaces,
and the MCP never replaces. Proposed: "One identity value. An idle
mismatch is stopped and replaced by any frontend; a busy one is an
error naming what it is doing." So what goes: the second identity value
and everything that exists to tell two apart, the replace of a BUSY
daemon, and a rule that some frontend may not replace an idle one. What
stays: a handshake, one identity, refusing to use a mismatched daemon,
replacing an idle one, an observer reporting absence and mismatch
distinctly unless the code shows that distinction exists only for the
two values. Much will be `may-stay`. Say, from the code, which of the
two values could be the one that stays and what each is computed from.
Starting points: `bothy show C10` and `show C84`; the client's
`door.rs`, `artifact.rs`, `locator.rs`; the daemon's `artifact.rs`; the
protocol's `build.rs` and `digest.rs`; the `c84_` tests of
`daemon_observe.rs` and the MCP's `daemon_status.rs`; `tools/gate.sh`'s
`artifacts` and `features` stages; `tools/release-smoke.sh`; C82, C86,
C147, C185.

Give-up 7, "A rule on who starts real sending" (C88's human, C13's
spawn rule, #458). Today: the real provider is the default and the mock
is opted into (THAT STAYS); the CLI spawns or replaces a real-mode
daemon only with a terminal on stderr; `acq-mcp` never spawns in real
mode. Proposed: no rule on who starts real sending; logging in is the
person's consent. The owner's condition, NOT yours to design: a
building session's mock world gets a structural guard that does not
rest on the terminal check. So what goes: the terminal check on a
real-mode spawn or replace, the MCP's refusal to spawn in real mode,
their refusal words and tests. What stays: provider selection, the
refusal of `ACQ_GGG` and of an unknown provider, the mock, login as a
person's act through a browser. Starting points: the `c88_` tests of
both `provider_default.rs`; the MCP's `ggg_refusal.rs` and
`plan_loop.rs`; the spawn policy in the client and in each frontend's
door; a grep for `terminal`, `is_terminal` and `ACQ_NO_SPAWN`; the
mock-session and live-run skills; `AGENTS.md`'s hard rules.

## Give-ups 5 and 6

Give-up 5, "The subscription" (C8, C85). Today the protocol has a
subscribe channel; a subscription has a connection of its own; events
are invalidation hints; a subscriber snapshots after subscribing and
after `resync_required` or a disconnect subscribes and snapshots again.
Proposed: "Frontends poll, as a job's wait already does." So what goes:
the `Subscribe` request and its response, the event types, the daemon's
subscriber bookkeeping and broadcast, the client's subscription
connection and its recovery, their wire fixtures and tests. C85's other
clauses STAY. A consumer of events does not go: it would be rewritten
to poll, so it is `may-stay`, and the notes must list EVERY consumer of
a subscription today, and say for each whether a polling read it could
use already exists. Starting points: a grep for `Subscribe`, `resync`
and `subscri`; `bothy show C8` and `show C85`;
`crates/acquisition-cli/tests/watch_recovery.rs`; the `c85_` tests of
the client's `contract.rs` (only those about a subscription go).

Give-up 6, "Two sends in flight" (C21, invariant 1). Today a global
gate (`SendGate`, `MAX_ACTUAL_SENDS` = 2) caps live sends from just
before dispatch until the body completes, with per-policy serialization
inside it. Proposed: one send on the wire at a time; "Only the wire is
serialized, never a wait". So what goes is whatever exists only because
the cap is more than one: read `gate.rs` whole and its tests and
decide, item by item, what a cap of exactly one makes meaningless and
what a baton still needs (a permit whose lifetime spans the send until
its body completes, held by OAuth sends too: invariant 1 STAYS, and so
does the limiter's arithmetic and every pacing table). Be conservative:
a gate that would become a smaller gate is `may-stay`. List every test,
anywhere under `crates/`, that asserts or needs TWO sends in flight at
once, with the assertion: the suite is run with the cap at 1 elsewhere
in this investigation and its failures are compared with your list.
Starting points: the brief's grep for `MAX_ACTUAL_SENDS`; `bothy show
C21`; a grep for `SendGate`, `occupancy` and `Permit`; appendix A of
`docs/design/network-ground-truth.md`; `.cargo/mutants.toml`;
`tools/arch-check.sh` check 15. Read C8, C85, C21, C22, C18, C33 and
invariant 1 before judging.
