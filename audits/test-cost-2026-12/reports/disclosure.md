# Progressive disclosure of testing, part by part

The owner's question: could testing work like progressive disclosure?
A thin stored first layer (end-to-end runs, goldens, scripts) that can
be trusted to flag a problem, with an agent building the fine tests it
needs to find the cause and discarding them, so no one manages 200,000
lines of test code.

Ten analysts each read one part of the workspace against one brief
(`disclosure/brief.md`). Their reports are in `disclosure/`, one file
per part. This file is the lead's synthesis of them.

Nothing was built or run for this. Every figure below is a reading,
counted by named test and file, not a measurement. The lead checked a
sample of the analysts' counts against the code (section 7).

## 1. The answer

1. **As the project's way of testing: no. As a tool for named parts:
   yes.** The owner's guess holds: the parts differ sharply.
2. **About an eighth of the test code could go or fold into data.**
   Roughly 23,000 of 179,000 lines, by name. After what replaces them,
   about a tenth. About 94,000 lines were judged to have to stay. About
   60,000 were not read closely enough to say; the largest lump is
   21,400 lines in the search crate.
3. **The idea assumes a shape the workspace does not have.** It
   pictures a mass of fine tests beneath a boundary layer. Here most
   tests already drive a boundary: the real `acq` binary, the daemon's
   protocol, a window's one question, the wire. There is little
   beneath to delete. The mass is many narrow boundary tests, each
   written for one fault or one ruling.
4. **So the move on offer is to consolidate, not to disclose**: many
   one-scenario tests become rows of one table, transcript or golden,
   with rules checked on every row.
5. **Where that is safe follows one question: is there a second,
   independent statement of the right answer?** Section 2.
6. **The best first trial is the MCP crate** (section 6).

## 2. Three kinds of test code

The analysts' findings sort into three kinds, and the kind decides the
fit.

**A. A second statement of the right answer exists. Strong fit.**
The test compares the code with something that is not the code:

- the MCP server against what the CLI prints for the same request;
- a window's list against the search crate's own answer;
- the desktop page against what its `/ask` route answered;
- the store's reads of what an account holds now against the responses
  recorded into it;
- a verb's document against one stored golden.

These tests are tables already, written out one function at a time.
They fold into data, and a failure still says where: if the MCP
differs from the CLI the fault is in the adapter; if both differ from
the golden it is in the shared crates. Nearly all of the 23,000 lines
are of this kind.

**B. Only the example knows the right answer. Poor fit.**
What a search query means, what a price parses to, which stash number
the website shows, what GGG's headers mean. The search crate's
generated checks all compare two spellings of one query; its own files
say so. A meaning that is wrong the same way in every spelling passes
all of them. The hand-counted case is the specification. It can change
form (a table of fixture, query and expected ids) but it cannot go.
The 21,400 unread lines of the search crate are of this kind.

**C. The property is an absence, or needs a forced ordering. Stays
dense.** Never sent twice. No token in any file. No write to the wrong
world or the wrong account. A crash between a write and its rename. Two
processes racing for one price. A cache that answers from before the
store moved. An old file read by a new build. No ordinary run takes
these paths, and a retry or a fallback often hides the fault: the job
still ends "done". Each needs a test that goes there on purpose, and
these are the places where a mistake cannot be undone. This is about
half of all the test code, and nearly all of the daemon, the store's
intent and history, and the code that paces GGG.

**What this says about the idea.** It separates noticing a fault from
finding its cause, and stores only the noticing. But finding the cause
is already cheap here: runs are deterministic, failures print whole
documents and journals, and a stuck wait names what it waited for. The
cost is in the other two jobs: saying what the right answer is (B) and
reaching the rare path at all (C). Those are what the stored tests
hold, and an agent building tests after a failure cannot supply
either, because without them nothing fails.

## 3. The map

Lines are the analysts' counts. "Go or fold" is gross: the tests named
as removable, before what replaces them.

