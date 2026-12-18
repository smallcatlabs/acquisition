# The ideas ledger

The file to read first when coming back to this investigation. It says
where things stand, lists every idea raised with its verdict and the
place its evidence is kept, and names what is open. `README.md` beside
it is the first audit's own account and stays as it was written.

Last brought up to date on 2026-12-18.

## 1. How to come back

- **Everything is on one branch:** `test-cost`.
  It was replayed there from the cloud session's branch, each commit
  re-committed and signed by the owner, and every hash this record
  cites, in its commit messages, files and file names, was rewritten
  to the replay's own.
  None of it is on `main`, which stood at `0f8eb5888` throughout: not
  this directory, not the build and CI changes, not the pacing crate,
  not the interlock. A session that starts from `main` sees none of it
  until it fetches the branch.
- **A draft plan exists:** `plan.md`, four tracks from the inventory
  to building, with what is the owner's to decide. It is a draft, not
  a ruling, and nothing in it is on the road.
- **Building happens in other sessions, each from a brief, each on a
  branch of its own from `main`** (the owner, 2026-12-18). The first
  two briefs are `roadmap/briefs/search-routes.md` and
  `roadmap/briefs/search-reference-check.md`. Their results are on
  their own branches, not this one.
- **Prompts for the next sessions are in `prompts.md`.** A session
  started from one leaves a `handoff-*.md` in this directory in place
  of editing this ledger or the plan. Fold those in when this ledger
  is next brought up to date.
- **In a cloud container the gate needs a user who is not root.**
  `tools/as-dev.sh` in this directory runs any command as one:
  `audits/test-cost-2026-12/tools/as-dev.sh tools/gate.sh --docs`.
- **Read in this order:** this file; `plan.md`; then the latest
  findings, `reports/inventory-buckets.md` (what the tests do),
  `reports/support-code.md` (what stands beside them) and
  `reports/design-input.md` (what a world and a case as data must
  say);
  then `reports/disclosure.md`; then `notes/` for the reasoning in
  full; then `README.md` for the first audit.
- **The branch is green.** The full gate passed at `1b44abc64`
  (2,194 tests) and CI passed there. The commits since add records
  only, under the documentation checks.
- **The owner holds a report page** of the first audit in his Claude
  account. It covers the audit only, none of what follows it here.
- **Nothing in this investigation reached GGG**, and no issue has been
  filed since #601.

## 2. Where the investigation stands

The owner's question, 2026-12-16: the tests slow the edit loop and
lock the design; what would relieve that while the application stays
verified?

| Stage | What happened | Where it is |
| --- | --- | --- |
| The audit | Measured the cost, found its causes, prototyped a new footing for the rate limiter, and filed ten decisions as #591–#600 and a bug as #601 | `README.md`, `reports/` (the first nine), `poc/`, `data/` |
| The build | Built on the branch, unattended at the owner's word: the dev build profile (#591), the CI scope (#592), the limiter as its own crate judged by a simulation (#594), a second judge of every send, the interlock (#595) | the branch's commits; `roadmap/briefs/pacing-*.md` and `interlock-*.md`; `roadmap/reviews/` |
| The assessment | The owner asked what was added, removed, gained and lost. Answer: the diagnosis is solid, but more was added than removed | `notes/big-picture.md` |
| The test of the bet | The interlock was wired into the daemon to see what it lets retire. Answer: 6 tests, 426 lines; a measurement shows little more. It buys safety, not deletion | `notes/interlock-outcome.md` |
| The step back | The owner, 2026-12-18: "it seems the result is another layer of complexity that protects the GGG relationship, which is already very effectively guarded. Let's leave it be and take a left turn." He asked for radical ideas, then took them in stages | `notes/thirteen-ideas.md` |
| Stage one | Types, tables and model checking, reported by one agent: a tidy-up, under 1% of the tests | `reports/types-and-proofs.md` |
| Stage two | The owner's own concept, progressive disclosure, thought through and then read against every crate by ten analysts: a tool for named parts, about an eighth of the tests | `notes/disclosure-first-thoughts.md`, `reports/disclosure.md`, `reports/disclosure/` |
| Stage three | The owner turned the question round: reason forward from the product, the code and the tests as they are, by an inventory of what the test code does. Counted by script, then every test read and sorted into six buckets by sixteen readers, a seventeenth reading a sample again | `reports/inventory-first-cut.md`, `reports/inventory-buckets.md`, `data/inventory/` |
| Stage four | The owner on the support code: "a blind spot, and I have no intuition about what it contains and what we might do to reduce or eliminate it." Seven readers read all of it; one of its hidden costs was measured | `notes/support-code-first-thoughts.md`, `reports/support-code.md`, `reports/support/`, `data/inventory/support.csv` |

