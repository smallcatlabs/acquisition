# What the tests cost, and what would remove the cost

> This is the first audit's own account, as it was written. The
> investigation went on after it: `ideas.md` beside this file is the
> ledger of every idea raised since, its verdict and where its evidence
> is, and it is the file to read first when coming back.

The record of an investigation the owner asked for on 2026-12-16. Its
question: the test suite slows the edit loop and makes design changes
expensive; what would relieve that while the application stays
verified? He then sharpened it twice: which self-chosen constraints
cost more than they earn at this stage, and what would remove the need
for test code at its root, since slowing growth only postpones the
problem.

One session led it at `cc7541aba` with eight sub-investigations, whose
reports are under `reports/`, and one prototype, under `poc/`. Nothing
in the product changed and nothing reached GGG. Every time below was
taken on a 4-core Linux cloud machine and is a ratio to re-measure,
never a budget. Line counts are counts; the estimates of what could be
deleted are one session's census with wide error bars, and are marked
as estimates.

## What is being decided

Whether to change what the project's tests are for.

Today one tool holds everything: a hand-written example, pinned for
good. It holds "a bug here could cost the GGG registration" and "this
refusal says these words" at the same strength, and every finding adds
more of it. The proposal is to hold three different things three
different ways, so that most findings stop producing test code at all.

There are three levels of answer:

- **A. Keep the paradigm, take the quick wins.** A four-line
  build-profile change and a CI scope change. The edit loop gets two to
  five times faster and CI about four times faster. The growth and the
  design lock stay.
- **B. A plus a new footing for the daemon's pacing core.** The rate
  limiter's arithmetic becomes a small crate with no I/O, checked by a
  seeded simulation against an independent model, behind a 160-line
  safety interlock that is checked exhaustively. This is where the
  design lock is worst and the stakes are highest.
- **C. B plus the frontends and the governance.** Stop pinning wording
  and layout by literals, freeze or delete `acq web`, hold each
  answer's shape once, and make rulings pin surfaces where they now pin
  test function names.

**Recommendation: C, in the order A, B, C, each as its own step with a
stop after it.** A is safe on its own. B was prototyped here and the
numbers are below. C is mostly deletion, and deletion is the only thing
that has ever moved these numbers in this project.

## What was found

**1. Running the tests is not the cost; building them is.** All 2,151
tests run in about 194 s, and that time is real work: search's capture
replays and generated cases (about 310 of 821 test-seconds), the
headless browser (about 180), and the journeys that start a daemon.
Launching processes is 3 to 4% of it, and waiting out the mock's
real-time windows about 30 seconds. The loop is slow for other reasons:

- *One giant test unit.* The daemon's tests live inside its `src/`, so
  its test build is one 56,000-line unit. Changing one line of a daemon
  test and re-running that module takes about 40 s. Search's test
  binary is the same shape: 31 s per test edit, and 126 s after a
  source edit.
- *A build profile tuned for the full run.* The workspace compiles at
  opt-level 1, which keeps the full run short and makes every edit pay
  for optimisation. A store edit rebuilds every test binary in 81 s.
- *CI testing its own checks.* A push takes 20 to 22 minutes in CI. The
  product gate is about 5 of those. `arch-check-breakers.sh`, which
  tests the architecture check itself, is 15 to 19 minutes, on every
  push, and every failure it has recorded was its own rot.

**2. The design lock is concentrated, and has two different causes.**

