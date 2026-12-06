# A simpler daemon: the ground, 2026-12-05

The record of `roadmap/briefs/simpler-daemon-0.md`: what the tree says
of the seven give-ups of `roadmap/briefs/simpler-daemon.md`, before
anything is designed. Nothing here is ruled, and nothing was built.

**The tree.** Every count and every run is of commit `7899c2ae`, the
step's base. Its `crates/` are the ones the hindsight paper counted:
`git diff --stat b4e43fc5 7899c2ae -- crates` prints nothing.

**Who took the numbers.** One session that did not write the programme.
It ran the tests and the daemon, wrote the two scripts here and read
the registry. Four readers of its own model family, each given the
programme paper and one or two give-ups, listed the items by line
range (`sweep/RULES.md`, `sweep/PROMPTS.md`). The session checked every
range against the tree by script, read give-up 6's `goes` rows and a
third of give-up 1's by eye, and checked the citations it repeats
below against the tree.

**What ran beside what.** A 24-thread machine (Intel Core Ultra 7 270K
Plus, Linux 7.3.6, rustc 1.99.0, cargo-nextest 0.9.150). The brief
asked that each run have the machine to itself, and the two test runs
did not: they shared it with the four readers, which read files and
ran `git grep`, and with the `breakers` job of the last push's Gate
(Linux), which ran on a self-hosted runner until 23:44 UTC. What is
taken from the test runs is which tests fail and why, and no timing.
The memory runs began at 23:51 UTC, after both, with no build, gate or
CI job beside them, and shared the machine with this session reading
files.
Nothing reached GGG: every `acq` ran in a mock world under
`~/.cache/acq-scratch`, which is not kept.

**The scripts.** `lines.py` counts lines and ranges at a commit;
`memory-run.py` is one memory run. Each script's docstring gives the
definitions used below.

## The four predictions

Each as the brief gives it, then what was found.

**P1.** "With the cap at one, every failing test asserts two sends in
flight or is the gate's own. No pacing row of `ratelimit/tests/spec.rs`
fails, and no test of the CLI or MCP."

*Found: held, but for one test.* Seventeen tests fail, all in the
daemon's crate. Seven are the gate's own, nine wait for two sends in
flight, and one asserts neither: it reads the cap as the literal 2 at
rest. `pacing_table` passes, with 70 other tests of `spec.rs`; the two
of that file that fail are the gate's span, no pacing row. No test of
the CLI, the MCP or any other crate fails. See "One send in flight".

**P2.** "The daemon's memory grows with every landed child of a large
apply, by at least that child's body, and does not fall before the
parent ends: an entry keeps its outcome, a stash outcome holds the
body, and a tree leaves memory only when its root ends
(`daemon/entry.rs`, `daemon/kinds.rs`, `evict_tree`)."

*Found: held, by the code and by the samples.* By the code, an entry
keeps its outcome (`daemon/entry.rs`), a `stash` job's outcome holds
the whole body (`daemon/kinds.rs:639-700`), and `evict_tree`
(`daemon/dispatch.rs:510`) drops a tree only when its root and every
job under it have ended. By the samples, resident memory grew in a
straight line with the children landed, by 110 to 123 kB a child
against a body of 13.1 kB, and no sample before the parent's end was
lower than the one before it. It did not fall after the end either. A
control, the same children as a hundred small applies, grew by a tenth
as much. See "Memory through a large apply".

**P3.** "Give-ups 1 to 6 delete at least a third of the three crates'
production lines and at least half of their test lines."

*Found: not held, by a wide margin.* The three crates hold 22,617
production lines and 40,876 test lines. The items the sweep could name
as losing their reason under give-ups 1 to 6 are 1,080 production
lines (4.8%) and 2,125 test lines (5.2%) of them. Adding every item
listed as rewritten or undecided, as if each were deleted whole, gives
4,417 production lines (19.5%) and 8,688 test lines (21.3%), still
under a third and under a half. What the give-ups mostly do is shrink
code that stays. What the paper's proposed shape (one task, lanes,
typed wants) would delete is not counted: it names no item to count.
See "What each give-up removes".

**P4.** "The sweep finds rulings beyond the twelve the proposer named:
C6, C27, C45, C134, C10, C84, C133, C8, C85, C21, C148, C127."

*Found: held.* Beyond the twelve, and beyond the ten more the programme
paper itself names (C13, C33, C82, C88, C111, C129, C144, C169, C170,
C173), fourteen standing rulings have a sentence, a reason or a pin
that a give-up changes: C3, C14, C22, C25, C47, C50, C83, C87, C137,
C139, C147, C157, C185 and C193. Three more are met without a word
changing (C31, C158, C210), four retired ones have holders that read
what goes (C23, C165, C166, C197), and so do three "Not doing" lines
(`decisions/daemon.md:49` and `:57`, `decisions/frontends.md:47`) and
invariant 1's own pin. Each is under its give-up below.

