# hindsight-4-design — Sending with no daemon

The design of stage 4 of `roadmap/briefs/hindsight.md`, in its third
form. **It is not built and will not be.** The owner chose the daemon
on 2026-12-05 ("The choice", near the end), and this paper is the
record of what was designed, measured and read on the way there. A
programme that follows keeps the daemon and looks for a much simpler
one; what it takes from here is listed in `hindsight.md`.

**Where it stands.** Two earlier forms were attacked from outside and
the lead stopped the stage (`14a4b2e4`, which holds both forms' last
text and what each attack found). The owner reopened it on 2026-12-03:
the code a separate process costs is worth another look, and what is
defended against is bugs and network hiccups, weighed by how likely
they are, not an adversary who kills at a chosen instant. This form is
the lead's alone, from that conversation. It was examined from
outside once by that standard, and the last section says what that
changed.

## What the first two forms got wrong

They shared the limiter's history among processes and had the next
process reason from records about what a dead one did: its
reservation, the age of its hit, its probe, its refresh. A write and a
send cannot be made one act, so every attack found another instant the
records missed. Seventeen findings, most of them that one fault.

The daemon never reasons that way. When one lifetime ends and another
begins it forgets the history and asks GGG, and that contract is
pinned and has been reviewed many times.

## The principle

**A sender's knowledge of GGG is inherited whole from a clean
hand-over, or learned again as a restarted daemon learns it. It is
never rebuilt from records.**

So there is one new thing to get right, the clean hand-over, and it
has no ambiguity in it: nothing is in flight when it happens.

## A lifetime, without a process

A lifetime is a chain of clean hand-overs. It ends, and the next
sender starts a new one, when any of these holds:

- the last holder did not hand over (it died mid-hold);
- the machine has booted since;
- the lock's file names a holder the hand-over does not: each sender
  reads the pid it finds there, under the lock and before writing its
  own, and a daemon of any build writes its pid there too;
- the hand-over is in a form this build does not know.

Silence ends none. A daemon lives while anything is connected to it,
however long nothing is sent, so a timer would probe more than the
daemon does; and GGG's word is one HEAD as an application boots
(N16), which fewer lifetimes serve better.

**An interrupt is no death.** A sender told to stop (Ctrl-C, a
hangup, a terminate) takes no more work, finishes the send it has
admitted, records it and hands over, inside a bound, as the daemon
drains (C133). Only a kill, a crash or a loss of power leaves `held`.

**What a new lifetime restarts is the knowledge of GGG, and nothing
else.** An empty history, a probe owed on each route that takes one
(C159, C32), a new session at GGG: the daemon's start, by the same
code. It does not restart the work. A daemon's start judges every
open row, because every other owner of work died with it; here the
other frontends are alive. One row at most is found running under a
free lock, the dead holder's, and it alone is judged by
`restore_jobs`' rule for a running row. Every other row, a login's
profile fetch among them, is its owner's still.

## The pieces

- **The lock**, as it is: `ggg.lock` an OS user (C132), `daemon.lock`
  a mock world (C83). Taken for each send, never across a wait.
- **The hand-over**, new: one file beside the lock, replaced whole.
  It is everything a daemon holds in memory about GGG, as one value
  of one type that stage 3's crate writes and reads, so nothing is
  listed and nothing can be left off the list: the limiter, the rails
  with their streaks and counts and the knobs they were started
  under, GGG's anonymous session (N61; C205 amended, on disk). Beside
  it: the boot it was written in, a time on a clock that counts
  through a suspend, the pid that wrote it, and one word, `held` or
  `handed over`.
- **What already crosses a restart, unchanged in place and form:**
  the block and the trip (`rails.json`), the fault marker (C134), the
  jobs table, the keyring's item an account (both tokens, C135).