| Stage five | The owner asked to move to planning and building. A draft plan; three readers on what a world file and a case file must say; briefs for the first two steps, to be built in sessions of their own | `plan.md`, `reports/design-input.md`, `reports/format/`, `roadmap/briefs/search-routes.md`, `roadmap/briefs/search-reference-check.md` |

**The interlock is left as it is, by the owner's word.** It is wired
on the branch. It is neither landed on `main` nor removed, and no work
on it is owed unless he asks.

**The owner's direction now.** First, 2026-12-18: keep exploring
concepts, and lose none of the research or thinking so far; this file
exists for that. Then, the same day, after the inventory: "I'd like us
to start building this out, or fleshing out the investigation so we
can move to planning or design. Many of these changes make good
engineering sense regardless of their impact." `plan.md` answers it.
Asked whether to build in this session or in new ones, he took the
split: finish the thinking and the hand-off here, build elsewhere.
He then accepted the plan's four recommendations, on landing, on small
product additions, on scaffolds and on the world format
(`plan.md` section 5, which also lists what follows and is not yet
briefed).

## 3. The ideas

The numbers are those of `notes/thirteen-ideas.md`, where each is
described. Fourteen, fifteen and sixteen are the owner's.

| # | Idea | State | What is known | Evidence |
| --- | --- | --- | --- | --- |
| 1 | Run what a change can reach; the rest overnight | part built, part found | CI already runs the checks' self-tests only when a tool changes (#592, on the branch). About 100 of 737 summed test seconds could leave the per-change gate with nothing deleted: search's capture checks (65 s), the pacing seeds (25 s), the MCP's counted-tasks file (14 s). The idea as a whole is not explored | `reports/disclosure.md` section 4; `reports/timing.md` |
| 2 | Tests earn their place by measurement | done once | A mutation run over the limiter turned an estimate of 2,500–3,500 removable lines into about 430. The tool works and an afternoon is enough for one file. The weekly run covers the rate-limit and token code only | `notes/interlock-outcome.md` |
| 3 | A budget per crate | filed, not explored | #600 asks the owner | `README.md` |
| 4 | Scenarios as data | found to be the real move, twice | The disclosure reading ended here: what is on offer is folding one-scenario tests into tables and transcripts. Strong for the MCP crate, the store's re-fetchable reads, the verbs' documents, the CLI's seat-fault tests and the desktop's drawing tests. A trial on the MCP crate is designed and not started. The inventory then found the lump it fits (409 tests, 24,294 lines: an ordinary question at a boundary with a typed answer) and that the suite already runs cases from data in three places, each found alone: search's 1,322-row CSV, the daemon's 58-scenario wire table, the CLI's 82 transcripts. What it needs first is a world as data and typed answers | `reports/disclosure.md` sections 2, 3 and 6; `reports/disclosure/mcp.md`; `reports/inventory-buckets.md` section 5; `reports/support-code.md` section 7 |
| 5 | Tier by blast radius | not explored as such | Two inputs exist: the audit found the five invariants held by a few thousand lines, and the disclosure reading sorted the test code into three kinds, of which one (absences and forced orderings) is where a mistake cannot be undone | `reports/disclosure.md` section 2; `README.md`; `reports/constraints.md` |
| 6 | Stop the factory | filed in part, not explored | #599 asks whether a ruling's pin may name a surface. Evidence that the process makes tests: the registry's check blocked a retirement because a ruling named the test; fifteen retired rulings' reasons live only in search's test files; the CLI has a 71-test ledger with one test per fault and 168 tests checking wording by substring | `reports/constraints.md`; `reports/disclosure/search.md`, `cli.md` |
| 7 | Boundary-only tests, enforced by visibility | not explored as such | Most tests already drive a boundary. The exceptions are where the lock is: about 77 store tests run SQL on the private connection, and the limiter's tests reached through its lock | `reports/disclosure.md` section 4; `reports/anatomy-daemon.md` |
| 8 | Assertions in the code and one whole-daemon simulation | part built, rest designed | The pacing simulation exists. For the daemon, the scenario runner exists and what is missing is a seeded generator over it with checks run at the end of every test; about a week. A simulator that injects crashes and disk faults is what would reach the half of the tests no other idea touches, and it is a large build that risks judging itself | `reports/poc-kernel.md`; `reports/disclosure/daemon-core.md`, `kernel.md` |
| 9 | Type it or prove it once | reported | A tidy-up: about 400 lines of scripted checks with confidence, about 640 more unproven, under 1% of the tests. The code already uses a type wherever a type can hold the rule. A model-checking library works on the interlock and is worth reaching for at the next state machine, not for a rewrite. A half-day lint trial is described | `reports/types-and-proofs.md` |
| 10 | Freeze the GGG-facing kernel | not explored | | |
| 11 | Slow and obviously correct | not explored | Nobody has measured what the limiter's cleverness buys on a real refresh; one measurement would say | |
| 12 | Keep the rulings, throw away the tests | not tested; one finding bears on it | The right answers of the search and pricing code live in examples, not in the rulings, and some rulings' reasons live only in tests. An agent writing tests from the rulings and a diff would not recover those | `reports/disclosure.md` section 2 |
| 13 | Cut surface | not explored | #597 (`acq web`: freeze, delete or keep) is one case of it | `README.md` |
| 14 | Progressive disclosure of testing (the owner's) | read against every crate | As the project's way of testing, no; for named parts, yes. About 23,000 of 179,000 lines could go or fold, about 94,000 stay, about 60,000 were not judged. Nothing was measured | `notes/disclosure-first-thoughts.md`; `reports/disclosure.md` |
| 15 | Reason forward from an inventory of what the tests do (the owner's) | counted and read | 2,173 tests, 130,500 lines, and 58,500 lines of support code beside them. The suite is about 2,000 medium tests (median 46 lines). 155 tests take 77% of the time. Every test is sorted into six buckets; two readers agree on 84% to 92% of rows in five of them, and the sixth (overlap) is not usable as a count. By lines: 45% protects the right answer, 22% GGG and the user's secrets and data, 15% keeps the tool working, 14% wording, 4% the tests' own machinery. 75% has its expected answer typed in by hand. 40% holds still something no user meets. 57% comes from a ruling and 13% from a fault. 39% is a forced path or a refusal | `reports/inventory-first-cut.md`; `reports/inventory-buckets.md`; `data/inventory/` |
| 16 | Attack the support code (the owner's) | read whole; one cost measured; nothing built | It is three things: test content written as Rust (about 10,000 lines of code), the strongest checks in the repository (about 16,000) and glue for what the product does not offer (about 12,000). Six attacks are ordered by what each lets go. An always-on reference check in search's test door is 54% of that crate's test time | `notes/support-code-first-thoughts.md`; `reports/support-code.md`; `reports/support/`; `data/inventory/support.csv` |

## 4. What has been learned

The findings that have held up, each with where it was established.
A new idea should be weighed against these before it is tried.

1. **Building the tests costs more than running them.** One large
   daemon test unit and a build profile tuned for the full run were
   the edit loop's cost. (`reports/timing.md`)
2. **The lock has two causes.** In the daemon, tests hold the
   mechanism. In the frontends, tests hold wording and layout.
   (`reports/anatomy-daemon.md`, `reports/anatomy-frontends.md`)
3. **The suite only grows, from three sources no testing technique
   touches:** the process makes tests (every ruling a pin, every
   finding a test, every review a few more); a test costs an agent
   nothing to write; and everything is held to the standard of the
   GGG invariants. (`notes/thirteen-ideas.md`, `reports/constraints.md`)
4. **Adding verification does not remove verification.** The
   interlock made a limiter bug cost a wait and not a refused request,
   and retired 426 lines. (`notes/interlock-outcome.md`)
5. **An estimate by proportion is not evidence.** The one that was
   measured was six times too high. Count by named test; measure by
   planting faults. (`notes/interlock-outcome.md`)
6. **Types already hold what types can hold.** What is left in the
   tests is examples of behaviour: a type can say "this cannot be
   written", not "this is what happens next".
   (`reports/types-and-proofs.md`)
7. **Most tests already drive a boundary.** The mass is not fine
   tests under a boundary layer; it is many narrow boundary tests,
   one per fault or ruling. (`reports/disclosure.md`)
8. **Whether tests can fold follows one question: is there a second
   statement of the right answer?** Where there is, they fold into
   data. Where only the example knows the answer, it is the
   specification. Where the property is an absence or needs a forced
   ordering, a dedicated test must go there. (`reports/disclosure.md`
   section 2)
9. **Finding a cause is already cheap here.** Runs are deterministic
   and failures print whole documents. The stored value of the tests
   is the right answers and the rare paths.
   (`reports/disclosure.md` section 2)
10. **The costly diagnosis is the silent one.** A hang with no message
    took longest; a failure must carry a trace, a diff or a seed.
    (`notes/disclosure-first-thoughts.md`)
11. **Time and lock are in different crates.** Time: search, the CLI,
    the desktop. Lock: the store, the transport seam, the CLI's
    goldens. Search is the largest crate and hardly locked.
    (`reports/disclosure.md` section 4)
12. **Several coarse checks judge themselves.** A check that replays
    through the code under test, or compares a thing with its own
    rewrite, notices less than it seems to.
    (`reports/disclosure.md` section 5)
13. **The suite is large because the tool promises many specific
    things, and each promise has an example.** That leaves three
    levers: promise less, make each promise cheaper to hold, or hold
    the unimportant ones less strictly. (`reports/disclosure.md`
    section 6)

14. **The suite is about 2,000 medium tests.** The median is 46
    lines and nine in ten are under 115; nearly every one is built by
    hand, one at a time. (`reports/inventory-first-cut.md`)
15. **A third of the test code is support code**, 58,500 lines, and
    it is three different things: cases and worlds written as Rust,
    the strongest checks in the repository (models, generators,
    oracles, the door), and glue for what the product does not
    offer. Half of it is right where it is.
    (`reports/inventory-first-cut.md`, `reports/support-code.md`)
16. **Time and volume are two populations.** About 150 tests take
    three quarters of the time; the other 2,000 hold the lines.
    (`reports/inventory-first-cut.md`)
17. **Nearly half the test code protects the right answer**, a fifth
    the things that cannot be undone (GGG, secrets, the user's data).
    Search is a book of worked examples, the daemon a book of rules
    about what must never happen, the CLI where real use left its
    marks. (`reports/inventory-buckets.md` sections 2 and 3)
18. **Three quarters of the test code is examples with the answer
    typed in.** The strong oracles (a second statement, a rule, a
    capture, generated input) are a quarter of the lines and three
    fifths of the time. Cutting time means running those less often,
    never deleting them. (`reports/inventory-buckets.md` section 5)
19. **The slow tests and the locking tests are different tests.**
    The 40% of lines that hold the inside or exact text take 21% of
    the time. Half of the tests that reach inside do so to stage a
    fault that cannot be staged from outside; the other half (302
    tests) have no such excuse. (`reports/inventory-buckets.md`
    section 5)
20. **The suite grows from rulings, not from faults:** 57% of lines
    against 13%, and in the daemon 83% against 1%. Where it learned
    from real use, it learned about answers and words.
    (`reports/inventory-buckets.md` section 5)
21. **The support code and the test bodies are one problem.** A world
    built by hand, a question asked and a value dug out of the answer
    are written partly in helpers and partly inline, about 1,650
    times. Seven readers named the same gaps in the product: no way
    to state a world, no typed reading of an answer or of the send
    journal, no constructors, no scriptable fake GGG.
    (`reports/support-code.md` sections 4 and 5)
22. **The suite has already found cases-as-data three times** and
    never named it: one test over a 1,322-row CSV in search, one over
    a 58-scenario table in the daemon, 82 transcripts in the CLI.
    (`reports/support-code.md` section 7)
23. **A check that runs on every test is a cost nobody sees.** The
    reference check inside search's test door is 54% of that crate's
    test time, about a sixth of the whole suite's, measured.
    (`reports/support-code.md` section 8)
24. **A rewrite's scaffold does not come down when the rewrite
    closes.** Search's per-load reference check was added for the
    corpus layout work (#202, closed 2026-12-15). The planner's
    1,003-line copy of its old resolver stays under a not-doing line
    whose trigger #491 appears to have met. Nothing asks, at a close,
    what was put up to prove the change. (`plan.md` track 1)
25. **Rulings name a quarter of the tests by function.** 184 Pinned
    lines name 112 tests exactly and 50 name prefixes: 485 tests,
    30,300 lines, 150 of them in the daemon. Of the 409-test lump
    that fits cases-as-data, 60 are named that way; the other 349 can
    fold without touching a ruling. (`plan.md` track 3)
26. **A world is a log of what GGG said and when, not what an account
    holds.** Three readers reached this apart. The tests depend on
    order, so one statement can serve a test and a fake GGG only as
    exchanges, never as a snapshot. A small second layer holds what
    GGG never sends: the owner's prices and policy, a login, and the
    daemon's own state. (`reports/design-input.md` sections 1 to 3)
27. **The world is the easy half and the case is the hard half.** One
    world format covers four in five worlds or more. But only 2 of the
    CLI's 76 transcript tests are a transcript and nothing else, about
    6 in 10 of search's hand-world tests are rows as they stand, and
    about a third of the daemon's free-standing tests. These are
    readers' estimates; no file has been converted.
    (`reports/design-input.md` section 1)

## 5. What is open

**The owner's to decide.**

- #591 to #600, ten rulings, all open. The work for #591, #592, #594
  and #595 is built on the branch and waits on them.
- Two pacing faults the audit surfaced, neither fixed: #593 and #601.
- The interlock: keep and land it, or take the wiring out.
- One more limiter test meets the bar for retirement
  (`account_rules_are_paced_per_account`), but a ruling names it as
  its pin.
- Whether any of this record should be on `main`. (2026-12-18:
  "keep it on this branch for now.")
- Three things the support-code reading leaves to him: small
  additions to the protocol and the core API so tests stop digging
  (his boundary; #598 asks part of it); a test-support crate in place
  of files included by path (a new dependency edge); and whether
  hand-written stand-ins for a browser driver and a snapshot tool are
  a rule or a habit. (`reports/support-code.md` section 7)

**Designed and not started.** Each has its stop rule where it is
described. `plan.md` puts the newer ones in order.

- The trial of folding tests into rows, on the MCP crate: one to two
  days and about five hours of machine time. (`reports/disclosure.md`
  section 6)
- One measurement of the largest unknown: turn search's `counts.rs`
  into a table and see what remains of 21,400 hand-counted lines.
- Taking about 100 summed seconds off the per-change gate.
- The lint trial: two scripted checks moved into a lint list, half a
  day. (`reports/types-and-proofs.md` section 4)
- The six attacks on the support code, in order: a rule in the one
  place every answer passes; retiring what was kept to prove a
  rewrite; the small things the product lacks; a world as data; a
  case as data; one fake GGG. The first two have briefs and are being
  built in sessions of their own (`plan.md` section 4); the rest are
  not started. (`reports/support-code.md` section 7)
- The trial of a world and a case as data, on search's
  `acceptance.rs` and on the shared seeded world with ten seat-fault
  tests, and the design note after it. (`reports/design-input.md`
  section 5; `plan.md` steps 3.2 and 3.3)
- Asking of the 302 tests that reach inside on an ordinary path
  whether the boundary could answer.
  (`reports/inventory-buckets.md` section 5)
- Redrawing the buckets where they did not fit, if the table is to be
  used again. (`reports/inventory-buckets.md` section 6)

**Not yet explored.** Ideas 3, 5, 6, 7, 10, 11 and 13 of section 3,
idea 12 as it was stated, and the whole of 8.

**Found and not filed.** The holes in today's coarse checks:
`reports/disclosure.md` section 5.

**Measurements owed.**

- The edit loop and CI times after the build and CI changes; the
  audit's figures are from before.
- Past live-run journals replayed against the simulation's model of
  GGG, the cheapest check that the model is right.

## 6. The record

| Where | What it holds |
| --- | --- |
| `ideas.md` | This ledger |
| `plan.md` | The draft plan: the aim and its three numbers, four tracks with what each removes, the order, and what is the owner's |
| `README.md` | The first audit: what is being decided, the measurements, the decisions filed |
| `reports/` | The audit's nine reports; `types-and-proofs.md`; `disclosure.md` and the ten analysts' reports under `disclosure/`; `inventory-first-cut.md` and `inventory-buckets.md`; `support-code.md` and the seven readers' reports under `support/`; `design-input.md` and the three readers' reports under `format/` |
| `tools/as-dev.sh` | Runs a command in the checkout as a user who is not root, which the gate needs in a cloud container |
| `roadmap/briefs/search-routes.md`, `search-reference-check.md` | The briefs of the plan's first two steps, each built in a session of its own on a branch from `main` |
| `data/inventory/` | One row per test (`tests.csv`, made by `inventory.py`); each test's six buckets (`judged.csv`), the sample read twice (`second-reading.csv`), the readers' brief (`rubric.md`) and the script that prints the tables (`pivot.py`); one row per helper function (`support.csv`) |
| `notes/big-picture.md` | What was added, removed, gained and lost, and what was left untouched, before the interlock was wired |
| `notes/interlock-outcome.md` | What wiring the interlock bought, the mutation measurement in detail, the review's points left open |
| `notes/thirteen-ideas.md` | The thirteen ideas, mild to wild, and the pattern they attack |
| `notes/disclosure-first-thoughts.md` | The first analysis of progressive disclosure: the four jobs of a test, what other fields know, the hazards, the rules that would make it work, and what the later reading changed |
| `notes/support-code-first-thoughts.md` | The first picture of the support code and the idea underneath it (the suite's own language for the product), and what the reading changed |
| `poc/`, `data/` | The audit's prototype and its raw timings and mutation results |
| `roadmap/briefs/pacing-1.md` to `pacing-4.md`, `interlock-design.md`, `interlock-1.md` to `interlock-3.md` | The briefs the build followed |
| `roadmap/reviews/pacing-*`, `interlock-*` | Every cold review of that build, saved whole |
| `git log origin/main..origin/test-cost` | The build itself, one story per commit |

## 7. Keeping this ledger

When a new concept is explored:

1. Give it a row in section 3, or bring its row up to date.
2. Save the thinking whole under `notes/` and any investigation under
   `reports/`, and name both in the row.
3. Add to section 4 only what held up against the code, and correct a
   line there that a later finding overturns.
4. Move what is decided or done out of section 5, and add what the
   new work leaves open.
5. Change the date at the top.
