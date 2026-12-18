# A world as data, a case as data: what the format must say

2026-12-18. Three readers each took a part of the workspace and
found, from the code, what a world file and a case file would have to
say. Their reports are whole under `reports/format/`, with their
brief. This page puts the three together. It is input to a design
(`plan.md`, step 3.3), not the design.

## 1. The answer

1. **A world is a log of what GGG said and when, not what an account
   holds.** All three readers reached this alone. The store is a log;
   the tests depend on order (a tab fetched again with fewer items, a
   tab dropped from a listing and brought back, a tab listed and never
   fetched). So one line kind carries most worlds everywhere: a
   request, GGG's answer, the time it landed.
2. **A second, small layer says what GGG never sends.** The owner's
   prices, policy and saved searches; the account's login; and for the
   daemon a session, a keyring entry, a job row and "now". Damage (a
   corrupt row, an older build's file, a file nobody may read) stays
   Rust, named in the file at most.
3. **The world is the easy half. The case is the hard half.** One
   world format covers about nine in ten worlds in search and four in
   five elsewhere. Cases fold less:

   | part | tests that become rows as they stand | with what added | what stays Rust |
   | --- | --- | --- | --- |
   | search | about 6 in 10 of the hand-world tests | about 8 in 10, once the runner follows every route and a row can say "the same answer as this other question" | generators, the kept file's damage, typed `show` checks |
   | CLI, MCP, verbs | 2 of the CLI's 76 transcript tests are a transcript and nothing else | most, once a case can say four more things: a step that changes the world between commands, a JSON field, a "must not say", a note with its rulings | browser, lifecycle and grid-invariant tests |
   | daemon | about a third of its free-standing tests | the same third; the tables it has already are rows | about a third reach inside, about a third assert while a request is held |

4. **"One statement, two uses" holds for exchanges and not for
   states.** The same lines can be written into a store by a test or
   answered by a test transport to a daemon. The shipped mock serves
   one state, so it could serve the latest answer to each request of a
   log, and no more. Order, the owner's layer and damage are what a
   snapshot cannot say.

These are readers' estimates from reading and keyword counts, not
counts. No file has been converted yet.

## 2. What the worlds hold

| | search | CLI, MCP, verbs, desktop, window | daemon | store and planner |
| --- | --- | --- | --- | --- |
| worlds | about 120 (39 named, about 80 inline) | 110 to 130 | 91 doors opened on a scripted server | about 70 in the store, about 50 in the planner |
| a world is | 3 to 14 items in 1 to 4 tabs, fresh per file | an account, a login, responses with an age, prices, a policy | an ordered script of answers, mostly a marker body on a made-up path | about 3 recorded responses at given seconds |
| statuses | all 200 | all 200 | every kind: 204, 429, 403, 503, silence, delay | mostly 200; some 503, 400, 300 |
| changes after the first question | about 22 tests | 84 CLI tests | the sequence is the test | the timeline is the test |
| the owner's layer | buyouts, 5 files | buyouts, policies, saved searches | none (the daemon is blind to intent) | policies and buyouts in the planner |
| computed | under 10 loops; 3 sites use product constants | about 25 loops; times relative to a test clock | waits built from product constants in about 4 rows in 10 | ids and revisions the store mints |

Item bodies are mostly boilerplate. Six keys are the same on every
item in the frontends' worlds; search fills the same defaults through
one helper and about eight twins. The keys that carry a test's meaning
are few: `explicitMods`, `stackSize`, `note`, `implicitMods`,
`sockets`, `properties`.

## 3. Where the three agree

- An ordered list of responses, each with a time, is the first layer.
- Composition is by adding: "this world, then these further
  responses". Search needs nothing else. A step in the middle of a
  case is the same thing said later.
- Any JSON value must be sayable at any key, because tests send
  malformed bodies on purpose.
- A failure must name the row and show expected against got at one
  place. The CLI's transcripts do this well; the search table prints a
  sentence, and one test runs all 1,322 rows, so the first failure
  hides the rest. The daemon's wire table has the same fault.
- A note and its rulings belong on the row as a field. Today they are
  Rust comments, or a doc comment in another file.
- Rows are written from the rule, never regenerated blind from a run.
- Generators, property tests, models, damage, and anything that holds
  a request open stay Rust.

## 4. Where they differ: the choices a design must make

| choice | search reader | frontends reader | daemon reader |
| --- | --- | --- | --- |
| the syntax | TOML | lines with a verb, then a JSON body | one line per exchange, like the CLI transcripts |
| item defaults | a shorthand that fills defaults, and a way to drop one | none: bodies as GGG sent them, since tests depend on what is absent | one macro, an item with ten fields |
| times | absolute seconds | `now` minus a duration, with the clock pinned | absolute seconds, and "now" as a line |
| beyond adding | nothing | the shared world's six filters by name | presets, a repeat count, product constants with `+ − ×` in number cells |
| the case | a table of named rows: ids, counts, routes, pointer = value, refusal, same-as | today's transcript and four more line kinds | script lines and journal lines with named columns |

My reading of these, for the design note to test:

- **One world format, three case formats.** The first layer is the
  same everywhere, so it should be one format with one writer. The
  questions differ by boundary (a query, a command line, a protocol
  script), and each boundary already has a case form that works. Three
  runners, one per boundary, is what the plan already says.
- **Defaults are the real disagreement.** A shorthand shortens search's
  worlds most and is what the frontends' reader warns against. A way
  through: verbatim JSON is always accepted, and a shorthand is a
  named thing a file opts into. The trial should measure both.
- **Product constants in cells are the daemon's alone,** and they are
  what keeps a row from being rewritten when the spacing changes. They
  can wait for the daemon's turn, which is last.

## 5. The trials the readers named

| trial | size | it has failed if |
| --- | --- | --- |
| search: `acceptance.rs` as a world file and a case table | 16 tests, 1,246 lines, two worlds | more than a quarter of its assertions need Rust; the files exceed about 60% of the Rust they replace; a failure is not a named difference; a retired assertion has no row holding it |
| frontends: the shared seeded world as a world file, its 60 or so tests unchanged; then ten seat-fault tests as case files | one world, ten tests | more than 2 of the 10 need a new line kind; a world needs a default or a Rust callback; a case and its world are longer than the test and its golden |
| daemon: the wire table as a text file read by the runner it has | 58 scenarios, about 1,900 lines with types | the text needs templating past repeat, presets and constant arithmetic; more than about 5 rows need a new step or an escape to Rust; it is not clearly shorter |
| planner: its small worlds as exchange lines written into a store | about 47 worlds | (this one tests the two uses) |

The plan's step 3.2 stands as written, with the files now named:
`acceptance.rs`, and the seeded world with ten seat-fault tests. The
wire table is already data, so converting it buys readability and not
lines; it comes after.

## 6. Found in passing

- Search's research tables identify a row by its position, so one
  inserted row renames every row after it. `tests/language.toml`
  (named rows, coverage checked both ways) is the better model.
- About 330 lines in two search files parse a display dialect back
  into item bodies, and the two disagree on the row-break mark. The
  research scripts could emit the body instead.
- Each of the CLI's 943 `# holds` facts is written twice: in the Rust
  and in the golden.
- The goldens mask every age, though a pinned clock would make them
  exact.
- Hand-written worlds state a request's parameters three different
  ways; a format would derive them from the endpoint.
- About a third of the planner's scenes state values the store mints
  (a revision, a response id). A world written through the store can
  no longer state them, which is a gain: the test stops depending on
  them.
- Following a count's route is written many times in search and
  belongs in the runner. `roadmap/briefs/search-routes.md` takes it
  first.

## 7. Limits

- Shares are estimates, within about ten points. Each reader read part
  of its files whole and sampled the rest; each report's last section
  says which.
- The readers agree on the first layer and disagree on syntax. That
  agreement was reached without a trial, by three readers given the
  same brief, so it is one reading three times and not three
  measurements.
- Nothing here says what a converted file costs to build, or how a
  row's failure reads to an agent. Those are the trial's to say.