- *In the daemon, tests hold the mechanism.* About 55% of the daemon's
  scenario tests reach inside (91 reach the shared lock, 49 the choke
  point's internals). Reworking the stop mechanisms cost 18,500 test
  lines for 310 source lines; the lanes step cost 6,500. The pacing
  oracle most tests use is circular: it replays the journal through the
  production limiter, so the limiter is judged by itself.
- *In the frontends, tests hold the presentation.* One refusal sentence
  is 14 literals in 9 files and 20 golden lines. One search answer is
  pinned five times. A 36-line source change rewrote 31 goldens because
  a version banner is printed into 37 of them. Refactors that keep the
  words are nearly free: splitting the CLI's `main.rs` moved 8,070
  source lines and touched 2 test lines.

**3. The suite grows with findings, and nothing shrinks it.** There are
about 215,000 lines of tests and fixtures against 125,000 of source,
and the last three weeks added 2.2 test lines per source line. Since
the retirement rule (C154) there have been 758 retirement lines in
commit messages, 67 test files added and 3 deleted. A finding becomes
a test; a test needs a named holder to leave; so the count only rises.

**4. The mass is not where the risk is.** Of the daemon's 264 scenario
tests, 202 (12,590 lines) are about usefulness: does the job finish,
does the queue drain. 25 are about what reaches the wire, 12 about
never re-sending through a block, 17 about secrets. The five invariants
are held by a few thousand lines. The other two hundred thousand hold
usefulness, wording, layout and mechanism.

**5. The apparatus fits a later stage than the project is at.** One
release, one user (all 81 user-reported issues are the owner's), and
the core design is still moving: three whole-architecture
investigations in six weeks, the GUI direction changed, the storage
layout changed. What is settled and costly to break is small: the five
invariants, the GGG ground truth, and the owner's files on disk.
Everything else is held as if it were equally settled.

**6. What actually finds faults is not the bulk.** Of the product
faults CI caught that the session did not already know about, four of
six came from random-seed property tests in search and two from the
Windows gate. Mutation testing found four test gaps. Cold reviews,
seats and live runs found the rest of what the record shows.
Hand-written example tests almost never fail in CI on a product
regression. (They may catch faults before the push; the local gate's
verdict file is not kept, so the record cannot say.)

**7. This was asked twice before, and the answers did not hold.**
`roadmap/TEST-SHAPE.md` (2026-10-29) and the whole review's
`findings/tests.md` both said "the suite is not slow" and "deletion
alone will never shrink this". Their recommendations lapsed for
reasons that are now visible: a relaxation that did not fail the gate
was reviewed back in; a check moved to CI was moved back because a
push goes out on local green; a number measured once was never
re-measured (the breakers were "no wall time" in October and are the
critical path now).

## The reframing

A test answers one of three questions:

| Question | Stakes | Held today by | Held instead by |
| --- | --- | --- | --- |
| **Safety.** Can this harm the GGG relationship or the owner's irreplaceable files? | Severe, silent | Example tests of the mechanism, plus greps | A small part that fails closed, checked exhaustively, with types that make the wrong call uncompilable |
| **Usefulness.** Does it do its job: finish, pace well, count right? | A wait, or a wrong number | Hand-written scenarios, one per finding | Generated cases judged by an independent model or a property; a finding becomes a seed or a data row |
| **Presentation.** Does it say it this way, lay it out this way? | Low, and a person sees it | Literals in many files, whole-page goldens | One regenerated snapshot per surface, read as a diff; or nothing yet |

The first row is what makes the other two safe to lighten. If a bug in
the limiter can no longer put a bad request on the wire, then the
limiter's tests guard waiting time, and can be held by cheaper means
without the registration riding on them.

The growth law changes with it. Today test code grows with the number
of findings, about a hundred tests a week. Under this framing, code
grows with the number of surfaces (about ten) and the features of the
generators, and a finding adds a 10 to 50 line data row that is not
compiled and not in the edit loop.

## The shifts

Each with what was measured, what it would remove, and the best
argument against it. Line figures are estimates unless they are counts.

### 1. A safety interlock, and a permit the transport requires

A second, deliberately simple judge sits between the limiter's "go"
and the transport. It knows only the rules GGG's headers state and its
own sends, shares no code with the limiter, and can only say no. A
send needs a permit that only the interlock can mint, and the
transport's one send function takes that permit, builds the URL and
bearer from it, and reports the answer back itself.

*Measured* (`poc/`, and `reports/poc-kernel.md` section 8): 163 lines
of code. With it on, none of 15 bugs injected into the limiter put a
violation on the wire, across 10,000 seeded runs in two worlds each.
With it off, the same bugs failed up to 9,746 of 10,000 runs. On the
correct limiter it removed every 429 the limiter earns by itself (187
in 10,000 runs, from the deliberate "one over" discovery send) and jobs
finished 0.6% sooner. The interlock alone was then checked over every
ordering of events in three small worlds, 22.1 million states, with no
counterexample; seven of seven injected interlock bugs were caught,
each within a second.

*What it removes directly:* little. About 2,500 to 3,500 test lines,
about 600 lines of `arch-check.sh` and about 60 breaker cases. Its
worth is that it changes what the rest must guarantee.

*Against it:* the first interlock had three real holes and still passed
10,000 runs behind a correct limiter. They only appeared when a broken
limiter drove it. "Small, therefore right" was false; it is right
because it was attacked and then enumerated. It also cannot see what no
local judge can: other tools spending the same account's limit, a
policy GGG reshapes before the next answer, or a Cloudflare block,
which stays its own mechanism. And it needs memory pruning before
production, which needs its own check.

*The owner's:* the pins of invariant 1; that the discovery send becomes
a HEAD where the route is unlearned (C219); that an unreadable closures
file reads as closed, not open (C217).

### 2. A pacing kernel with no I/O, a simulation as its judge, and timelines for a person

The limiter is already free of I/O: every method takes `now`. Moved to
its own crate it compiles and tests in about a second. A seeded
simulation then generates worlds (policies, routes, accounts, latencies,
lost answers, bare 503s, policies renamed mid-run), drives the limiter
the way the choke point does, and judges every run against a model of
GGG's server written from the ground-truth claims alone: spacing against
the literal 200 ms, one unanswered send per lane, no 429 the server was
not entitled to give, and every job finishes. A handful of scripted runs
are drawn as text timelines and held as snapshots, so a person can read
what the limiter did:

```
                0s                  5s                  10s                 15s                 20s                 25s                 30s
                |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |
list@a out      H=G===..~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~...G===.G===
        in        +  +                                               +     +
tab@a out       H===.G===~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~G===..G==
        in         +    +                                         +     +
p0@a 4/10s      222233##############22222222222222222222_________111222333######################
legend: out: H HEAD sent  G GET sent  = unanswered  . job queued  ~ limiter says wait
        in:  + headers came (2xx)  ! 429
        window row: the server's count at each column's end, # = full
```

*Measured* (`reports/poc-kernel.md`): edit a kernel function and see
1,000 simulated worlds and the timelines in 1.25 s, against 16.5 s for
one row of today's `spec.rs` and about 40 s for a daemon scenario test.
10,000 worlds take 4 s. Of 15 injected limiter bugs the simulation
caught 12, ten of them within 20 seeds. Today's `spec.rs` caught 14,
three of those only because a test hung. Each missed something the
other caught.

**It found a real latent defect on its first day.** Where one policy
carries both an `Account` rule and an `Ip` rule, the limiter keeps one
shared state for it, so one account's newer report replaces another
account's full window and the second account is admitted into a 429.
An existing test pins that shared state as correct
(`mixed_scope_and_accountless_sends_use_the_shared_state`). No route the
daemon sends on today has such a policy: ground truth N23 shows it only
on the legacy `get-stash-items` endpoint. It is latent, and it is the
kind of fault an example test cannot find, because the example encodes
the author's belief.

*What it removes:* about 1,000 to 1,500 lines of `spec.rs` at once. The
larger prize is the 202 usefulness scenarios (12,590 lines) and the
4,000 to 6,000 lines of harness that exist only to make async code
deterministic, as the choke point's decision logic moves into the
kernel behind it.

*Against it:* a model is its author's reading of the claims, and here
the model and the driver had one author. The simulation missed a
dropped safety margin that breaks 23 `spec.rs` tests. So the answer is
not "properties only": the header grammar, the ETA arithmetic and a few
exact examples stay, the latter as timelines.

*The owner's:* a new crate in the C1 table; the daemon "Not doing" line
"the limiter as a crate of its own"; C33, since the model would become
the limiter's spec.

### 3. Stop pinning what the stage says should move

Wording and layout are the session's to change at will, and a person
sees them. Hold each surface's words with one regenerated snapshot,
read as a diff at commit, and delete the literals that repeat it. Take
the version banner out of the goldens. Replace asserted sentences with
a reason kind (a stable enum) where a test must tell refusals apart.

*What it removes:* an estimated 10,000 to 20,000 test lines and 0.5 to
0.8 MB of goldens.

*Against it:* agents read these words through MCP, and seats found real
faults in wording. But those faults were found by seats, reviews and
the owner, not by the literals; and a snapshot still shows every changed
word. The real risk is blind regeneration, which a hook can answer by
requiring each changed golden to be named in the commit message.

*The owner's:* C153 and C154 as they apply to low-stakes surfaces: a
wording pin may be deleted without a named holder.

### 4. Freeze or delete `acq web`

It is ruled the secondary surface (C191), and it carries 12,900 source
lines, 11,600 test lines, 860 KB of raw-HTML goldens (73% of all golden
bytes) and 65 seconds of test time, with 154 commits in a month.
Freezing it means keeping the code and cutting its tests to a few smoke
tests. Deleting it removes all of it and a growth front.

*The owner's:* C139, C191, C202, and what the loopback listener's
second consumer is (C207).

### 5. Derive, don't duplicate

Twenty MCP tests re-check documents the CLI's tests already check; 18
tests each prove a printed command "runs as printed"; the route table
is kept three times; the journal checker exists in three languages; one
search answer's shape is indexed 447 times across five crates. One
document model per answer, rendered by each frontend, with a frontend's
tests holding only what its adapter adds, which is what C122 already
says.

*What it removes:* an estimated 6,000 to 9,000 lines, and the fan-out
that makes one answer's shape an edit in five crates.

*Measured, and it changed the advice:* `acq` and `acq-mcp` are binaries
with no library entry, so the CLI suite launches `acq` 2,087 times and
starts 82 daemons. That looked like a large cost. It is not: `acq`
starts in 4 ms, and calling functions in-process would save 7 to 9 s of
a full run. A library entry for the frontends is worth doing only for
what it would remove structurally (the rule and the gate stage that
keep test-built and plain-built executables identical), and it can
wait.

*The owner's:* C202 (the desktop window deliberately shares nothing
with `acq web`).

### 6. Types take over checks

A typed job kind, the permit above, a refusal enum, newtypes for route
and account. Each replaces a grep in `arch-check.sh` and the breaker
cases that test the grep.

*What it removes:* an estimated 1,500 to 3,000 test lines, 700 to 900
of `arch-check.sh`'s 1,362 lines, and 100 to 130 of the 206 breaker
cases.

### 7. Make the reductions stick

- **Run the breakers when their subject changes.** On pushes that touch
  `tools/`, `.githooks/`, `.github/` or `.cargo/mutants.toml`, and
  weekly. CI drops from about 21 minutes to about 6.
- **Pin a ruling to a surface, not a function name.** 695 test names
  begin with a ruling id and about 160 are cited from checked
  documents, so renaming or merging a test is a governance edit. (Two
  of the names AGENTS.md cites for invariant 3 are row labels inside a
  table test, not functions.)
- **A budget that fails the gate.** Test lines per area, checked. The
  project's own record says only two things ever moved bytes: a limit
  that fails the gate, and a step whose work was deletion.
- **A re-measure trigger on every keep.** The breakers stayed because
  of an October measurement that inverted.

## Quick wins, measured

Second-round measurements (`reports/levers.md`), each compared within
one session on one machine.

| Change | Effect | Cost | Whose |
| --- | --- | --- | --- |
| **Build the workspace at opt-level 0, keeping search, store and plan at 1** | Daemon test edit 40 s → 7.9 s. Store edit to every test binary 81 s → 38 s. Cold build 455 s → 334 s | The full run is 5 to 15% slower (about 194 s → 211 s). Six CPU-bound tests run over twice as slow; none comes near a timeout. The same tests pass and fail | The owner's: the profile carries his rulings |
| **Run the breakers when a tool changes, and weekly** | The Linux CI run drops from about 21 minutes to about the gate's own 5 or 6 | Tool rot on a push that touches no tool shows up within a week, where it shows the same day now | The owner's |
| **A fast tier**: a nextest profile that leaves out the process journeys, the browser and search's corpus sweeps | 1,504 tests (70%) in 27 to 31 s, with every daemon, store, plan and protocol test and 12 of the 13 tests AGENTS.md names for the invariants. Daemon edit to that result: 37 s | The list of what is left out needs upkeep. A session may mistake it for the gate | A session's, as a local tool; the owner's if it becomes procedure |
| **`--workspace -E 'package(X)'` where sessions now use `-p X`** | Avoids a one-time 45 to 153 s rebuild of dependencies under a different feature set | A sentence in AGENTS.md. cargo-hakari would fix the cause, and the owner chose against it before | The owner's |
| **Split search's test binary** into about eight | Search test edit 31 s → about 5 s | Runs against C122's one binary per crate | The owner's |
| **Share one copy of each embedded fixture** | Search's test binary 214 MB → 111 MB. No time saved | A small edit | A session's |

Measured and not worth doing: the mold linker, turning split debug
info off, line-tables-only debug info, `[profile.test] opt-level = 0`
(it changes the executables the gate compares), search at opt-level 3,
a shorter mock window (three tests get 10 s faster each; the suite does
not), and splitting the daemon's tests out of `src/` (38 s → 13 s
today, but 7 s → 4.5 s once the profile changes).

