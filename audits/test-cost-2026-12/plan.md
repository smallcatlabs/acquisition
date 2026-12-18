# A draft plan: from the inventory to building

2026-12-18. A draft for the owner to change. It is not a ruling and
nothing in it is on the road (`roadmap/README.md`). It follows from
`reports/inventory-buckets.md` and `reports/support-code.md`; the
ledger is `ideas.md`.

The owner, 2026-12-18: "I'd like us to start building this out, or
fleshing out the investigation so we can move to planning or design.
Many of these changes make good engineering sense regardless of their
impact."

## 1. The aim, and how we will know

Make each thing the tool promises cheaper to hold, without weakening
what guards GGG, the user's secrets and the user's data.

Three numbers, taken before the first step and after every one:

| | now |
| --- | ---: |
| compiled test code (lines in tests, and code beside them) | 130,532 and 43,716 |
| test time summed over tests | 737 s |
| the edit loop: one line changed in search, and in the daemon, to a test result | not yet measured on this branch |

Two rules, from what this investigation got wrong before:

- **Every step names what it removes, in the commit that makes it.** A
  step that adds and removes nothing in that commit or the next stops
  there.
- **No total is promised.** The one estimate this investigation
  measured was six times too high. Each track starts with a
  measurement or a trial, and has a rule for stopping.

## 2. What is not touched

- The tests that hold GGG, secrets and data on a forced path (a crash,
  a race, a damaged file): about a fifth of the suite, and the part
  where a mistake cannot be undone.
- The models, generators, the pacing simulation, the search checkers,
  the journal checks, the daemon's test door and its clock.
- The interlock, which the owner left as it is.

## 3. The tracks

### Track 1: take down what was put up to prove a rewrite

Remove only. Two of the suite's costliest second statements are
scaffolds of work that has closed.

| step | what goes | what it needs |
| --- | --- | --- |
| 1.1 Search's reference check runs once per world and as one generated property, not on every load of every test | About 130 of 737 summed seconds (measured: 54% of search's test time). No line of the check is deleted | First, plant faults in the loader and see what only the per-load check catches. It was added for the corpus layout work (#202, closed 2026-12-15). A change to a crate's shared test door, so a cold review |
| 1.2 The planner's copy of its old listing resolver (`listing_before.rs`, 1,003 lines) | The file | The owner's word: `decisions/pricing.md` says "not until a change to the maker would have the reference rewritten to follow it", and #491 (closed 2026-12-16) rewrote it to follow the maker. And C154's line, "held by", which a fault-planting run over the maker must name |
| 1.3 The store's writers of an older build's rows (about 130 lines) | Those helpers | As 1.2 |

### Track 2: the small things the product lacks

Each adds a little to the product and deletes more beside the tests,
in the same commit. Each is ordinary good engineering and something a
second consumer would want anyway.

| step | what is added | what goes | whose |
| --- | --- | --- | --- |
| 2.1 One check, in the one door every search test asks through, that a count's route returns what it counted | about 40 lines | 13 hand-written versions; the rule is then held on every answer | a session's |
| 2.2 Constructors and defaults: the job row, the snapshot types, a submit request, a price from text, rate-limit headers from a policy, named answers for the ladder | a few lines each | 60 job-row literals in tests, seven submit builders, the snapshot builders written per file, header text typed by hand | additive; see section 5 |
| 2.3 A typed reading of an answer: accessors on the protocol's `Response`, and on search's `Answer` | methods, no wire change | most of about 4,400 lines of readers; about 50 unwrap-or-panic sites; string keys inside test bodies | touches the protocol; #598 asks part of it |
| 2.4 One type for a line of the send journal, which is the GGG-side contract and has none | one struct | column readers, hand calendar arithmetic, a second parser of the rate-limit grammar in the client's harness | needs a short design: which crate may hold it under C1's edges |

### Track 3: a world as data, then a case as data

The large one, and the only one that needs a design. The suite
already runs cases from data in three places (search's 1,322-row CSV,
the daemon's 58-scenario wire table, the CLI's 82 transcripts), and
the mock already serves a world from a data file.

| step | what it is |
| --- | --- |
| 3.1 Requirements | Done: three readers found, from the code, what a world file and a case file would have to say (`reports/design-input.md`). A world is a log of what GGG said and when, with a small second layer for what GGG never sends. The world is the easy half and the case the hard half |
| 3.2 A trial on two different consumers | Search's `acceptance.rs` (16 tests, 1,246 lines) as a world file and a case table; the shared seeded world as a world file with its tests unchanged, then ten of the CLI's seat-fault tests as case files. Measured before and after: lines, build time, and planted faults caught. Each reader's own rule for a failed trial is in the design input, section 5 |
| 3.3 A design note | The format; where its one writer lives; one runner per boundary; how a failure reads (it must name the row and show the difference); how a ruling cites a row. And the three choices the readers split on: the syntax, whether an item has defaults, and how a time is written |
| 3.4 Crate by crate | Search first (half of the 409-test lump), then the planner, the CLI, the verbs and MCP; the daemon's tables last |

Stop rule for 3.2: if the two files do not lose at least a third of
their compiled lines with every planted fault still caught, stop and
write down why.

Of the 409 tests in the largest lump, a ruling's Pinned line names 60
by function or prefix. The other 349 can fold without touching a
ruling. Across the whole suite a ruling names 485 tests that way, 150
of them in the daemon, which is where #599 would be needed.

### Track 4: one fake GGG

Design only, after 3.3. GGG's limiter is modelled twice (the pacing
crate and the mock) and 14 test servers type its headers by hand. The
mock ships in every build, so where test scripting lives has to be
settled before anything is built.

