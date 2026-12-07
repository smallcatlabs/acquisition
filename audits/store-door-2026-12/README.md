# The store as the door: the ground, 2026-12-06

The record of one read-only investigation: could frontends reach the
daemon through the store instead of its socket, and what would that
buy? Nothing here was built or run. The owner declined the proposal on
this record, as a "Not doing" line in `decisions/daemon.md`.

**Where the question came from.** A look at porting the daemon to
Faber (faberlang.dev), a language written for coding agents. At
v1.32.0 (`faberlang/faber@478022b`), Faber has:

- no task, select, channel, cancellation or destructor;
- no Unix socket, named pipe or keyring;
- no Windows build;
- no SQLite read API in its standard library.

Its leaves are blocking. The only daemon it could host is a sequential
loop that frontends reach through the database. That made "the store
as the door" the one design worth weighing for the Rust tree. The
other shapes that Faber pushes toward were already declined on
2026-12-05: sending with no daemon, and one send in flight. The
session sent the language's author a feature request for what a port
would need; it is not part of this tree.

**The tree.** Every count is of commit `0e01e843`.

**Who took the numbers.** One reader (Claude Opus 5.5) under a brief
from the session, read-only: no file edited, no test, gate, `acq` or
`acqd` run. It wrote its predictions before it measured anything. The
session checked three of its claims against the tree:

- the queue's single writer (`crates/acquisition-store/src/jobs.rs:16`);
- the whole-row upsert (`jobs.rs:286`);
- the sticky queue failure (`crates/acquisition-daemon/src/daemon/queue.rs:255`).

**The scripts.** They are in `sweep/`. Each takes
`audits/simpler-daemon-2026-12/lines.py` (byte-identical to the copy
the reader used) as its first argument:

| Script | What it does |
| --- | --- |
| `perfile.py` | prints lines per file by class |
| `items.py` | splits a rustfmt'd file into items |
| `touch.py` | lists the items that name a pattern |
| `testclass.py` | classifies test items |
| `tokio_uses.py` | lists the daemon's tokio uses |
| `size.py` | holds the hand-classified production ranges |

Their outputs are the `.tsv` files and `testclass.out`.
`issues_uniq.tsv` is the issue search below.

## The proposal

A. Frontends insert job rows into the store and read every job's
state and result from it. The socket goes, and with it:

- the frame readers;
- the Unix and pipe endpoints;
- the `hello` exchange;
- the per-connection server.

The daemon polls its queue table and stays the only sender.

B. A consequence to weigh: with no clients to serve, could the daemon
drop tokio, using blocking sender threads with whole-request timeouts
on the HTTP client?

## The predictions

Written before any measurement (`sweep/predictions.md`), then what was
found.

| Prediction | Found |
| --- | --- |
| P1. At least a third of the protocol's requests need a live answer from the daemon | Held: 10 of 19, and three more in part |
| P2. The socket door is under 15% of the daemon, client and protocol crates' production lines; outright deletion is under 8% of the seven crates' | First half not held: about 4,340 lines, 19%. Second half held: 1,431 lines, 2.5% |
| P3. Fewer than 5 records of a fault a user hit in the door; faults caught by tests or CI outnumber them two to one | Held: none by a user; 15 of 17 by CI, review or tests |
| P4. Under 30% of the daemon's tokio uses serve clients, so B does not remove tokio | Held: about 21 of 101 use lines, 10 of 68 `async fn` |
| P5. `daemon.db` has one writer, and a second contradicts a ruling beyond C2 and C12 | First half held. Second half not held: the single writer is the module doc's rule, not a ruling's |

## Request by request

Variants are in `acquisition-protocol/src/protocol.rs:91-121` and
`:512-805`. The daemon handles them in
`acquisition-daemon/src/daemon/server.rs:127-558`.