With the profile change, the loop has three tiers:

| Tier | Command | After a one-line edit |
| --- | --- | --- |
| Seconds | `cargo nextest run --workspace --all-targets -E 'package(<crate>)'`, with a test filter | One daemon module 7 to 9 s; the daemon's package 15 to 17 s |
| About a minute | The fast tier | Daemon edit 37 s; store edit 77 to 80 s |
| Full | `tools/gate.sh` | About 4 min 50 s |

Under today's profile the same three are 40 to 46 s, about 70 s, and 5
to 6½ minutes. The prototype's kernel crate answers in 1.3 s under
either profile.

The profile change, in `Cargo.toml`:

```toml
[profile.dev]
opt-level = 0          # was 1

[profile.dev.package.acquisition-search]
opt-level = 1
[profile.dev.package.acquisition-store]
opt-level = 1
[profile.dev.package.acquisition-plan]
opt-level = 1
```

## What it adds up to

An estimate, de-duplicated across the shifts, from
`reports/root.md`:

| | Today | Low | Central | High |
| --- | ---: | ---: | ---: | ---: |
| Compiled test code | 201k | 50k | 65k | 82k |
| Data: goldens, cases, seeds, timelines | 14k | 18k | 25k | 35k |
| **Total lines** | **215k** | **68k** | **90k** | **117k** |
| `arch-check.sh` | 1,362 | 400 | 550 | 700 |
| Breaker cases for it | 206 | 70 | 90 | 110 |

