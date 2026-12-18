# The support code: what it is and how to attack it

2026-12-18. A third of the test tree is in no test: 58,457 lines of
helpers, builders, tables, harnesses and models beside the 130,532
lines inside test functions. Nobody had looked at it. Seven readers
read all of it, crate by crate, and gave each of its 1,656 helper
functions a role, a reach and a fate; this is their work put together.

- The table: `../data/inventory/support.csv`, one row per helper.
- The seven reports, whole: `support/`. Each ends with what it read
  and what it did not open.
- The brief they worked under: `support/brief.md`.

Sizes are lines of code unless said (43,716 of the 58,457; the rest
is comment and blank). Function lines are exact, from the table.
Lines in types, `impl`s and constants were assigned to a role by each
reader's own count and are estimates. Fates are one reader's
judgement each and were not read twice.

## 1. The answer

The support code is three different things, and only one of them is
overhead.

1. **Test content written as Rust (about 10,000 lines).** Case tables
   and hand-built worlds. A 1,718-line function is 58 scenarios for
   the daemon. Thirty functions in search each type a stash. It is
   data that happens to be compiled.
2. **The strongest checks in the repository (about 16,000 lines).**
   Models, generators, simulations, oracles, the daemon's door and
   clock, the shared process harness. In the pacing crate the support
   code is the test: the test functions are a few lines that call it.
   The readers judged half of all helper lines "keep", and most of
   those are here.
3. **Glue for what the product does not offer (about 12,000 lines).**
   Readers that dig one value out of an answer, builders of things
   that have no constructor, and the same small job written again in
   file after file. 37% of helper lines have a twin somewhere.

The three are rounded and leave out about 6,000 lines of small
drivers, imports and oddments.

So the support code is not a layer to delete. A quarter of it is
cases that could stop being code, a third is worth more than the
tests that call it, and the rest is the price of five or six things
the product never grew. Section 7 is what to do about each.

One more finding matters as much as the sizes: **the support code
and the test bodies are one problem.** The world a test builds, the
question it asks and the value it pulls out of the answer are written
partly in helpers and partly inline, test by test. The readers of the
tests (`inventory-buckets.md` section 7) and the readers of the
support code reported the same repetitions from both sides.

## 2. The anatomy

| what the helper is | functions | lines in them | with types and constants (est.) | share |
| --- | ---: | ---: | ---: | ---: |
| world builder: makes the data or state a test runs on | 491 | 9,796 | 11,400 | 26% |
| model: a second statement of what the product does | 120 | 3,148 | 6,900 | 16% |
| case table: rows of inputs with expected answers | 45 | 4,526 | 6,200 | 14% |
| driver: runs a command, calls a tool, sends a request | 265 | 3,443 | 4,800 | 11% |
| reader: pulls a value out of an answer | 370 | 4,115 | 4,400 | 10% |
| checker: asserts a rule or compares with a recording | 134 | 3,933 | 4,400 | 10% |
| plumbing: isolation, processes, waiting, normalising | 214 | 2,524 | 4,200 | 10% |
| other | 17 | 750 | 1,400 | 3% |

What the readers would do with each helper (function lines only):

| fate | functions | lines | share |
| --- | ---: | ---: | ---: |
| keep: the right thing in the right place | 899 | 16,520 | 51% |
| a data file one runner reads | 72 | 6,811 | 21% |
| one shared version in place of it and its twins | 383 | 5,410 | 17% |
| the product could provide it | 156 | 2,691 | 8% |
| inline it: it serves one test or hides more than it saves | 146 | 803 | 2% |

86% of helper lines use only what a user or another program meets.
The 14% that reach inside are in the daemon (2,197 lines), the store
(830) and the planner (644).

By crate, each a different thing:

| crate | code lines | what its support mostly is |
| --- | ---: | --- |
| search | 12,100 | hand-built stashes (4,200), property checkers (2,400), generators (1,650) |
| daemon | 9,500 | case tables (3,350), fake GGG servers and worlds (2,400), the door and the clock (1,600) |
| cli and client | 7,500 | one shared process harness (two thirds), then the same seeders, readers and runners per file |
| pacing | 2,900 | a model of GGG's limiter, a simulation and an exhaustive search: the specification itself |
| plan | 2,900 | generators, an 832-line copy of old code kept as a reference, scenes |
| mcp, verbs, desktop, window, protocol | 6,700 | three large pieces (1,400 lines) feeding two checks; worlds on disk; readers |
| store | 1,900 | 549 lines are test bodies a macro runs twice; small recorders; readers in SQL |

## 3. The largest pieces