| Variant | Class | Without a socket |
| --- | --- | --- |
| `hello` | live | An identity row the daemon writes at start, plus a heartbeat |
| `daemon_stop` | live | SIGTERM on Unix. On Windows no signal is armed, so a stop row every revision reads |
| `submit` | row, partly live | See below |
| `status`, `list` | read, except the eta | The eta is simulated on the live limiter (`daemon.rs:868-947`), which frontends cannot link (C1) |
| `result` | read | |
| `cancel`, `set_priority` | row | Column writes, against the lost update below |
| `subscribe` | read | Polling; its only consumer is `jobs --watch` |
| `auth_start`, `auth_check`, `auth_logout` | live | Jobs, their answers polled |
| `auth_status` | live | A sessions row the daemon writes |
| `quote` | live | No clean answer. Its doc refuses to ride on `submit` (`protocol.rs:595-598`), and a snapshot needs the limiter |
| `daemon_status`, `dashboard` | live | A snapshot row, rewritten on every send |
| `reset_tripwire` | live | A control row or a job |

`submit` refuses from three kinds of source:

- **Pure checks** that could move to the protocol or verbs crates
  (`admit_client`, `admit_realm`, the size of the params,
  `validate_apply`). The daemon would still judge them again at
  pickup, because a row is untrusted.
- **A store read** (`admit_listed`, C164).
- **Live state:** `not_logged_in`, refusing while stopping, and the
  sticky `queue_failed`.

Without state rows, the live ones become jobs that fail later. That
changes what C127 calls "judged at submit".

The general form that covers every variant is a mailbox: each request
a row, each response a row the daemon writes back. That is the
database used as a socket. It polls at both ends and makes every
frontend a writer.

## Who writes the queue

Today the daemon is `daemon.db`'s only writer (`jobs.rs:16`):

- It writes through `JobDb::open` with a 5 s busy timeout
  (`ACQ_STORE_WAIT`), WAL, `synchronous=NORMAL` and a `user_version`
  gate. The gate's stamp is unguarded, because C83 allows one daemon
  per world.
- Its writes are whole-row `INSERT OR REPLACE`, under its shared lock,
  from 14 call sites.
- A failed write refuses new jobs until restart (`queue.rs:255`).
- Frontends open the table read-only, and only when no daemon answers.

What a second writer brings:

1. **Memory stops being the truth for live trees** (`jobs.rs:3-5`).
   The daemon has to adopt rows it did not create, with ids from any
   process.
2. **Lost updates.** The daemon's whole-row upsert overwrites a
   frontend's cancel or priority write made between its read and its
   write.
3. **A frontend can stall the daemon.** A frontend holding a write
   transaction makes the daemon's upsert wait up to 5 s under its
   shared lock. That is the fault class behind #81 and C148. At 5 s
   the write fails and trips the sticky failure, so the daemon refuses
   all work until restart. Today a reader can never block it.
4. **Migration with two writers** needs a rule for which side
   migrates.

## Size

Production lines across the seven crates:

| Crate | Production | Deleted | Rewritten (upper bound) |
| --- | --- | --- | --- |
| daemon | 17,657 | 671 | 1,159 |
| client | 3,293 | 602 | 1,968 |
| protocol | 1,667 | 158 | 265 |
| verbs | 8,695 | 0 | 84–1,189 |
| cli | 23,040 | 0 | 60–1,282 |
| mcp | 2,814 | 0 | 6–85 |
| desktop | 754 | 0 | 0 |
| **all** | **57,920** | **1,431 (2.5%)** | **3,542–5,948** |

Test lines: 97,404 in all, of which 1,961 are deleted (2.0%) and
3,795 rewritten (3.9%). That count is a heuristic on item names and
bodies, corrected by hand, in `sweep/testclass.out`.

Two things the counts leave out:

- Every scenario that asserts a synchronous refusal becomes a failed
  job read later.
- Nothing is netted off for the code to be written: the poller, the
  state rows, the inbox and the migrations.

As in `audits/simpler-daemon-2026-12/`, most of what the proposal
touches is rewritten, not removed.

## B: the concurrency left

Of 101 tokio use lines in the daemon's production code
(`sweep/tokio_uses.tsv`):

| They serve | Lines | What |
| --- | --- | --- |
| Clients | about 21 | the endpoints, the frame reader, `handle_conn` and the subscription broadcast |
| Sending | about 34 | job spawns, limiter waits, C161's deadline race, the gate, single-flight refresh, the one `spawn_blocking` |
| Lifecycle | about 27 | the life driver, signals, idle shutdown |
| Login | about 9 | the callback listener |
| The mock server | about 4 | |