The structural claim is firmer than the numbers: after the change,
compiled test code grows with surfaces and generators, and findings add
data.

## The recommended order

Each is a step with its own done-when, stated as a deletion and a
measured loop time, and each stops for the owner before the next.

1. **Quick wins.** The build profile, the breakers' scope, the fast
   tier and the `-p` sentence. No design change. Done when the measured
   loops match the table.
2. **The pacing kernel.** Move the limiter to its crate with the
   simulation and the timelines; fix the mixed-scope defect under a
   ruling; retire the `spec.rs` rows the simulation holds, each with its
   retirement line. Done when a kernel edit answers in under 2 s and
   `spec.rs` is under 4,000 lines.
3. **The interlock and the permit.** Into the choke point, with the
   exhaustive check as a weekly job and the mutant-limiter simulation in
   the gate. Then move the choke point's decision logic behind it and
   retire the scenario tests it makes redundant. Done when the seven
   holes in `reports/root.md` (S1) are each closed by a type or a moved
   decision.
4. **Presentation and `acq web`.** A deletion step: literals out, the
   banner out, `acq web` frozen or gone. Its review asks what else could
   go, never what is now unguarded.
5. **One document model per answer** for the frontends.
6. **Governance.** Surface pins, the budget check, the re-measure
   triggers.