A hold: take the lock; read the hand-over and decide whether the
lifetime goes on; read the block; write `held`; send, by the choke
point, and take the body; fold the answer; record the body and
conclude the row; write the state and `handed over`; release. A hold
that ends any other way leaves `held`, and the next sender starts a
lifetime. Nothing needs syncing to disk for this: a loss of power is
a boot, and a boot is a new lifetime.

**An old daemon and a new sender** share the lock, the marks, the
jobs and the keyring, since none of those changes; the daemon's pid
in the lock's file ends the new sender's lifetime, and a daemon
starts its own as always.

**Tokens.** A process reads an account's item once before its first
hold, so a keychain prompt holds no lock. A refresh is under the
lock: read the item again, refresh if it is still near expiry, save
before release. A logout takes the lock. One record, so no two can
disagree; a death between GGG's answer and the save costs a login, as
it does a daemon, and a save the keyring refuses says so and costs
one too. No token is in any file and no lease limits an agent's
session.

**The halt after Cloudflare's 5xx** lasts an hour or until
`reset-tripwire`, in the hand-over, where a daemon's lasted until it
idled out.

**Work.** The jobs table stays, and with it every stored job: a row
outlives the process that made it, a restart and a boot, as it does
today. What goes is only a process that is always there to send it.
A process that waits on work sends it; a resident frontend sends
while it lives; `submit` alone sends nothing (the owner, 2026-12-03).
That was his answer for a design with no daemon, to whether it gave
up jobs that outlive a restart. It decides nothing for a daemon that
stays: whether such a daemon keeps its queue on disk or in memory is
open, and his to rule (2026-12-05).