A blocking daemon needs more than the socket's removal:

- **The deadline.** C161's deadline is a race on the daemon's clock and
  pins invariant 1. A whole-request timeout moves it into the transport
  and onto wall time.
- **The HTTP client.** `reqwest::blocking` runs tokio inside, so truly
  dropping tokio means another HTTP client. That reopens C15, C161,
  C169 and check 5's transport rows.
- **The tests.** C158's method, the runtime's park as the one exact
  signal, is what the daemon's 32,970 test lines stand on.

So B only shrinks async use, by about a fifth. On its own it is worth
nothing.

## Rulings and invariants

Rulings whose sentence, reason or pin the proposal changes:

| Rulings | Change |
| --- | --- |
| C12 | Its sentence: a frontend would write the store |
| C85, C8, C112 | Whole entries |
| C2 | Its sentence, arguably |
| C3, C10, C27, C51, C83, C84, C127, C133, C134, C137, C148, C157, C158, C166, C210 | Their words |
| C34 | A second writer to the queue (inferred) |
| C15, C161, C169 | Under B only |

C4, C82, C88 and C13 stand.

No invariant's property changes under A: the daemon stays the only
sender, and job rows carry params, never tokens. The pins of
invariants 3 and 4 move, because they live in the files most
rewritten. Under B, invariant 1's two named tests are restaged.

## What a user would see

- **Submit:** the daemon notices a row at its poll interval, against a
  2–4 ms round trip today.
- **Status:** a faster read, but with no eta.
- **Refusals:** some arrive late, as failed jobs.
- **Liveness:** needs a heartbeat and a staleness deadline.
- **Stopping an older daemon:** needs a control table every revision
  reads.
- **The first build:** must still stop the daemons from the socket era.
- **The desktop window:** nothing changes; it connects to no daemon.
- **Windows:** the pipe code and its fault class go. Frontends hold
  SQLite write locks instead, and stopping needs a row.

## Does the socket cost users anything?

The reader searched four sources:

- GitHub issues, for 16 terms: 143 distinct issues of 436
  (`sweep/issues_uniq.tsv`);
- `git log` subjects and bodies;
- the 92 commits touching the door's files;
- `RUN-LEDGER.md`, `SEAT-LEDGER.md` and `HISTORY.md`.

| Found by | Faults |
| --- | --- |
| CI | #70, #130, #136, #144 |
| Review or audit | #56, #69, #75, #103, `51f79b81`, `5c3338db`, `32e3a6e2`, `ea7cdfd4` |
| Tests or builds | #116, `54efc21a`, `2d751d1f` |
| Inferred from the owner's own builds | #81, #92 (a keychain prompt holding back `hello`; its cause, lock discipline, would stall a poller the same) |

That is 17 faults, and no user hit one. The live runs on the socket
and the pipe recorded none (`RUN-LEDGER.md:75`, `:81-83`).

## Open questions a design would face

1. Mailbox or jobs only? Which requests become state rows, at what
   poll interval?
2. Who allocates ids, and how does memory stay the truth when rows
   arrive from outside?
3. How are lost updates avoided against the whole-row upsert?
4. How is a frontend's write lock kept from stalling the daemon and
   tripping the sticky failure?
5. Where do the submit refusals go?
6. Where do the eta and `quote` come from without the limiter?
7. How are identity, heartbeat and replacing an older revision handled
   without a stable plane? How is the move from the socket made?
8. How is the daemon stopped on Windows?
9. Who migrates `daemon.db` when the versions differ?
10. Does `handle_request` stay as the scenario door (C158)?
11. What gives C112's same-user guarantee?

## Outcome

Declined. Nothing on record shows the socket costing a user anything.
The proposal deletes 2.5% of the seven crates' production lines,
rewrites at least twice that, and adds new failure modes: lost
updates, a frontend stalling the daemon, late refusals, and no answer
for `quote` or the eta.

It reopens when a user meets an environment where a frontend can open
the store but cannot reach a local socket or pipe, such as a
sandboxed package. A door fault that cannot be fixed inside the door
would also reopen it.