Steps 2 and 3 are where a mistake would matter, so they keep today's
tests beside the new ones until the mutation run shows the new ones
hold what the old ones held. Steps 4 to 6 are where most of the lines
are.

## The owner's decisions

| # | Decision | Recommended | If yes | If no |
| --- | --- | --- | --- | --- |
| 1 | The dev build profile | Opt-level 0, with search, store and plan at 1 | Edit loops get several times faster; the full run is a few percent slower | Loops stay as they are |
| 2 | Breakers run when tools change, and weekly | Yes | CI answers in about 6 minutes where it takes 21 | CI stays the slowest part of every push |
| 3 | The limiter as a crate of its own, judged by a simulation | Yes | Second-scale feedback on the most dangerous code; findings become seeds | The daemon's test unit stays the loop's worst case |
| 4 | An interlock and a permit in the choke point | Yes, after 3 | A limiter bug costs waiting time, not a 429; the limiter's tests can be lighter | Every limiter test stays safety-critical |
| 5 | Wording and layout held by one snapshot per surface | Yes | 10k to 20k lines go; wording changes touch one file | Each sentence stays an edit in 8 to 10 files |
| 6 | `acq web` | Freeze now; decide on deletion when the desktop window covers it | 11k test lines and most golden bytes go | Its tests keep growing on a secondary surface |
| 7 | Frontends share one document model per answer | Yes; a library entry for the frontends can wait | 6k to 9k duplicate lines go; an answer's shape is held once | An answer's shape stays an edit in five crates |
| 8 | Rulings pin surfaces; a test-line budget fails the gate | Yes | Reductions hold; tests can be renamed and merged freely | The pattern of the last two attempts repeats |