| Part | Test lines | Fit | Go or fold | Must stay | Not judged |
| --- | --- | --- | --- | --- | --- |
| mcp | 8,773 | strong for most | about 3,750, becoming 600–900 of rows | about 4,300 | overlap of two scenario files |
| store | 11,788 | partial: strong for what can be fetched again, poor for intent, history, migration, backup | about 3,900, becoming about 1,000 of data | about 7,600 | about 180 |
| verbs | 10,637 | partial | about 3,070 (1,350 once one golden exists; 1,720 folding to about 400) | about 7,000 | overlap with the CLI |
| cli | 34,991 | partial; it is already the workspace's first layer | 4,300–5,100, into 4–5 transcripts of unknown size | about 9,000 | most of `web.rs` and three more files |
| desktop | 4,771 | partial | about 1,200, becoming one walk of about 300 | about 2,500 | time saved |
| plan | 12,628 | partial: strong for the planner, poor for price writes and tables | about 2,240 (107 now; 1,130 after generator work; 1,003 on a trigger already recorded) | about 10,100 | about 270 |
| daemon, its core | 28,750 | partial; a first layer exists | about 2,100, only once a generator exists | about 17,000 | about 7,500 |
| daemon, its rate-limit half | 8,250 | partial | about 965, each with a condition; 240 more by a table | about 5,400 | small |
| window | 4,850 | strong, and mostly in place | about 410 | about 4,370 | about 270 |
| protocol | 1,306 | strong, and in place | about 200 | about 1,050 | about 50 |
| client | 6,919 | partial | about 190 | nearly all | about 185 |
| search | 45,053 | partial; its parts differ | about 40 | at least 14,000 named | about 21,400 hand-counted cases |
| pacing | 5,072 | its tests are the first layer | 0 | all | none |
| loopback | 211 | in the target shape; keep dense | 0 | all | none |
| transport | 71 | does not apply | 0 | all | none |

## 4. Time and lock are in different places

The two complaints that began this audit do not sit in the same
crates, and neither sits where this idea removes most.

**Time** is in three crates: search (242 of 737 summed seconds), the
CLI (221) and the desktop (115).

- Folding tests saves little of it. The CLI's slow tests are daemon
  scenarios that stay, and merging them into long sessions would lose
  the parallel run and slow the gate.
- About 100 summed seconds could leave the per-change gate with
  nothing deleted. Search's three checks against trade-site captures
  (65 s) need to run only when their inputs change. The pacing crate's
  seed counts could drop on each change and run whole weekly (25 s).
  The MCP crate's counted-tasks file (14 s) measures what a reader
  pays; it is not a correctness test.

**Lock** shows where tests reach past the boundary:

- the store: about 77 tests run SQL on the private connection, pinning
  a schema the rulings call internal; one split of a type cost 108
  edits in its tests;
- the transport seam: 53 changed source lines dragged 881 test lines
  in the daemon;
- the plan crate's `listing_before.rs`: 3 source lines dragged 159;
- the CLI's goldens: one schema bump edited 31 of them for a version
  string a normaliser could mask.

The search crate, the largest, is hardly locked at all: a rewrite of
about 9,000 source lines needed 185 lines of test edits. Its cost is
time and volume.

## 5. Holes found in the first layers that exist

The idea rests on trusting the first layer to flag a problem. The
analysts found places where today's coarse layers would not, whatever
is decided about the rest:

- **Self-judging checks.** The daemon's journal check for pacing
  replays each journal through the daemon's own limiter. The plan
  crate's main property decides coverage with the function under
  test, so a broken folder rule passes every property. Search's
  generated checks compare a query with its own rewrites.
- **The MCP server:** no test checks that a tool that spends requests
  never replaces a running daemon, which may be a person's live run.
  Only the status tool is checked.
- **The store:** every migration test makes its "old" file by
  downgrading a current one. No file written by a released build is
  kept.