**A frontend with no face** (the owner's idea, 2026-12-03): a verb
that stays and sends whatever the table holds, for a refresh of ten
hours or an agent whose call timed out. It is one more frontend, the
loop every waiting frontend already runs with no job of its own to
wait for: no socket, no protocol, never started for anyone, never
the only sender, and nothing fails for want of it. It keeps its
connection to GGG while it lives. What it asks of the design is the
rule the two racing applies already ask: a row is claimed under the
lock before it is sent, and a dead claimant's row is free.

## The keychain on macOS

Already measured (`RUN-LEDGER.md`, 2026-09-12 and 2026-10-15): an
item trusts a program by its designated requirement, the prompt comes
once an item for each requirement it does not yet trust, and a
release's requirement is its identifier and team, so a rebuilt
`acqd` is not asked again. Each prompt wants the login password; three
accounts held a first start 34 seconds.

Three programs under three identifiers would be three prompts an
account, once. Signed under one identifier they carry one
requirement, and the keychain cannot tell one from a rebuild of
another: no code is consolidated, and an item that trusts `acqd`
today asks nothing at the flip. Measured on the owner's Mac
(`audits/hindsight-2026-12/poc/keychain`, 2026-12-03): a second
program of other code and another hash, signed by the team under the
first's identifier, read the first's item in 8 ms with no prompt, and
did so as another program's child; the same code under another
identifier was asked. Every program that reads the keychain is
therefore signed under one identifier, `com.smallcatlabs.acqd`.

One cost: over ssh the keychain refuses everything ("User interaction
is not allowed"), so a frontend started from an ssh session on a Mac
keeps no token. A daemon started from one cannot either; what goes is
joining, over ssh, a daemon a person started at the screen.

## What goes and what stays

Goes: the socket and the pipe, the protocol and its client, the lazy
start and its races, the handshake and replacement, the idle exit and
the drain. Stays: the limiter, the rails, the grants, the routes, the
jobs table and the restart's rules, moved into a crate the frontends
link (stage 3).

**Measured** (2026-12-03, lines before a file's test module): the
files that go hold 7,207 production lines, the client 3,285, the
protocol 1,667, the daemon's server side 2,255. Not all of it goes:
`start.rs` also builds the rails and runs the restore, and the law
names some of the protocol's types. The audit's 10,000 counted the
queue, which this form keeps. What moves into the crate is about
11,750 by the reader's count below. The tests that go are not counted yet.

## What the daemon holds, read from its code

The claim that the hand-over is one value was put to the code by a
reader (2026-12-03). It holds: everything the daemon knows of GGG is
plain data behind three locks, the limiter's, the rails' and the
session's, and no running timer carries a meaning the data lacks. A
cooldown, a hold, a closure and a token's expiry are each a deadline
read when asked. Between two sends, with one send a hold, all of it
is still. What the reading found the design had not said:

- **The value is to be made.** Five of its fields are instants, two
  past and three deadlines to come, and none can be written as it
  is. The rails' state mixes what is handed over, what `rails.json`
  already keeps and what is one process's own.
- **The 5xx halt keeps no time**, only its cause. "An hour" needs one.
- **Every write to that state takes the lock**, not a send's alone:
  `reset-tripwire`, a login's completion, a route degraded with
  nothing sent.
- **Two things a process keeps to itself today:** that a probe is
  already queued (a row a restore drops), and that a write to the
  queue failed, after which a daemon dispatches nothing. Both are the
  jobs table's, with the two still to draw below.
- **The knobs** are each process's environment, and one decides
  whether a recorded trip is honoured. Which wins when two processes
  disagree is not said.
- **A connection a process.** A daemon keeps its connections to GGG;
  a short-lived frontend opens one, with its handshake, each time it
  runs. Nothing GGG has said bears on it, and nothing here measures
  it.
- **The mock world.** The mock GGG runs inside the daemon, with its
  windows, its issued codes and its sessions in memory. With no
  daemon each process would start its own, empty, and no mock world
  would count across processes as GGG does. Every test and every
  agent's shell is a mock world. To draw before stage 3: the mock's
  state as a file under the world's lock, or the mock as a process a
  harness starts.

## The seventeen findings, under this form

- **Gone with the shared history:** the stepped clock, the ledger's
  durability, the reservation and when it is retired, the hit that
  looks old, the probe rules, the probe killed by its answer.
- **Gone with the lease:** a spent token presented again, the
  credential lock's order, a save after a logout.
- **Gone with the unchanged files:** the two backends' holds, the
  fence.
- **As the daemon is today:** a block's verdict lost to a kill; GGG
  still serving a dead sender's request; the 5xx halt ending with the
  lifetime.
- **Still to draw:** two applies racing for one target, and a
  parent's own outcome, both in the jobs table and neither GGG's
  concern.
- **Accepted by the owner:** unattended work.

## Least sure, and what would settle each

1. **A boot's identity and the clock, on three platforms.** Mostly
   settled, below. Never run: a sleep on Windows, and a suspend and a
   restart on Linux, each resting on its vendor's documentation. No
   longer owed (2026-12-05): no hand-over will read a clock, and the
   Linux guest the readings waited for need not be made.
2. **One lock held through a body and its ingest**, which holds every
   account's sends where the gate today holds to the body's end.
   Settled on Linux, below; a disk slower than an NVMe is not.
3. **The keychain under one identifier.** Settled on the owner's
   Mac, above. An agent host's real process was not the parent in the
   test, another program was.
4. **What stops a process on Windows**, where a host's timeout is a
   kill and nothing like an interrupt reaches a child: how often a
   stop lands inside a hold there, each one a HEAD and one row
   judged. Never counted, and no longer owed (2026-12-05).

**Settled on Linux: the hand-over under kills**
(`audits/hindsight-2026-12/poc/handover`, 392 lines of Rust, one
route, run by the lead on 2026-12-03). Against the mock that counts
in GGG's buckets, three runs of twelve processes: six kills and six
interrupts, each proved to land with a response in flight; 229 GETs,
no violation, 30 of 30 in the worst window; nine lifetimes, the
three first and one after each kill, none after an interrupt, and
nine HEADs. A process that takes the lock as a daemon does and sends
past the hand-over ends the lifetime after it. The arms with a
defect: no padding of the bucket, three violations; a `held`
hand-over trusted, so no probe after a kill, one violation in three
random runs and three in three where the killed GET is the one that
fills a window, which the design's arm passes each time. What the
random runs show is that a kill leaves the next sender one hit short
and the next answer's headers correct it: the probe is owed only for
the send that filled a window.

**Settled on Linux: the block, the token and a second route under
kills** (the same prototype grown to 678 lines; six predictions
written first; the lead's own run on 2026-12-03, 217 s, every kill
and pause proved to land, every control arm failing as it must).

- *The block.* When the process that receives a block lives, the
  mock receives nothing after it: 0 in two runs, with kills around
  it. Killed between the answer and the mark, exactly one more
  request reaches the block, the next sender's, which then marks it:
  1 and 1. A daemon that crashes there sends the same one.
- *The rotating token.* With the item read again under the lock, no
  spent token is presented in any run, kills and interrupts
  included: 0 across 37 processes. A kill between the token
  endpoint's rotation and the save costs one spent token and a
  login, then nothing more is sent: 1 and 1, reached two ways.
  Without the re-read a spent token is presented with no kill at all.
- *Two routes.* No violation on either; each lifetime probes each
  route it uses once: 6 lifetimes, 12 HEADs.
- *A kill between the lock and `held`.* The next sender inherits and
  no lifetime starts: 8 kills, 2 lifetimes in 2 runs, both firsts.

What the building decided that this paper had not said:

- A sender writes its pid to the lock's file after `held`, not as it
  takes the lock. As first built the prediction above failed: a kill
  in that gap read as another holder and cost a probe.
- A hold that sends nothing writes nothing.
- A refresh is a send, under `held`. The gap that costs a login
  opens when GGG rotates, before its answer arrives.
- The margin before expiry at which a token is refreshed is one
  constant for every build that shares an item, or one build
  presents a token another has had revoked.

Not shown: the rails' streaks and the 5xx halt, the jobs, a logout,
a save the keyring refuses, two accounts, a boot, another platform.

**Settled on Linux: the ingest under the lock**
(`audits/hindsight-2026-12/poc/ingest`, run by the lead on
2026-12-03, an NVMe under btrfs, a warm cache). The prediction,
written first, was a record well under 50 ms that does not grow with
the store. `Store::record` of a tab of 100 items into a store of
113,000: a median of 3.4 ms unchanged and 5.2 ms with every item
changed, 13.4 ms at worst. A full quad tab of 576 items: 17 to 32 ms,
40.5 ms at worst. From 22,600 items to 113,000 the medians move by a
third at most: the cost is the tab's, not the store's. A process that
opens the store, records one tab and closes it spends 10 ms.
Beside a round trip to GGG that is a few parts in a hundred of a
hold. A cold cache made a first record 13 to 36 ms.

**Mostly settled: the clock and the boot**
(`audits/hindsight-2026-12/poc/bootclock`, no dependency, run by the
lead on 2026-12-03 on a Windows 11 guest and the owner's Mac). What
is required is less than the first doubt asked. The daemon's clock
(`Instant`) stops through a suspend on Linux and macOS, so a daemon
that sleeps with its laptop takes old hits for young and waits longer
than it must, which wrongs nobody. And a clock that counts from boot
errs the same way across a boot nobody noticed: the elapsed time
comes out short by the gap between the boots, or negative, which is
itself the sign of one. So the hand-over's reading needs only never
to run ahead of real time, and a boot's identity is for one case: a
loss of power, after which the file may be older than the last sends.
Counting through a suspend is wanted, since the state outlives a
night's sleep that a daemon would have idled out of.

- **macOS:** the continuous clock counts a sleep (13.4 hours ahead of
  `Instant`'s clock after 24 days up); `CLOCK_MONOTONIC` there is the
  wall clock less the boot time and is not wanted. The boot's uuid is
  `kern.bootsessionuuid`: a restart changed it and started every
  clock again.
- **Windows:** a restart starts every clock again and steps a boot
  counter in the registry by one. The kernel's boot time is no
  identity: it moved an hour when the wall clock was stepped. A sleep
  hung the guest on waking and was not measured; hibernation and fast
  startup the guest does not offer.
- **Linux:** `boot_id` and `CLOCK_BOOTTIME`, as the prototype reads
  them; not run through a suspend or a restart.

## Ruled by the owner: who may start real sending

Today a person starts a real daemon from a terminal (C88) and an
agent can only join one that is running. With no daemon an agent's
process that can read the keyring could send on its own. The owner,
2026-12-03 (#458): "No checkpoint for real sends for now. as long as
we have sufficient confidence in our ability to avoid rate limit
violations and handle them appropriately when we do, the well
designed, tested, and verified rate limiting protects us."

So no mark and no gate: a process that holds the lock and the tokens
sends, and what protects GGG is the limiter and the rails. It makes
that confidence the flip's condition, and C88 is amended by ruling at
stage 5. It rules the product. The rule for a session building it
stands: every `acq` an agent runs here is in a mock world.

**Extended to the daemon that stays** (the owner's word, carried to
the lead on 2026-12-05 in a message he sent from another of his
sessions). The ruling above was given for a design with no daemon,
and he now holds it for the daemon too: he wants no rule about who
may start real sending. Logging in is the person's act of consent,
and after it any frontend, the MCP among them, may start a real
daemon; the limiter and the rails are what protect GGG. With it he
accepted one condition: the rule that every `acq` a building session
runs is in a mock world stands, and the programme that follows is to
find a guard for it in the structure, one that does not lean on the
terminal check.

Nothing is changed by this record. No code moves and no ruling is
amended here: the terminal check (C88) and the MCP's spawn rule (C13)
stand as written until the following programme amends them, in the
step that removes what they describe. Until then an agent's shell
starts no real daemon and `acq-mcp` starts none in real mode. The
work's home is #458, closed on 2026-12-03 when the first ruling was
recorded and opened again at this close.

## The engine and its shell

Stage 3 was to lift the law out of the daemon's crate. Two readings
of the code (2026-12-03) say the cut is on the other side.

**Lifting the law is no move.** The choke point and the token code
name each other; the limiter's 4,900 lines of tests hang on the mock
and on seams a crate's boundary hides; a dozen rulings and four of
the architecture's checks name the files by path. Followed to where
a frontend could use it, the lift moves five lines in six of the
crate.

The owner had agreed to this step on 2026-12-03, before the reading:
"i agree with you ridea to lift the rate limiting into it's own
library". The lead had called it worth doing either way and the
truest test of whether the state is one value. The reading came
after, and the step is set aside with the rest (2026-12-05). Its
evidence, under `crates/acquisition-daemon/src/`, lines as at
`b4e43fc5`:

- *The cycle.* The choke point's `Bearer` trait names
  `crate::auth::Secret` (`ratelimit/choke.rs:35,37`) and its sends
  call `Secret::authorize` (`choke.rs:674,1163`); `auth.rs:15`
  imports `ChokePoint`, `SendError` and `Wanted` to send its token
  requests. Two modules of one crate may name each other, and two
  crates may not. Moving `Secret` across with the choke point is no
  way out: `auth.rs` reads a token's text through `expose`
  (`auth.rs:62`), private to that file, and a public one ends the
  property that one file alone reads a token, which invariant 5's
  tests there pin. Every other production import of the set points
  inside it, or at the protocol, the store or the transport.
- *The tests.* `ratelimit/tests/spec.rs`, 4,871 lines, is a child
  module of `ratelimit` and goes where the choke point goes. It
  drives the mock (`crate::mockggg`, at `:94`, `:2809`, `:3057`),
  the test transport and its parking clock (`:16`, `:17`), the rails
  and the token code. The seams the daemon's builder and its tests
  reach are `#[cfg(test)]` items (`ChokePoint::with_transport`,
  `choke.rs:286`; `carried_by`, `:298`; `eta_for`, `:438`;
  `PACING_FLOOR`, `ratelimit.rs:53`), and such an item is not there
  for another crate. The usual remedy, a cargo feature for test
  support, gives the test build another feature graph than the plain
  build's, so a test run writes another `acqd`: the gate's `features`
  stage refuses it, for what its `artifacts` stage holds, that a
  test run leaves the executables the plain build writes (C84, the
  artifact mismatch; `tools/gate.sh`).
- *The routes.* `daemon/routes.rs` is one `impl Daemon`, so its
  tables are rewritten as free items, not moved.
- *The names.* About a dozen rulings' *Pinned* lines, and checks 5,
  11, 12 and 15 of `tools/arch-check.sh`, name these files by path
  (the reader's count; the lead did not recount it).
- *The size.* Followed through, about 11,750 lines move and about
  2,255 stay.

**The crate is already the library.** It is an engine (the `Daemon`
value and all it needs, about 15,000 lines) and a shell (the socket,
the frames, the connection loop, the idle exit, start-up: about
2,000 to delete and 400 to rewrite). The engine names the shell in
seven small places. A request is a function, `handle_request`, from
the protocol's `Request` to its `Response`, and it takes nothing
from a connection. The daemon's own tests run the engine in the
caller's process with no socket, for every request kind: about 240
tests. The client has one seam where a request goes out. Deleted
with the shell would be about 5,600 production lines (the client's
3,200, the shell's 2,000, the protocol's wire 400) and about 5,700
lines of tests that are the shell's alone.

The seven places the engine names its shell, each small (paths under
`crates/acquisition-daemon/src/`, lines as at `b4e43fc5`, with the
reader's word on how each would turn round):

1. `daemon/queue.rs:1223`: a submit calls `refuse_while_stopping`
   (`daemon/server.rs:575`), which reads `exit.begun()` and also
   `connections.claimed()`, the idle exit's claim (`server.rs:578`).
   The engine would own a "stopping" flag that the shell's claim
   sets.
2. `daemon/queue.rs:1238` and `daemon/entry.rs:223` call
   `mark_activity` (`daemon.rs:1616`), a stamp only the idle verdict
   reads. Dropped, or a hook.
3. `daemon/dispatch.rs:69` and `:195` read `self.exit.begun()`.
   `Exit` (`daemon.rs:239`) also carries the thread that ends the
   process at the drain's bound and the channel to the life's
   driver. Split into the engine's bit and the shell's rest.
4. `daemon/queue.rs:264`: the fault marker has no path unless the
   daemon has a world, and `Builder::world` (`daemon.rs:1277`) sets
   the world, the store's folder and the socket together and asks
   for a `BoundSocket`. The door binds a real listener only to have
   a world (`daemon/tests/door.rs:870-876`).
5. `handle_request`'s two status answers read the shell's state:
   the idle knob (`server.rs:474`), the open connections (`:475`,
   `:507`) and the process's id (`:469`, `:502`). They are fields of
   the protocol's status.
6. `Daemon.socket_path` is an `Option<BoundSocket>`
   (`daemon.rs:1109`), a type of `endpoint.rs`; the exit removes the
   socket by it (`server.rs:671`, `start.rs:245`).
7. The rails' journal header names the executable's hash, set from
   the shell's artifact (`start.rs:468`).

Beside them: the engine has no public face. `Daemon::builder` and
`Builder` are private (`daemon.rs:1181`, `:1208`), its methods are
`pub(super)`, and the builder's transport knob exists only under
`#[cfg(test)]`. The shell reads the engine's shared fields directly,
not through methods.

**But the engine is written to be alone in its world**, and a second
one at the same time, which is what this paper's form asks for,
breaks it in these places, each read from the code:

- job ids are counted in memory and written by `INSERT OR REPLACE`:
  two engines overwrite each other's rows;
- a restore takes every open row for a dead owner's;
- the jobs are mirrored in memory, so one engine answers for
  another's with stale rows;
- `rails.json` is read once and written whole from memory: the second
  engine never sees the first's block, and its next write erases it;
- the gate and the limiter are a process's own (this paper's lock and
  hand-over);
- the tokens are read once and held (this paper's re-read);
- `accounts.json` is loaded, changed and saved with no lock between
  processes;
- the log and the journal are rotated by whoever starts.

The facts store alone is built for two writers. This form answered
three of the eight and left the jobs "to draw". Each of the others
is a place where a bug corrupts a record or sends twice.

## Three ways from here

The owner's to weigh. He chose the third on 2026-12-05 ("The
choice", below), and nothing was built on any of them.

1. **Many engines, as this paper has it.** Each frontend hosts one;
   the lock is per send; all eight places above are rewritten to
   read and write under it. Deletes the most, about 5,600 lines,
   adds the hand-over and the eight rewrites, and rests GGG's
   protection on a new mechanism.
2. **One engine at a time, hosted by a frontend.** The world's lock
   stays a lifetime's, as today, so every assumption above holds
   unchanged. The frontend that finds it free hosts the engine in
   its own process and listens; one that finds it held connects, as
   to a daemon; when a host ends, a connected frontend takes the
   lock and restores, by the restart's own code. A clean exit may
   leave the limiter's state for the next host, which then saves
   probes and protects nothing: left out, everything is still right.
   Deletes the second program, the lazy start, replacement and the
   idle exit, and keeps the socket and the protocol. The owner's
   frontend with no face is a host that stays. **Costed from the code
   since, and it is no simplification:** it deletes 1,700 to 2,000
   production lines and asks for 1,100 to 2,000 written (a host that
   lives inside a frontend, a new door, waits that resume across a
   takeover, a check of the engine's build), and one question decides
   its behaviour. If a one-shot `acq` may host, every command is a
   lifetime: a script of a hundred calls makes a hundred HEADs a
   route where the daemon's idle hour makes one, `league` is sent
   blind each time, and the takeover is a path walked daily. If it
   may not, this is the daemon with "start the host" where the lazy
   start was. What it showed is what the daemon's lifecycle is for:
   the idle hour is the limiter's memory between short runs, and
   replacement is how a fix to the engine reaches every frontend at
   once.
3. **The daemon as it is**, the hand-over's and the spike's findings
   kept for what they taught.

What the measurements of this day say for each: the hand-over holds
under kills, so the first is possible, and it alone keeps the
limiter's memory between short runs with no process to hold it; the
lines it saves have shrunk at each count, from 10,000 to 7,200 to
5,600 before what it adds; every reading has added to what it must
rewrite; and the second is a wash. So the choice is between the
first and the third.

### The choice

**The daemon stays** (the owner, carried to the lead on 2026-12-05 in
a message he sent from another of his sessions). The third way.
Stages 3 to 5 are not built, on this branch or any other.

His reasons, as that message gives them: the lead's recommendation,
next, and the other session's reading that the daemon's weight is in
its guarantees, not in its being a process. A programme that follows
this one keeps the daemon and investigates a much simpler one. That
session estimated such a daemon removes about half of "the 27,000
production lines of the daemon, client and protocol crates", and
said the figure is an estimate from file sizes, not a count. By the
lead's count at `b4e43fc5` the three crates hold about 22,600
production lines (the daemon 17,679, the client 3,295, the protocol
1,671: lines outside a test folder and before a file's own test
module) and 57,540 with their tests, so the half is of a smaller
number than the message had.

**What the lead recommended, and how it came there.** To keep the
daemon. Asked on 2026-12-03 whether the form was simpler, better
designed, faster and easier for agents, the lead had answered: simpler,
with the caveat that the guarantee becomes an agreement over a file;
a trade in design, background work lost for one program to ship;
about the same speed; easier to build and mixed to use; and "enough
to keep going", with the lift of the law first. That answer was
given at about 7,000 lines saved and before the code was read for
the cut. The reading superseded it. What the form saves shrank at
each count: 22,000 lines by the audit when the owner reopened it,
10,000 of them production; 7,207 production lines by the lead's
count of the files that go; 5,600 once the engine was told from its
shell. Against the 5,600 stand 1,700 to
3,100 lines to write, the lead's estimate and never measured, so the
net is 2,500 to 3,900 production lines. Its price is the eight
rewrites above, in how jobs, the safety marks, tokens and the
accounts' index are shared; the trials stand behind three of them
and nothing stands behind five. And what protects GGG would have
been a mechanism with a day of trials, where the daemon's has been
reviewed many times.

**"Let's see what the trial shows us before we make a decision"**
(the owner, 2026-12-03, who wished too for "some clean way to take
some of the best of both words"). The trial showed that the
mechanism can be built: all six predictions held and every control
failed as it must. The way between the two, the best of both, was
costed and is a wash. He then chose the daemon. The trial answered
whether the hand-over protects GGG under kills; what decided was the
cost of everything around it.

**The rulings the first way would have amended.** The four the lead
named while drawing it: C205 (GGG's anonymous session, kept in a
daemon's memory, would be on disk), C1 (the daemon its own artifact
and the only sender, the keyring and the transport linked by it
alone), C13 (the MCP never in one process with the daemon, never
starting one in real mode) and C88 (a person at a terminal starts a
real daemon). A report of the lead's called that the full list, and
it is not one: the registry was never swept. Of the cross-cutting
rulings alone, C2 (clients reach the daemon over IPC), C12 (a
frontend's two surfaces, one the protocol), C14 (the daemon the one
gate) and C34 (effects through the daemon) say the same and would
have been reworded; invariants 1 and 5 are pinned by checks that
name the daemon; and the rulings that are the shell's own (C84 the
handshake's two values, C27 a client that disappears, C133 the one
exit, among others) would have retired with it. None is amended:
the form is not built.

**No longer owed**, each closed by the choice: the suspend and the
restart on a Linux guest; a sleep on Windows; the count of how often
a stop on Windows lands inside a hold; and a measured count of what
the first way adds, which the 1,700 to 3,100 above stood in for.

**The outside examinations are kept whole**, since no test and no
fix carries what they found. Under `roadmap/reviews/`:
`hindsight-4-design-6b85dd1d.md` and `hindsight-4-design-1cd24d25.md`
(the attacks on the first two forms) and
`hindsight-4-design-9bc4d330.md` (the examination of this one), each
with its prompt beside it.

## What the examination changed

Codex, read-only, at `57ad6511` (its saved review is named by the
hash that commit had on the branch), by the owner's standard. It would
still keep the daemon. The lead checked its two claims about the code
(`Lock::acquire` overwrites the pid it found; the daemon's idle
verdict counts connections) and both hold.

- **Taken.** A restart of the limiter is not a recovery of the queue:
  `restore_jobs` assumes every owner of open work is dead, and here
  only one is. An interrupt mid-send became a death, a probe and the
  same GET again, daily for a script with a timeout: it is a drain
  now. The pid in the lock's file was already overwritten when read:
  it is read first. An hour's silence probed three times a day where
  a daemon with an agent attached probes once: the timer is gone.
  "The halts" left out the streaks and counts that lead to one: the
  hand-over is the whole value. A keychain prompt under the lock held
  every account: the first read is outside it.
- **Shared with the daemon, and left:** a block whose mark cannot be
  written to a full disk is unknown to the next process, as to a
  restarted daemon; a refresh whose answer is lost.
- **His to rule:** who may start real sending. Ruled since, above.
- **Not known then, and said so by the examiner too:** that one
  identifier makes three programs one to the keychain. Measured
  since: it does.