| lines | where | what it is |
| ---: | --- | --- |
| 1,718 | daemon `dispatch.rs` `wire_rows` | 58 scenarios: GGG's answers, a frontend's steps, the expected journal, how each job ends. Data |
| ~900 | pacing `sim/mod.rs` | a simulation of the choke point against a model of GGG, its checks built in. Keep |
| 832 | plan `listing_before.rs` | the listing resolver as it was before a rewrite, kept to prove nothing changed. Its own header says when it retires |
| 729 | client `harness/browser.rs` | a hand-written client for Chromium's control protocol |
| ~700 | cli `harness/mod.rs` | the recorder of command transcripts and its eleven masking rules |
| ~680 | pacing `search.rs` | every ordering of events in small worlds, judged against the interlock's rules. Keep |
| ~650 | search `generated.rs` `impl Body` | writes a generated item as GGG's JSON and fills its unread parts. Keep |
| ~640 | daemon `door.rs` `impl Door` | the handle a daemon scenario holds: requests, waits, journal reads, clock moves. Keep |
| 519 | verbs `documents.rs` `populated` | runs every verb over one world to feed a single rule ("every time carries its age in words") |
| 454 | daemon `queue.rs` `admission_rows` | the submits a client may not make, each with its refusal's words. Data |
| 446 | mcp `counted_tasks.rs` `tasks` | ten player tasks with a script for each door. Data |
| 432 | verbs `documents.rs` `INVENTORY` | where each time's words sit, document by document, restated by hand |

## 4. What is written again and again

- **A world recorded by hand.** The store takes one fake GGG response
  at a time, as raw JSON. So: about 30 stash builders in search and
  217 calls of `fetch_tab` in its tests; 224 calls of `.record(` in
  the store's and the planner's tests; 17 seeders (780 lines) and 95
  `FactsWriter::open` calls in the CLI's tests; an account written "as
  a login leaves it" by hand in 6 places among the frontends and 10
  CLI files. A shared seeded world exists and most files go round it,
  because its builders are private or its world is not the one they
  need.
- **"Ask this and give me the answer."** 15 private `asked` functions
  in search, about 50 copies of a six-job kit (ask, view, counts,
  follow a route, sort value, ids).
- **One rule, checked by hand per file.** "A count's route returns
  what it counted" is written 13 ways in search. "The offer runs as
  printed" has 7 runners and 6 scrapers in the CLI.
- **Unwrapping a protocol answer.** About 50 match-and-panic sites in
  the daemon's tests; the dashboard's errors read by three identical
  functions; seven builders of a submit request.
- **A fake GGG as a closure.** 14 in the daemon's tests, each typing
  the rate-limit header text by hand, beside a mock GGG in the product
  that most of them do not use.
- **A ledger row.** The 16-field job row has no constructor; it is
  written out in the daemon, the MCP, the verbs and the CLI.
- **The thin binding of the shared harness.** The CLI, the MCP and
  the desktop each rewrite `exe`, `command`, `acq` and a login
  wrapper, because the shared file is included by path and can name
  no binary.

## 5. What the tests lean on that the product does not provide

Seven readers, working apart, named the same few gaps.

| the gap | named by | what exists because of it |
| --- | --- | --- |
| No way to state a world: "an account with this tab holding these items" | 5 readers | every world builder that records responses, about 5,000 lines, and the seeding inside test bodies |
| No typed reading of an answer: search's `Answer`, the protocol's `Response`, a page's document | 5 readers | most of the 4,400 lines of readers; string-key digging inside test bodies |
| The send journal has no type, though it is the GGG-side contract | 3 readers | column readers, hand calendar arithmetic, a second parser of the rate-limit header grammar in the client's harness |
| No constructors or defaults: the job row, the snapshot types, a request, a price from text, rate-limit headers from a policy | 6 readers | dozens of field-by-field literals and their builders |
| No scriptable fake GGG | 2 readers | 14 closure servers; GGG's limiter stated twice (the pacing model and the mock) and its headers typed in dozens of places |
| Time, ids and paths vary by run | 2 readers | eleven masking rules and four scrubbers |

## 6. Three things the count does not show

**The product carries doors for the tests.** About 75 `#[cfg(test)]`
sites in the daemon's production files (constructors, hooks, send
paths), and in search a set of functions documented as for the tests
alone (`derived_fresh`, `answer_afresh`, `answer_on`).

**Every search test is a differential test, silently.** The one door
a search test loads and asks through compares each loaded corpus with
a reference load, a second load, a reopened load, an advanced load
and a round trip through the kept form, and computes each answer
twice. A rename in the loader breaks every test in the crate at once,
not only the ones about loading. What it costs in time is measured in
section 8.

**About 3,000 lines stand where a library usually stands.** A client
for the browser's control protocol (729), a transcript recorder and
normaliser (~700), a breadth-first model checker (~680), a virtual
clock (~290), two HTTP clients, about 25 HTML scanners, three
shell-word splitters and a Rust lexer (107). Some have a reason a
library does not meet (the clock models a closed lid). I found no
ruling that asks for the rest.

## 7. How to attack it

In the order I would take them, judged by what each lets go for what
it adds.

**1. Put a rule in the one place every answer passes.** Search
already has one answer door for its tests. Following each count's
route there replaces 13 hand-written versions and checks the rule on
every answer instead of where a file remembered. The same move
elsewhere: the journal's checks already run at every door's end. Adds
a few lines; removes a few hundred; widens what is checked.

**2. Retire what was kept to prove a rewrite.** `listing_before.rs`
(832 lines) and two smaller copies of old behaviour (about 130) say
in their own headers when they go. Under C154 that is the owner's
word and one line per retirement.