- **The loopback guard**, the one thing between another website and
  the Update button: its table lacks rows (no Host header, `[::1]`, a
  host in another case or with a trailing dot), and the weekly
  mutation run does not cover it.
- **The weekly mutation run** covers the rate-limit code and the
  token code only. The daemon's dispatch, queue, refresh and login,
  the store, the verbs and the MCP server are outside it.
- **The mock** never serves a Cloudflare block.
- **The shared test harness** deletes a failed test's world and keeps
  no send journal unless asked.
- **Search:** the reasons of fifteen retired rulings now live only in
  test files. Deleting those tests would delete the reasons.
- **The CLI:** 168 tests (about 13,100 lines) check wording by
  substring where the rulings ask for one golden per wording, and
  `seat_faults.rs` is a ledger of 71 tests, one per fault.

## 6. What the lead recommends

1. **Try it on the MCP crate first.** It is the strongest fit, it is
   small, the CLI is a ready oracle, and the tests that must stay are
   named. Build one runner over rows of "tool call, the CLI command it
   must equal". Convert the pricing and saved-search tests (1,790
   lines). Then plant faults in the adapter's source and compare what
   today's suite catches with what the runner and the kept tests
   catch. One to two days of work and about five hours of machine
   time. **Go on** if the runner catches what the replaced tests
   caught and its rows come to under half the deleted lines. **Stop**
   otherwise. If it holds for the whole crate, 8,773 lines become
   about 6,200, the runner and its rows included.
2. **If it holds, the store's re-fetchable reads next**, because that
   is where the lock is. Then the verbs crate's document golden (half
   a day) and the desktop's drawing tests.
3. **Take the 100 seconds separately.** It needs no new idea and
   deletes nothing: three test groups run when they can matter.
4. **Measure the largest unknown once.** Convert the search crate's
   `counts.rs` (1,548 lines) into a table and see what remains. If
   hand-counted cases compress well, 21,400 lines are in reach; if
   not, the search crate's size is the price of its meaning.
5. **Leave dense what is dense**: the daemon, the pacing code, the
   store's intent and history, the loopback guard. The analysts found
   little to remove there and several holes.
6. **The holes of section 5 are worth closing whatever is decided.**
   None is filed as an issue.

**What would move the other half.** Kind C is half the test code, and
this idea does not touch it. Two things would, and neither is
recommended here: a simulator that makes the rare paths itself
(crashes, disk faults and reorderings injected into the whole daemon),
which is a large build with the self-judging risk of section 5; or
promising fewer behaviours. The suite is large because the tool
promises many specific things, and each promise has an example.

## 7. Limits

- **No measurement.** The analysts ran no builds, tests or mutation
  runs. An earlier estimate in this audit, made by proportion, was six
  times too high when measured. These counts are by named test, which
  should hold better, but only a trial says.
- **Caution was asked for.** Each analyst was told to hunt for what a
  thin layer would miss. "Must stay" is therefore a cautious reading.
- **Coverage.** About a third of the test code was not read closely.
  The search analyst read every test name but opened few of about 265
  hand-counted bodies. The CLI analyst did not classify most of
  `web.rs`.
- **Counts differ in kind.** The CLI's figures are lines of test
  function bodies; others count whole files. The daemon's two halves
  sum to more than the crate's file count because shared helpers were
  counted by both.
- **What the lead checked against the code:** the count of
  `seat_faults.rs` (71 tests) and of the CLI's golden files (82); the
  store's SQL in its tests (131 call sites) and the shape of a
  migration test; the sizes of `counts.rs`, `counted_tasks.rs` and
  `listing_before.rs` and the trigger recorded for the last; what
  `.cargo/mutants.toml` covers; the transport commit's 53 source and
  881 test lines; the three slowest search tests' times. All held.
  The MCP report was read whole; the others by their summaries and
  verdicts.