## 4. Order

1. Now, needing nothing from the owner: 3.1 (done), the fault
   planting for 1.1, step 2.1, and the edit-loop measurement.
2. On the owner's word, given 2026-12-18 (section 5): 2.2 to 2.4,
   and 1.2. Not yet briefed.
3. Then 3.2 and 3.3; then 3.4 once he has read the design.

When he accepts a track, each step becomes an issue and a brief, as
the repository does it. No issue is filed yet.

**How the first steps run.** The owner, 2026-12-18, agreed to finish
the thinking in the investigating session and build in sessions of
their own, each from a brief and each on a branch of its own from
`main`:

| step | brief | what comes back |
| --- | --- | --- |
| 2.1 | `roadmap/briefs/search-routes.md` | eighteen route helpers in thirteen files become one; whether the rule can sit in the tests' one door, by a measured time |
| 1.1 | `roadmap/briefs/search-reference-check.md` | which planted faults only the reference check catches, the cheapest form that still catches them, and the edit-loop time in search |

A session in a cloud container runs as root, and the gate needs a
user who is not: `tools/as-dev.sh` beside this file runs any command
as one.

## 5. What is the owner's

**Answered, 2026-12-18.** The four questions below were put to him
with a recommendation each, and he answered: "i accept all your
suggestions". What that settles, in the words recommended:

| question | the answer |
| --- | --- |
| 1. How finished steps reach `main` | One at a time, as each reports green. Each session's close gives what to judge it by: lines removed against lines added, the gate's result, the outside review's answer. Whether `main` is open at that moment is still his to say when a step is ready |
| 2. Small product additions for the tests' sake | A session may take constructors and defaults, and read-only accessors that change no wire shape, no stored format and no dependency edge, and lists each in its close so he sees the surface grow. A type for a line of the send journal comes to him as a short design first |
| 3. Scaffolds | The planner's copy of its old resolver (`listing_before.rs`) and the store's older-build writers go once a fault-planting run names what else holds what they hold, and not before. And one question is added to the session-close procedure: what was put up to prove this change, and does it come down? A question, not an automatic removal |
| 4. The world format | A tool of the tests alone until a second real consumer asks. The design note proceeds on that and says what would change if the tool were to offer it |

None of the four is written into `decisions/` as a ruling: he was
offered that and has not asked for it. What follows from them and is
not yet briefed: steps 2.2 and 2.3; a short design for 2.4; the
fault-planting run for 1.2 and 1.3; the one line for the
session-close skill, which is a change to a workflow and so wants an
outside review; and the design note, which he set aside for a session
of its own.

The questions as they were put:

1. **Where this is built and how it lands.** `main` has not moved
   since this branch left it (`0f8eb5888`). The branch is 52 commits
   ahead and carries the build profile (#591), the CI scope (#592),
   the pacing crate (#594) and the interlock (#595), all waiting on
   rulings. Work stacked here lands only after them, or by picking
   commits out. A fresh branch from `main` for Tracks 1 to 3 would
   keep each step landable alone.
2. **Additions that move no boundary.** My reading of C170: a
   constructor or an accessor that changes no wire shape, no stored
   format and no dependency edge is a session's to take and record. A
   typed journal line is the nearest thing to his boundary. One word
   from him settles the reading.
3. **Scaffolds.** Whether 1.2's trigger is met; and whether a
   rewrite's scaffold should come down when the rewrite closes, as a
   standing rule. Today nothing asks.
4. **Is the world format for the tests alone, or something the tool
   offers?** Recommended: the tests alone until a second consumer asks
   (principle P2).
5. **Later, and only if Track 3 reaches the daemon:** #599. And two
   that nothing here depends on: a test-support crate in place of
   files included by path, and whether hand-written stand-ins for a
   browser driver and a snapshot tool are a rule or a habit.

## 6. What is not known

- What search's per-load check catches that a per-world check would
  not.
- What holds the planner's maker if the reference goes.
- What a converted file costs to build. The audit found building
  tests costs more than running them; whether data files change that
  is the trial's to say.
- How a failure in a row reads to an agent, against a failure in a
  named test.
- Which of the 302 tests that reach inside on an ordinary path could
  be asked at the boundary.