Decisions 3 to 8 change rulings, which are his; `reports/root.md`
section (d) lists each ruling a shift touches.

Each is filed as an issue labelled `trigger:ruling`, in the table's
order: [#591](https://github.com/smallcatlabs/acquisition/issues/591), [#592](https://github.com/smallcatlabs/acquisition/issues/592), [#594](https://github.com/smallcatlabs/acquisition/issues/594), [#595](https://github.com/smallcatlabs/acquisition/issues/595), [#596](https://github.com/smallcatlabs/acquisition/issues/596), [#597](https://github.com/smallcatlabs/acquisition/issues/597),
[#598](https://github.com/smallcatlabs/acquisition/issues/598), and the eighth as two, [#599](https://github.com/smallcatlabs/acquisition/issues/599) for the surface pins and
[#600](https://github.com/smallcatlabs/acquisition/issues/600) for the budget. The mixed-scope defect below is [#593](https://github.com/smallcatlabs/acquisition/issues/593).

## What this did not establish

- The deletion figures are a census by reading and counting, with one
  classification script per area. Nothing was deleted to prove them.
- The simulation's model has not been checked against reality. Live
  journals could do that: the limiter's choices in about a hundred
  recorded runs can be replayed against the model, but `runs/` is not
  in the repository.
- Whether hand-written tests catch faults before the push is unknown,
  because the local gate's verdicts are not kept. Keeping them would
  turn the next round of this question into a lookup.
- The prototype extracted the limiter only. The choke point's own
  decision logic, the ladder's file and clock, and the dispatcher's
  re-send decision were traced but not moved.
- The interlock experiment did not model a route declared alone, a
  policy renamed or reshaped mid-run, or other tools' traffic, in its
  exhaustive check; the simulation covers the first three.
- The times are one machine's. The cloud machine runs as root, so 11
  tests that depend on file permissions fail there; none bears on a
  finding.

## Found in passing

- **The mixed-scope defect** above. Latent today. It is filed as
  [#593](https://github.com/smallcatlabs/acquisition/issues/593), since the fix is a choice about how state is keyed. Reproduce in `poc/acquisition-pacing`:
  `SIM_MIXED=1 SIM_SEED=47 cargo test simulation`.
- **AGENTS.md's invariant 3 cites two names that are not test
  functions.** `a_cloudflare_block_admits_nothing_and_survives_a_restart`
  and `dispatcher_never_retries_403_or_503` are row labels at
  `crates/acquisition-daemon/src/daemon/tests/dispatch.rs:2689` and
  `:3160`. The rows exist and run; the citation's form is off.
- **The deliberate "one over" discovery send** (C219) earns real 429s
  in simulation when latency is 600 to 1,500 ms.
- **About 18 of 37 CI-labelled issues are flakes or harness races**,
  not product faults.

## Where the evidence is

| File | What it holds |
| --- | --- |
| `reports/timing.md` | Cold and warm builds, every test's time, the edit loops, the profile experiments |
| `reports/levers.md` | The second measurement round: each quick win, measured |
| `reports/history.md` | Four months of commits: where the lines went, CI times, what refactors cost |
| `reports/anatomy-daemon.md` | What the daemon's tests hold and reach |
| `reports/anatomy-frontends.md` | What the frontends' tests hold and how often |
| `reports/constraints.md` | The stage, the ledger of constraints by cost and earnings, why earlier relaxations lapsed |
| `reports/root.md` | The census of what each shift would make unnecessary, and the rulings each touches |
| `reports/research.md` | What practitioners do: sans-I/O cores, deterministic simulation, expect tests, and the rest |
| `reports/poc-kernel.md` | The prototype: extraction, simulation, timelines, mutants, the interlock |
| `reports/types-and-proofs.md` | What types, tables and model checking would delete: about 400 lines of scripted checks, under 1% of the tests |
| `reports/disclosure.md` | Progressive disclosure of testing, part by part: where a thin stored layer is safe, where it is not, and the first trial |
| `reports/disclosure/` | The ten analysts' reports behind it, one per part of the workspace, with their brief and the per-crate numbers |
| `reports/inventory-first-cut.md` | An inventory of the tests: what a script can count of all 2,173, and the buckets proposed for the part that needs a reader |
| `reports/inventory-buckets.md` | Every test sorted into six buckets by a reader: what it protects, what it holds still, where its answer comes from, its path, its origin; and how far two readers agree |
| `reports/support-code.md` | The 58,000 lines beside the tests: what they are, what is written again and again, what the product does not provide, six ways to attack it, and one measurement |
| `reports/support/` | The seven readers' reports behind it, one per part of the workspace, with their brief |
| `data/inventory/` | One row per test and the script that makes it; each test's buckets, the sample read twice, the readers' brief and the script that prints the tables; one row per helper function |
| `reports/design-input.md` | What a world file and a case file must say, from three readers: a world is a log of what GGG said, the case is the hard half, where the readers agree and split, and the trials they name |
| `reports/format/` | The three readers' reports behind it, with their brief |
| `tools/as-dev.sh` | Runs a command in the checkout as a user who is not root, which the gate needs in a cloud container |
| `plan.md` | A draft plan from the inventory to building: four tracks, what each removes, the order, and what is the owner's to decide |
| `prompts.md` | Paste-ready prompts for the next sessions: the briefs for the next steps, and the trial and design note for worlds and cases as data |
| `ideas.md` | The ledger: where the investigation stands, every idea with its verdict and evidence, what has been learned, what is open |
| `notes/` | The lead's longer answers to the owner, saved whole: the big picture, the interlock's outcome, the thirteen ideas, the first analysis of progressive disclosure, the first picture of the support code |
| `poc/acquisition-pacing/` | The prototype crate, standing alone; its README says how to run it |
| `poc/daemon-uses-kernel.patch` | The daemon's side of the extraction, against `cc7541aba` |
| `data/per-test-timings.csv` | Every test's time in the baseline run |
| `data/mutants/` | The injected bugs, the scripts that applied them, and each run's result |

The reports are the sub-investigations' own words, kept whole. Where
one disagrees with this page, this page is the later reading: the
second measurement round overturned two things the earlier reports
say, that spawned processes are a large share of test time and that
splitting the daemon's tests is a large win. A path under `/tmp/` in a
report names the session's scratch directory, which was not kept; what
was kept of it is under `data/` and `poc/`.