**3. Give the product the small things it lacks.** Accessors on the
protocol's `Response`; a typed reading of search's `Answer`; one type
for a journal line; constructors for the job row, a request and the
snapshot types; a price from text; headers from a policy. Each is
small, and each is something a second consumer needs anyway (an agent
reading a journal, the live-run skill). Lets go: most of the readers
(4,400 lines), the submit builders, about 50 unwrapping sites, and the
same digging inside test bodies. The protocol and the core API are the
owner's boundary, so this is his to rule; #598 (one document model per
answer) already asks part of it.

**4. Make a world data.** One file format for "these accounts, these
tabs and characters, these items, these prices, fetched at these
times", written by one function in the store and read by every
crate's tests. Lets go: about 5,000 lines of builders and the seeding
in several hundred test bodies; the worlds become something the owner
can read. Costs: a format to design and keep. The risk is real: a
world two hundred tests share is a world nobody dares edit, so the
shape is many small named worlds, each beside the tests that use it,
not one large one.

**5. Make a case data.** The suite has already found this shape three
times and never named it. In search one 157-line test answers 1,322
rows of a CSV in under a second. In the daemon one 333-line test runs
58 wire scenarios in 0.3 seconds. In the CLI 82 transcript files hold
commands, about a thousand facts that must appear, both streams and
the exit code. With a world as data (4) and typed answers (3), the
largest cell of the inventory (409 tests, 24,294 lines: an ordinary
question at a boundary with a typed answer) is rows for runners like
these, and the 6,200 lines of case tables leave the compiled code. It
moves lines more than it deletes them. What it buys: an edited case
recompiles nothing, a case is readable without Rust, and a new case
costs a row.

**6. One fake GGG.** A model of GGG's limiter exists twice (the
pacing crate's, written from the ground-truth claims, and the mock's)
and its headers are typed by hand in dozens of places. One model that
the mock serves and the tests script would replace the closure
servers. The mock ships in every build, so where the scripting lives
needs design before anyone builds it.

**Keep, and say so:** the models, the generators, the simulation, the
search checkers, the journal oracles, the door and the clock. They
are the part of the suite that does not depend on someone having
typed the right answer.

**Needs the owner's ruling before it is even weighed:** a test-support
crate in place of files included by path (a new dependency edge,
C1), and whether hand-written stand-ins for a browser driver or a
snapshot tool are a rule or a habit.

## 8. A measurement: the always-on reference check in search

Two readers reported that the one door every search test loads and
asks through re-checks each load against a reference several times
and computes each answer twice. Search is a third of all test time,
so I measured it: a temporary switch that returns early from the two
checking functions (`held_to_fresh` and `held_afresh` in
`crates/acquisition-search/tests/common/mod.rs`), the search crate's
tests run alone on this four-core machine, and the switch then
removed.

| the reference check | wall clock | summed over tests |
| --- | ---: | ---: |
| on (the tree as it is) | 88.5 s | 299 s |
| off | 39.2 s | 138 s |
| on again, from the same build | 90.0 s | 308 s |

All 555 tests pass either way. The check is 54% of the search
crate's test time, and it is spread evenly: the 517 tests under a
second fall from 80 s to 39 s together, and the three slowest from
102 s to 39 s. In the full gate search is 242 of 737 summed seconds,
so the check is about 130 of them, more than a sixth of all test
time.

This is not a case for deleting it. It is the crate's proof that a
load from what was kept, a reopened load and an advanced load all
equal a load from scratch, and that an answer read once equals an
answer read afresh. It is a case for asking how often it must run.
Today it runs on every load of every test, most of them over one of
about forty small hand-built worlds, the same worlds again and again.
Run once per world, or as one property over the generated worlds, it
would hold the same rule for a fraction of the time, and a change to
the loader would break one test and not five hundred. With worlds as
data (section 7, attack 4) "once per world" is a loop over the world
files.

Not measured: what the check has caught. Whether any fault was ever
found only by a hand-built world's load, and not by the generated
ones, is in the history and I did not look.

## 9. Limits

- Fates are one reader's judgement per helper. Nothing here was read
  twice, unlike the test buckets.
- "A data file" moves lines out of compiled code; it does not remove
  them. Only "shared", "the product could provide" and "inline" are
  deletions, about 8,900 function lines if every one held.
- No reader ran anything. Whether a shared world or a typed answer
  would in fact shrink the test bodies is a hypothesis until one crate
  is tried.
- The helper table lists functions. Types, `impl`s and constants were
  sized by reading.
- Counts I checked against the code and found to hold: `wire_rows`
  1,718; 224 `.record(` calls in the store's and planner's tests, 147
  of them in one file; 95 `FactsWriter::open` in the CLI's tests; 217
  `fetch_tab` calls and 15 `asked` functions in search; 82 transcript
  files of 9,505 lines; 77 `#[cfg(test)]` sites in the daemon's
  production files. One I could not match: the rate-limit header names
  appear on 180 lines of the daemon's tests, more than the readers'
  "about thirty".