## Hindsight's three figures

The paper gives no command for its count (`git log --all -S'17,679'`
finds only its own commits), and its definition is one clause: "lines
outside a test folder and before a file's own test module". `lines.py`
reads that as its docstring says.

```sh
python3 -I audits/simpler-daemon-2026-12/lines.py count b4e43fc5 \
  crates/acquisition-daemon crates/acquisition-client crates/acquisition-protocol
```

| crate | the paper | `lines.py` production | difference | `lines.py` test | other |
| --- | --- | --- | --- | --- | --- |
| daemon | 17,679 | 17,657 | 22 | 32,970 | 0 |
| client | 3,295 | 3,293 | 2 | 6,670 | 0 |
| protocol | 1,671 | 1,667 | 4 | 1,236 | 153 |
| all | 22,645 | 22,617 | 28 | 40,876 | 153 |

The script is 28 lines under the paper, 0.12%, and no reading of the
clause that was tried closes the gap: cutting at the first
`#[cfg(test)]` of any item gives 13,573 for the daemon, and counting a
tail module's two opening lines as production gives 17,671. The paper's
earlier client figure, 3,285, is the first of those readings exactly.
The 28 lines are left unexplained, and every count below is the
script's.

The paper's "57,540 with their tests" is within 69 lines of the three
`src/` folders' `.rs` lines (57,471), so it leaves out the crates' own
`tests/` folders (6,022 lines) and the protocol's build script and
digest (153, the script's "other"). The script's test lines include
those folders, which makes P3's test denominator the larger one:
40,876, where the paper's reading gives 34,854.

The same command at `7899c2ae` prints the same numbers, which are P3's
denominators.

## What each give-up removes

```sh
python3 -I audits/simpler-daemon-2026-12/lines.py ranges 7899c2ae \
  audits/simpler-daemon-2026-12/sweep/giveup-*.tsv
```

A row is one whole item: a file, a function, a type, a field, a
variant or a test, from its doc comment to its closing line. `goes`
means nothing is left for it to do. `may-stay` means it would be
rewritten or shrunk, or its fate is the design's; when in doubt a
reader chose `may-stay`, so `goes` is a floor. A line two give-ups name
is counted under the lower number. "Three" is the daemon, client and
protocol crates; "else" is every other crate; "data" is a fixture or a
golden that is no `.rs`.

`goes`:

| give-up | rows | three, production | three, test | else, production | else, test | data |
| --- | --- | --- | --- | --- | --- | --- |
| 1. the stored queue | 100 | 806 | 1,652 | 1,095 | 982 | 33 |
| 2. the fault marker | 17 | 40 | 113 | 0 | 0 | 0 |
| 3. the two identities | 4 | 13 | 4 | 0 | 0 | 0 |
| 4. the bounded drain | 18 | 64 | 169 | 0 | 0 | 0 |
| 5. the subscription | 19 | 125 | 153 | 0 | 244 | 31 |
| 6. two sends in flight | 4 | 32 | 34 | 0 | 0 | 0 |
| 1 to 6 | 162 | 1,080 | 2,125 | 1,095 | 1,226 | 64 |
| 7. who starts real sending | 7 | 14 | 1 | 0 | 174 | 0 |

`may-stay`, in no total (lines no `goes` row holds):

| give-up | rows | three, production | three, test | else, production | else, test | other and data |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 118 | 1,521 | 1,348 | 2,077 | 2,118 | 11 |
| 2 | 16 | 92 | 172 | 0 | 0 | 0 |
| 3 | 75 | 707 | 1,149 | 227 | 403 | 56 |
| 4 | 62 | 537 | 1,315 | 9 | 96 | 0 |
| 5 | 25 | 263 | 732 | 92 | 0 | 0 |
| 6 | 38 | 217 | 1,847 | 0 | 0 | 0 |
| 1 to 6 | 334 | 3,337 | 6,563 | 2,405 | 2,617 | 67 |
| 7 | 24 | 95 | 91 | 47 | 43 | 0 |

Counted alone, give-up 2 names 43 production and 364 test lines; 3 and
251 of them are under give-up 1 here, since the marker's tests stage a
restored `daemon.db`.

For each give-up below: the rulings that speak of it with the words
that would change, what holds it, the words a user meets, and where
the tree differs from the paper's account. The whole of each list, by
file and line, with the searches that found it, is
`sweep/giveup-<n>-notes.md`; its sections are numbered the same in
every file (1 the searches, 2 the pins, 3 a user's words, 4 the
rulings, 5 what must stay, 6 or 7 what was not decided).

### 1. A queue that outlives the daemon

*Largest items that go:* `crates/acquisition-store/src/jobs.rs` whole
(791 lines), `restore_jobs` (427), the store's `unit/tests/jobs.rs`
(390).

*Rulings.* Named by the paper: C6 and C45 (both retired to their
holders, which are tests that go), and C27's "answered across daemon
restarts". Beyond it:

- C50: "a later lifetime fails it at restore and sends nothing for
  it". Its named pin is a test that goes.
- C25: "its successor holds the queue until `reset-tripwire` only
  where the halt persists".
- C83: "Durable state (`daemon.db`, the rails state) lives in the
  world", and its reason, "the persisted queue and the one-daemon
  bound were held by documentation".
- C133: "leaving what it cuts running on disk for C6 to replay".
- C134: "instead of replaying it (C6)".
- C147: "A door and a ledger read take the world they act on".
- The reasons of C47 ("a persisted queue turns a reproducible panic
  on bad input into a crash loop") and C127 ("or panic a job already
  persisted").
- C137's pins on the queue's open and its read-only opener.
- "Not doing", `decisions/daemon.md:57`, the retention prune, whole.
- C23, C165 and C166 (retired): their holders read the table. C210
  has an arm in the restore.
- C111 stands, and is what the give-up leans on: "it never refuses,
  so a replayed plan sends nothing".

*Held by.* The tests of notes section 2; the frontend door grep of
`tools/arch-check.sh:622`, which names the ledger read, and its
breaker; `tools/persist-check.sh` and `tools/persist-verify.py` whole
(the live persistence check is two lifetimes over one queue);
`tools/tracer-rung.sh:217-240`.

*A user meets.* The help of `jobs`, `status`, `result`, `daemon stop`
and `daemon status` ("answered from disk while retention keeps it,
whichever daemon ran it"; "Queued jobs stay on disk and resume under
the next one"); the MCP's tool text and its `describe` topics "no
daemon" and "ledger"; `README.md:176`, and the knobs
`ACQ_JOB_RETENTION_DAYS` and `ACQ_FAILED_JOB_RETENTION_DAYS` at
`:294`; `GLOSSARY.md`'s **ledger** and **mirror**; three goldens; the
live-run skill's account of a halt (`:90-91`, `:204-211`).

*Where the tree differs.*

- **The table is the daemon's only memory of a finished job, within
  one lifetime too.** `Daemon::end` evicts a concluded tree from memory
  at once (`daemon/entry.rs:237`), and from then `Status`, `Result`,
  `List`, `Dashboard`, a `cancel` or `set_priority` of an id memory
  lacks, and a login's wait on its own profile job
  (`daemon/login.rs:469`) read the row from disk. The paper speaks of a
  queue that outlives the daemon; each of these reads needs an answer
  in memory.
- **Ids come from the table** (`next_id`, SQLite's `AUTOINCREMENT`).
  Counted in memory they start again each lifetime, and a stale `acq
  result 7` names another job.
- **A job's finish time is stamped only inside `persist`**
  (`daemon/queue.rs:228`, the one production caller of
  `Entry::stamp`).
- **A halted daemon idles out over waiting jobs because they are on
  disk** (`has_live_jobs`, C25). In memory that exit drops them.
- Eviction was the least sure: `evict_tree` and the two tests that
  assert the table answers are counted as going (176 lines), on the
  reading that eviction as written cannot exist without the table.

### 2. A breaking body sent once, by a marker a job

*Rulings.* C134, the one sentence: "a marker names the job it ran in
... so a body that breaks the daemon is sent once". C47's reason is
the reason the marker exists. No other ruling speaks of it.

*Held by.* Five tests of `daemon/tests/exit.rs` and one of
`tests/credentials.rs`. C134's *Pinned* line names two of the tests
that go, and `tools/bothy.py check` fails if they go and the entry
stands. No check, workflow or hook names the marker.

*A user meets.* No help, reference, golden or skill. A marked job's
error ("interrupted by a fault in the daemon while it ran ... and not
replayed"), the route's, and the daemon log.

*Where the tree differs.*

- **The marker's stated reason is replay**: "only a job is replayed
  (C6), so only a job can bring the fault back"
  (`daemon/start.rs:263-264`). Give-up 1 alone ends replay, so the
  marker loses its reason whether or not a breaker is built.
- There is no `Faulted` kind: a marked job fails as `interrupted`, and
  nothing in the protocol crate goes.
- "Sent once" has a hole the code states: a panic in the HTTP
  library's connection tasks writes no marker
  (`daemon/dispatch.rs:34-38`).

### 3. Replacing a mismatched daemon whatever it is doing

*Rulings.* Named by the paper: C10 (every sentence but its first
clause) and C84 (whole). Beyond it:

- C13: "It never kills or replaces a daemon".
- C82's reason: "C10's 'the runtime it would itself spawn' ... must
  name one file".
- C185's reason: "two builds in one tree mismatch their artifacts
  (C84, the artifact mismatch)".
- C197 (retired, held by `tools/gate.sh`): C84 is the reason a test
  run must leave the plain build's executables.
- C193 (unbuilt): "It refuses to migrate while a daemon of another
  contract revision is live".
- C85 ("a response is read by a client of the same contract"), C147
  ("reports a failed stop on the replace path") and C3 keep their
  words.

*Held by.* The `c84_` tests; the door's table; the gate's `artifacts`
and `features` stages (`tools/gate.sh:35-63`, `:131-188`, `:242-257`)
and `gate-linux.yml:143-152`; the feature pins of
`crates/acquisition-cli/Cargo.toml:36-59` and seven other manifests;
`tools/release-smoke.sh`; `tools/persist-verify.py:39-61`.

*A user meets.* `acq --version` and `version --json`; `daemon status`
and its four `*_matches` fields and `artifact_relation`; the MCP's
`daemon_status`; `README.md:274-276` ("After an update, the next job
command replaces the older build's daemon"); `GLOSSARY.md:13-18`; the
refusals of `client.rs:600-623`; the live-run, session-close, seat and
mock-session skills.

*Where the tree differs.*

- **Nothing today tells a busy daemon from an idle one.** The door
  stops any mismatch it may replace, and the daemon answers
  `daemon_stop` unconditionally (`daemon/server.rs:210-213`). The busy
  rule deletes nothing and adds a check, and `hello`, the only plane a
  mismatched daemon is readable on, says nothing of work.
- **Neither value, as computed, covers the other.** The contract
  revision is a build-time digest over the protocol and store crates
  and omits the daemon's sources. The artifact is the daemon's own
  file and says nothing of the frontend's code. Which goes is the
  design's, so the rows are tagged as alternatives, never a sum: with
  the artifact dropped, 28 rows of 330 production and 420 test lines;
  with the revision dropped, 12 rows of 101 production lines.
- **The revision has readers outside the handshake**: the journal's
  header, a backup's manifest (a persisted format), `acq version`, the
  status and the dashboard.
- "Any frontend" replaces an idle mismatch in the paper; C10's
  observers never replace. The rows read it as "any use door".

### 4. The bounded drain

*Rulings.* C133: "have 15 s of wall-clock time to land and be
recorded" and "At the bound the drain ends; a second signal, or an
exit not gone 3 s past the bound, ends the process at once". Beyond
the paper: C137 ("the exit's drain" among the deadlines no knob
widens), C148 ("the exit's drain waits for a save in flight to its
bound") and C157, whose pin names the `Life` table.

*Held by.* Four tests of `daemon/tests/exit.rs`; the `Life` table and
its test; two `c148_` tests;
`crates/acquisition-cli/tests/daemon_signal_exit.rs`; the rows for C133 and C157 in `decisions/shape-baseline.tsv`.

*A user meets.* `daemon stop`'s help ("The daemon waits up to 15
seconds for requests already sent to GGG to land and be recorded");
the live-run skill (`:169`); `tools/tracer-rung.sh:144`; the client's
"did not confirm its exit within 20s".

*Where the tree differs.*

- **The drain waits for six things, not one send**
  (`InFlight`, `daemon/server.rs:1091`): jobs past admission of any
  kind, jobs held before their send, token refreshes, code exchanges,
  keyring and account-index writes, and a login being recorded.
- **The bound's own thread is the only thing that ends an exit wedged
  behind a held lock or an unanswered keyring prompt**
  (`daemon.rs:232-234`), and on Windows no signal is armed.
- The second signal does not exist only for the bound: it also covers
  the leave's checkpoints, so it is `may-stay`.
- Whether the lifecycle stays a machine with one timer left is the
  design's. If it does not, `daemon/life.rs` (229 lines), the driver
  and its table go too, and none of that is counted.

### 5. The subscription

*Rulings.* C8 whole. C85: "and a subscription has a connection of its
own: hello, subscribe, subscribed, then events only", and the sentence
on events as invalidation hints. C27's pin is a subscription test.
Beyond the paper, C158's "never a poll" meets "frontends poll" in the
daemon's own tests.

*Held by.* `crates/acquisition-cli/tests/watch_recovery.rs` whole; two
`c85_` tests of the client's `contract.rs`; four wire fixtures;
`tools/arch-check-breakers.sh:416-447`, which uses `watch_recovery` as
its example of a test binary's root; `REVIEW-CHECKLIST.md:65`.

*A user meets.* The help of `jobs --watch` and its three lines of
output; `README.md:174`.

*Where the tree differs.*

- **The protocol's subscription has one production consumer, `acq jobs
  --watch`.** `dash` asks once, `acq web`'s jobs page reloads every
  3 s, every job a verb waits on is polled at 500 ms
  (`acquisition-verbs/src/jobs.rs:124-154`), the MCP tells its caller
  to poll, and the desktop window connects to no daemon. The watch
  already re-reads by `List` and `Status`; the event is only its wake.
- **The daemon's own broadcast is not only the subscription's.** A
  login waits on its profile job through it (`wait_job_terminal`,
  `daemon/login.rs:445`), and nearly every door scenario waits on it,
  under C158. It is `may-stay`.
- A subscribed connection holds the daemon up against the idle exit; a
  watch that reconnects for each read would not.

### 6. Two sends in flight

*Rulings.* Invariant 1, whose words hold for a baton and whose pin
names a test that needs two. C21, whose pin names the per-policy test.
Beyond the paper: C22 ("plain FIFO among the eligible policies") and
C87 ("sends already on the wire may land 401 too"). C31 keeps its
words. Not a ruling: postulate P-B of
`docs/design/network-ground-truth.md:90-100`, "Parallelism across
policies is safe at the policy layer, but must be packaged with a
deliberate global burst bound".

*Held by.* The sixteen tests of the next section; `gate.rs` under the
weekly mutation run (`.cargo/mutants.toml:28`). Check 15 of
`tools/arch-check.sh` reads the choke point's construction, not the
cap, and stands.

*A user meets.* `acq daemon status`'s "in flight: n/max", and
`max_in_flight` in the status and dashboard documents and their wire
fixtures; `GLOSSARY.md:72-74`, true of a cap of one as written; the
live-run skill (`:101-103`): "The gate admits two concurrent sends, so
one already-dispatched request may land after a trip: a 2-send row is
not a rail failure."

*Where the tree differs.*

- **The gate shrinks, it does not go.** Read as a smaller gate, a cap
  of one removes per-policy serialization inside it: two functions and
  two tests, 66 lines. If the design makes the owning loop the gate,
  `gate.rs` (461 lines), its exploration (321) and most of the sixteen
  tests go instead. That is the design's, and uncounted.
- **"Only the wire is serialized, never a wait" is true today**: a
  send sleeps on the limiter before it asks for a permit and takes its
  token before it (`ratelimit/choke.rs:500-559`), pinned by two
  dispatcher tests.
- **The cap of two is the ground truth's postulate**, not an accident
  of this build, and that document is one `acquisition-qt` copies.
- **A send's journaled `wait_ms` includes time queued at the gate.**
  With one send on the wire a ready send waits for another policy's
  body, and two readers take a wait for pacing: the daemon harness's
  teardown oracle and `tools/tracer-verify.py:217`.
- The wire oracle withholds the rule "after a 401 the next send is the
  refresh" because the gate is two wide
  (`daemon/tests/harness.rs:831-839`); with one it could be asserted.

### 7. A rule on who starts real sending

*Rulings.* Named by the paper: C88 ("A human starts a real-mode
daemon: the CLI spawns or replaces one in real mode only with a
terminal on stderr ... `acq-mcp` never spawns in real mode") and C13
("never spawns one in real mode, login being a human's act through the
CLI"). Beyond it: C3 ("a frontend spawns only where its own policy
allows"), C139 ("through the human door"), C14, whose pin is a file
that goes, `AGENTS.md`'s hard rule, and two "Not doing" lines
(`decisions/frontends.md:47`, `decisions/daemon.md:49`).

*Held by.* One CLI test and the MCP's `ggg_refusal.rs`; three rows of
the door's table; and both CI workflows, which give "no test process
has a terminal" as their guard (`gate-linux.yml:9-10`,
`gate-windows.yml:13-14`).

*A user meets.* `README.md:99-100`, `:140-141` and the `ACQ_PROVIDER`
row at `:282`; `MCP-REFERENCE.md:7` and the MCP's `describe` entry
"real mode"; three refusals; the live-run, mock-session and seat
skills.

*Where the tree differs.*

- **The rule guards the client's door, not the daemon.** It is one
  function (`client.rs:1151-1158`) and one expression
  (`acquisition-verbs/src/frontend.rs:319`). `acqd` run directly
  checks no terminal, and tests already start real-mode daemons that
  way.
- **What the terminal check protects a building session from** is a
  bare `acq <job verb>` in an agent's shell with `ACQ_PROVIDER` unset.
  Nothing else in the tree stands there: the session's
  `ACQ_PROVIDER=mock` is an export a skill asks for.
- Two of the tests that go set `ACQ_PROVIDER=ggg` on a use door and
  rely on the refusal. Left as written once the rule is gone, they
  would start a real daemon; they go in the same change as the rule.

## One send in flight: the cap at one

In a scratch worktree at `7899c2ae`, never committed, the same command
twice: once unchanged, once with `MAX_ACTUAL_SENDS` set to 1
(`crates/acquisition-daemon/src/gate.rs:36`, the only edit).

```sh
cargo build --workspace
cargo nextest run --workspace --all-targets --no-fail-fast
```

| run | tests | passed | failed | timed out | skipped |
| --- | --- | --- | --- | --- | --- |
| unchanged | 1,994 | 1,994 | 0 | 0 | 2 |
| the cap at one | 1,994 | 1,977 | 14 | 3 | 2 |

All seventeen are in `acquisition-daemon`, under
`crates/acquisition-daemon/src/`. The cause of each was read from its
test, and none is left without one.

The gate's own (7):

| test | what needed the second permit |
| --- | --- |
| `gate::tests::permit_lifetime_enforces_global_cap_and_per_policy_serialization` | `ready(first_b)` at `gate.rs:305`, with `first_a` live |
| `gate::tests::cancellation_removes_waiters_and_releases_unclaimed_grants` | `ready(live_b)` at `:345` |
| `gate::tests::waiting_head_has_writer_preference_and_cancellation_unblocks_readers` | `ready(reader)` at `:374`, with `live` held |
| `gate::tests::head_is_globally_exclusive` | `ready(second)` at `:395` |
| `gate::tests::ordinary_waiters_are_fifo_when_their_policies_are_eligible` | `ready(blocker_b)` at `:423` |
| `gate::tests::blocked_policy_does_not_stop_an_independent_policy` | `ready(independent)` at `:455` |
| `gate::explore::c21_every_sequence_of_the_gates_events_to_its_depth_holds_one_live_permit_per_policy` | the closing assertion at `gate/tests/explore.rs:316`: the search never reaches "a rekey that joins two live permits" |

Two sends in flight (9):

| test | the wait that needed the second send |
| --- | --- |
| `ratelimit::spec::common_gate_caps_each_send_until_its_body_completes` | the second arrival at `ratelimit/tests/spec.rs:3556`, with the first body held; it has no timeout, so the test hung to the runner's 120 s |
| `ratelimit::spec::waiting_head_has_writer_preference_over_later_mixed_policy_send` | `second_arrived.await` at `:3715`; hung likewise |
| `daemon::tests::sessions::authentication_completes_before_the_api_send_takes_a_gate_slot` | the token POST arriving while a GET's body is held, `daemon/tests/sessions.rs:547-550`: "refresh can use the remaining gate slot before the API send"; hung to its own bound |
| `daemon::tests::bearer::rejected_access_token_is_not_dispatched_after_its_401_under_the_gate` | "awaiting two GETs held at the server", `daemon/tests/bearer.rs:378-382` |
| `daemon::tests::bearer::rejected_access_token_is_not_dispatched_by_a_waiting_probe_after_its_401` | the same runner |
| `daemon::tests::bearer::a_get_whose_bearer_is_cleared_twice_retries_once_and_gives_up` | the same words, `await_two_held`, `bearer.rs:792-800` |
| `daemon::tests::bearer::a_probe_whose_bearer_is_cleared_twice_retries_once_and_gives_up` | the same runner |
| `daemon::tests::bearer::at_a_rename_every_job_of_the_account_is_sent_once_under_its_one_key` | "awaiting the first held GET", `bearer.rs:1345`, beside a held refresh: "the gate's two places" |
| `daemon::tests::door::c160_the_transports_hold_holds_the_clock_through_the_door` | its row "two requests held at once", `daemon/tests/door.rs:1927`, awaited at `:1999-2006` |

Neither (1), which P1 did not predict:

| test | the assertion |
| --- | --- |
| `daemon::tests::stress::n6_integration_stress_mixes_policies_refresh_rotation_and_cancellation_under_the_limit` | `assert_eq!(daemon.choke.actual_send_occupancy(), (0, 2))` at `daemon/tests/stress.rs:223`: the cap written as a number, read at rest. Every assertion before it passed |

The reader of give-up 6 listed, from the code alone and before seeing
this run, the tests that need two sends: the same sixteen, and the
stress test apart (`sweep/giveup-6-notes.md`, section 5). The run and
the reading agree test for test.

What the nine say about the baton: five of them are the only pins of
C87 (a rejected bearer is not sent again), one is the transport's hold
of the clock, one is a refresh ordered before its API send, and two
are the gate's span at the choke point, of which one is invariant 1's
named pin. Each tests a property that stays, staged on two held sends.

## Memory through a large apply

```sh
cargo build --workspace --release
python3 -I audits/simpler-daemon-2026-12/memory-run.py 300 <a new folder>
python3 -I audits/simpler-daemon-2026-12/memory-run.py 1000 <a new folder>
python3 -I audits/simpler-daemon-2026-12/memory-run.py 3000 <a new folder>
python3 -I audits/simpler-daemon-2026-12/memory-run.py 1000 <a new folder> 100
```

Each run is `target/release/acq` and its sibling `acqd`, built at
`7899c2ae`, in a mock world of its own, one after another. One apply
is submitted by hand; every child is the same shallow fetch of the
mock fixture's tab `dump`, whose `stash` is 13,384 bytes as compact
JSON, 13.1 kB. The script samples the daemon's `VmRSS` four times a second and
joins it, a line a second, to the children the send journal shows
landed: `memory/<children>.tsv`, with the readings in
`memory/<children>.json`. In every run every child landed with a 200
and every apply succeeded, so every size counts. The mock's windows
are shortened to their one-second floor
(`ACQ_MOCK_WINDOW_DIVISOR=300`), and the children landed fifteen in
about seven seconds.

Resident memory of the daemon, in kB:

| children | idle | half landed | peak | at the parent's end | a minute after | the parent ended at | growth a child |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 300 | 11,204 | 32,044 | 48,092 | 47,924 | 48,092 | 133 s | 123.0 |
| 1,000 | 11,060 | 72,572 | 125,536 | 123,476 | 125,536 | 461 s | 114.5 |
| 3,000 | 11,068 | 182,208 | 342,080 | 342,080 | 342,080 | 1,394 s | 110.3 |
| 1,000, as 100 applies of ten | 11,096 | 21,236 | 21,368 | 21,368 | 21,368 | 462 s | 10.3 |

"Idle" is the last sample a second before the submit, ten seconds
after the login. "Growth a child" is the peak less the idle reading,
over the children. A job's finish is stamped in whole seconds, so the
reading at the parent's end can fall a second before its last child
landed, as it does at 300 and 1,000.

*Submitted, none landed* could not be read: the first child landed
0.03 to 0.15 s after the submit began, the submit's own answer took
0.02 s, and no sample fell between.

What the samples say:

- **Memory grows with each landed child, in a straight line.** At
  3,000 the half-way reading is 182,208 kB, and a line through idle
  and peak gives 176,574. A fit of memory on children landed, over the
  run, gives 114.0, 107.2 and 106.2 kB a child at the three sizes.
- **Each child costs more than eight times its body.** The children's
  bodies are 3,921, 13,070 and 39,211 kB as text; the growth is
  36,888, 114,476 and 331,012 kB. The code reading attributes the
  factor to the body being held parsed, as a `serde_json::Value`
  inside the outcome, with the job's own row beside it. That
  attribution was read, not measured.
- **Nothing is given back before the parent ends.** In no run is a
  sample before the parent's end lower than the sample before it.
- **Nothing is given back after it, either.** A minute after the end
  the reading is the peak, at every size. The control says why that
  is no leak: the same 1,000 children as a hundred applies of ten,
  each tree leaving memory as its root ended, peaked at 21,368 kB
  where the one apply peaked at 125,536. So the tree's memory is
  freed at its root's end and used again by the process, and the
  allocator does not return it to the system. A daemon that has run
  one large apply stays at that apply's peak until it exits.
- **The control bounds everything that is not the tree.** The mock
  provider runs inside the daemon and its memory is in the same count,
  with the store's and the journal's. All of it together is the
  control's growth, 10,272 kB over 1,000 sends, most of it reached in
  the first thirty seconds (20,044 kB with 75 landed).

Not measured: a body of another size (the fixture's tab is the only
one tried), a real tab, the Windows build, and an apply near its
bound. By the slope above, the 50,000 actions one apply may carry
(`APPLY_MAX_ACTIONS`, `daemon/queue.rs:1816`) would be some 5.5
million kB at this body's size; that is arithmetic, and no run.

## Does an apply leave its plan on disk

No. No path writes a plan to disk, and one path reads one.

```sh
git grep -n -e '"apply"' -e 'fn apply' -- crates/acquisition-verbs/src \
  crates/acquisition-cli/src crates/acquisition-mcp/src
git grep -n -e 'fs::write' -e 'File::create' -e 'OpenOptions' -e 'fs::rename' -- \
  crates/acquisition-plan/src crates/acquisition-verbs/src \
  crates/acquisition-cli/src/plan_cmd.rs crates/acquisition-cli/src/web crates/acquisition-mcp/src
```

The second finds a backup's manifest and a diagnosis, and nothing of a
plan. Every apply but a raw submit goes through one function,
`Opened::applying` (`crates/acquisition-verbs/src/refresh.rs:709`),
which checks the plan, drops its spent actions and submits one `apply`
job whose params are the unspent actions as `(kind, params)` tuples
(`:796-803`).

| path | where the plan is before the submit | on disk, and who wrote it |
| --- | --- | --- |
| `acq refresh --apply=FILE` (`plan_cmd.rs:486`, `read_plan`, `:342`) | a file the person names | yes, the person's: `acq refresh --plan --json` prints the envelope to stdout and a redirect wrote it. The tool wrote nothing |
| `acq refresh --apply=-` | stdin | no |
| `acq refresh --apply`, bare (`plan_cmd.rs:487-492`) | compiled in memory from the stored policy | no |
| `acq refresh --tabs`, `--all`, `--characters` (`plan_cmd.rs:502-535`) | compiled in memory from the selection | no |
| `acq web`, the plan page's "Apply" (`web/mod.rs:3790-3808`) | a form field the page posts back | no: in the page |
| the MCP's `apply_plan` (`server.rs:532-538`) | the tool's argument | no: in the agent's context |
| `acq submit apply` (`run.rs:549-557`) and the MCP's `submit_job` (`server.rs:873-889`) | none: these take tuples, never a plan | no |
| the desktop window | submits nothing | none |

What is on disk today is the job: the apply's row in `daemon.db` keeps
its params, the unspent tuples (`daemon/entry.rs:142-165`), and each
child's row its own. That is the table give-up 1 removes. So the
premise the programme states, "every apply must leave its plan on
disk", holds for no path today, and after give-up 1 nothing on disk
would say what an apply was sent to fetch. A plan that was kept can be
replayed safely: C111's check is where a replay sends nothing
(`check_spendable` and the spent actions, `refresh.rs:709-760`). The
two raw submits carry no plan to keep.

## Questions for the design

1. How long is a finished job answered once no table holds it, and
   from what, given that a concluded tree leaves memory at once today?
2. Where do job ids come from, so that an id from an earlier lifetime
   cannot name another job?
3. Where is a job's finish time stamped once `persist` is gone?
4. What becomes of waiting jobs when a halted daemon idles out, where
   C25 says a halt fails nothing?
5. If every apply is to leave its plan on disk: who writes it, where,
   when is it removed, and what of the two raw submits, which carry
   tuples and no plan?
6. Must a child's outcome keep its body in memory until its root ends,
   when the parent's tally reads only states?
7. Does the breaker replace the marker or only follow it, given that
   give-up 1 alone removes the marker's reason; what is "repeated
   crashes in a short time", and where is that count kept between
   lifetimes?
8. Which identity value stays, when neither as computed sees both the
   daemon's and the frontend's code, and the revision is also a
   backup's persisted format and the journal's header?
9. What becomes of the gate's `artifacts` and `features` stages and
   the feature pins, which exist for the artifact?
10. How is "busy" read across a mismatch, when `hello` carries nothing
    about work, and which of the drain's six things count as busy?
11. May an observer replace an idle mismatch, or does C10's
    observation tier stand?
12. What does a stop wait for besides the one send (a keyring write, a
    login being recorded), and what ends an exit wedged behind a held
    lock once the bound's thread is gone, on Windows above all?
13. Does the lifecycle stay a machine (C157) with one timer left?
14. Does the daemon's own broadcast stay as the wake of the login's
    profile wait and of the door scenarios (C158, never a poll)?
15. Does a polling `jobs --watch` keep its connection, and so hold the
    daemon up, or reconnect and let it idle out?
16. Is the baton a smaller `SendGate` or the owning loop itself, and
    does a HEAD keep its place before ordinary waiters?
17. How are C87's five pins, the transport's hold and invariant 1's
    named pin restaged, each a property that stays and a test that
    needs two held sends?
18. Is `max_in_flight` dropped from the protocol or left a constant 1?
19. What do the pacing oracle and `tracer-verify.py` read as a hold
    once `wait_ms` includes time behind another policy's body?
20. Is postulate P-B amended in the ground truth, which `acquisition-qt`
    copies?
21. What structure holds a building session's mock world once the
    terminal check is gone, and what do the CI workflows cite then?
22. Does regrouping the durable marks move the block mark beside the
    per-user lock (#457)?
23. In what order do the give-ups land, where 2 loses its reason under
    1 and 4 rests on 6?
24. What does the proposed shape (one task, lanes, typed wants) delete,
    which this record could not count because nothing names it yet?

## What this record does not hold

- The 28 lines between the paper's count and the script's.
- A count of lines to be written: nothing is netted off, by the
  brief's rule.
- The readers' classes are judgments. Every row was checked for its
  range, and few for their class; whether an item truly loses its
  reason is the design's to confirm. The readers did not walk
  every scripted scenario of `refresh.rs`, `login.rs`, `queue.rs` and
  `rails.rs` for an order that depends on two sends; the run with the
  cap at one found none.
- `audits/`, `roadmap/`, `HISTORY.md` and the ledgers were not swept:
  they are history.
- The last push's CI: Gate (Linux) run 47582333566 passed. Gate
  (Windows) run 47582333601 failed in one browser test of the desktop
  window on `net::ERR_NO_BUFFER_SPACE`, the second sighting of #446,
  and is recorded there. Nothing was changed for it.
