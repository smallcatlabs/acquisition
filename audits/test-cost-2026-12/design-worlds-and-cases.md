# A world as data, a case as data: the design after the trial

2026-12-22. Plan step 3.3, for the owner. The trial's own account is
`handoff-design.md`; this note says what to build from it. Before is
`1525452b3`, after is `4d98ae32a`, on the branch `worlds-trial`, which
never goes to main.

A paragraph that begins **Mine:** is my reading. The rest I checked
against the trial's files; section 10 says where they and the
builder's report differ. Sections 1 to 3 are the decision, 4 to 9 the
design and its limits, 10 to 12 reference.

A *world* is what a test's store holds before it asks anything. A
*case*, or *row*, is one question and what the answer must say. A
*planted fault* is a small deliberate bug, put in the product to see
whether a test notices.

## 1. The answer

**Search passed. The frontends did not.**

The plan's rule: a third of the compiled lines gone, every planted
fault still caught. Compiled lines are Rust the compiler must build; a
data file is read when the test runs and is never built.

- Search lost 47% (1,119 lines of code to 595) and caught 19 of 19
  faults before and after.
- The frontends lost 6% (6,281 to 5,930), caught 15 of 15 both times,
  and broke one of their reader's three rules.

**Mine: what I would do next.**

1. **Adopt it for search.** World files, a table of cases, one runner.
2. **Keep one reader of world files, and let the process tests' shared
   world be a file it reads.** It costs the frontends nothing
   (section 3) and keeps the format honest with two users.
3. **Build no case files for the CLI now.** The ten the trial wrote
   stay on the trial branch.

**The cost.** One step on a branch from main: the reader, the search
runner, and `acceptance.rs` converted again from the trial's diff with
the cuts of section 7. About 550 lines of Rust written and 1,080
removed in search; then 360 removed from the shared world's table.
Before it lands, a second agent checks each old assertion against the
row that holds it. It changes the shared test harness, so it takes a
cold review. The trial did both consumers in one night.

**What would change my mind.**

- On search: the next file converted, one not picked as the best fit,
  loses less than a third or needs more than two new words in the
  format; or the one-by-one check finds assertions no row holds.
- On the CLI: a count by script showing that a hundred or more of its
  305 tests are plain commands over a written world with no daemon; or
  the times (section 11) showing that editing a case file saves most
  of what editing a CLI test costs today.

## 2. What the trial showed

**Search.** Sixteen tests, 1,076 lines of Rust, became sixteen rows in
a 378-line table, 86 lines of world files, a 164-line runner, and one
test left in Rust (a loop over every printed id: a property, not a
row). All four of the search reader's rules held.

**The frontends, the world.** The shared world that about sixty tests
read was a table written in Rust. It is now an 82-line file, its tests
unchanged. In compiled lines it is a wash: 515 before, 528 after.

**The frontends, the cases.** Ten CLI tests became ten case files. The
tests and their world loader were 526 lines of Rust; what runs them
now is 162. Nine of the ten needed a line the reader had not foreseen.

## 3. Why the frontends gained little

From the code, in order of weight.

1. **The count's base.** The ten tests sat in a file of 71. The other
   61 (3,825 lines) and the CLI's harness (1,398) were never to be
   touched, and they are 83% of the "before". The 6% mostly measures
   the neighbours.
2. **The world was already a table.** About 360 lines of Rust table
   and writer became a 373-line reader and writer. Search had no table
   to lose: its worlds were function calls spread down the page, one
   builder of 147 lines for what is now a 44-line file.
3. **Ten tests against a fixed runner.** The runner is 147 lines
   however many cases there are. At ten it is over a quarter of what
   it replaced.
4. **The words moved; they did not go.** Part of a CLI test's value is
   its recorded output (a golden). Those 256 lines were data before
   and are data now, inside the case files. What went is the
   duplication: each command and each fact stood in both the Rust and
   the golden.

Two things are not the reason.

- **The `?` line**, a command run and checked with its output not
  recorded. The Rust tests made the same split. Recording all 21 such
  commands would have put their words under goldens, which is the lock
  the owner wants less of. The reader's rule failed because its
  premise was wrong, not because the builder chose badly.
- **Mine: compiling the reader in more crates.** It is 373 lines in
  each of six test programs, and the CLI's own tests are about 28,800.
  The times will say; I expect no visible cost.

**Mine: what the plan's rule should have said.** "Count the tests
converted, the Rust that built their worlds, and every line added to
read or run them; name that set before converting." A file's untouched
tests do not belong in it. By that count the frontends lose 34% (1,041
to 690): past the third by four lines, and short of it at 25% if
comments count. That is no margin, so the fair count does not rescue
them. It says "not shown" where the plan's count says "failed", and I
recommend on "not shown".

**The smaller design** is recommendation 2: one reader, the shared
world as a file, case tables for search only. Over the five files
wholly in scope (search's three, the reader, the shared world's table)
that is 1,634 lines of code to 750, 54% gone, the reader counted once.

## 4. What it looks like

**A world row**, from `crates/acquisition-client/tests/worlds/seeded.world`:

```text
stash pc/Standard/t1 at=-20 tab t1 Rings
  gear r1 "Doom Loop" "Two-Stone Ring" Rare {"explicitMods":["+95 to maximum Life","+65% to Fire Resistance"]}
```

GGG answered a fetch of tab `t1` in pc Standard, twenty seconds before
the test's now. The tab is named Rings and holds one ring. `tab` and
`gear` are shapes, shorthands the file declares; the braces are GGG's
own JSON, added to the shape.

**A case row**, from `crates/acquisition-search/tests/cases/acceptance.cases`
(five more checks follow in the file):

```text
case aq5_life_at_ninety_or_more_counted_and_sorted_across_every_mod_array
why AQ5: one whole-corpus mod query with a value, a count and a sorted list, across every mod array
world acceptance
request {"scope":{"realm":"pc"},"query":{"text":"\"+# to maximum Life\">=90"},
    "view":{"rows":{"sort":"line(\"+# to maximum Life\").arg1","desc":true,"limit":10}}}
  /total/matched 3
  /rows/*/id ["belt","ring_res","amu"]
  /rows/*/values/*/value [110,95,92]
```

A name, the rule it holds, a world, a question, and under the question
what the answer must say. `/rows/*/id` is a path into the answer: the
id of every row, in order.

**A failure.** With the fault "`--desc` sorts as without it" planted,
the table said (the request shortened here):

```text
FAILED ROW aq5_life_at_ninety_or_more_counted_and_sorted_across_every_mod_array (tests/cases/acceptance.cases:242)
  request {"scope":{"realm":"pc"}, …}
  line 248:  /rows/*/id ["belt","ring_res","amu"]
    - ["belt","ring_res","amu"]
    + ["amu","ring_res","belt"]
```

The Rust test, for the same fault:

```text
panicked at crates/acquisition-search/tests/acceptance.rs:835:5:
assertion `left == right` failed
  left: [("amu", Number(92), "implicit"), ("ring_res", Number(95), "explicit"), ("belt", Number(110), "explicit")]
 right: [("belt", Number(110), "explicit"), ("ring_res", Number(95), "explicit"), ("amu", Number(92), "implicit")]
```

Both are from the fault runs' kept output, which is outside the
repository: `~/.cache/acq-investigation/worlds-trial/`, the file
`after2/s14.acquisition-search.log` and its `before2` twin.

## 5. The design

**The format.** A world is a log: what GGG answered, in order, and the
little GGG never sends (a login, the owner's prices, policy and saved
searches). A line is a verb, its words, and at most one JSON value. An
indented line is an element of the answer above it: a tab of a
listing, an item of a tab. In a case, `@` and a world line adds to the
world between two questions, in the same words.

**Where its one writer lives.** One file, `world.rs`, reads the lines
and writes them through the store's own ingest and the planner's typed
writes, so a world cannot hold what the product would refuse. It stays
in the shared harness (`crates/acquisition-client/tests/harness/`),
included by path as the shared world's file already is by five crates
and one example. No new crate, no new dependency edge.

**One runner for each boundary.** A runner is the one test that reads
a directory of cases and asks each question as a user of that boundary
would. Search's asks the crate's entry points through the door its
tests already share. The CLI's runs `acq`. The MCP's and the daemon's
would each follow a trial of their own. Runners share the reader, the
path and the check. **Mine:** they should share the failure's words
too.

**How a failure reads.** As in section 4: the row's name, its file and
line, the question, the check's line, what the row says (`-`) and what
the build said (`+`). Every check of every row is made, so one fault
shows all its differences, where the Rust test stopped at the first. A
row that panics fails as itself and the rest still run. To mend: the
question is printed again for every failed check.

**How a ruling cites a row.** Its *Pinned:* names the case file and
the row's name. I tried it: `python3 -I tools/bothy.py check` passes
with C107 pinned to `acquisition-search/tests/cases/acceptance.cases`
and `oq2_a_unique_by_name_its_place_and_every_line_through_show`, and
fails with a name no row has. The checker needs no change. A row cites
its ruling in its `why` line, which `bothy.py pack --path` already
reads from a case file. Two things to do at landing:

- C102 and C107 name `acceptance.rs`, which would no longer hold them.
  The check cannot see that: it checks that the file exists, not what
  is in it.
- `bothy.py show C<n>` looks for a ruling's holders in files of five
  extensions, and a case file's is not one. One line in the tool.

**Rows are written from the rule.** In search nothing writes a row:
there is no regeneration at all. In a CLI case only the recorded
output can be written again, and a recorded command with nothing
checked is refused. **Mine:** the search runner should likewise refuse
a row with no `why`, and print the `why` in a failure.

## 6. The three choices the readers split on

**The syntax: lines.** One syntax held both consumers' worlds, a
world's line serves unchanged as a case's step, and it needed no new
dependency. TOML was not built, so the trial shows that lines work,
not that they beat TOML. **Mine:** I would stay with lines. TOML has
no null, and an expected answer has them: one real check ends
`[null,null]`. A body stays GGG's own JSON, pasted and not re-spelled.
The cost, said plainly: search's tests already have four TOML tables
and a CSV, and this is one more syntax beside them.

**Whether an item has defaults: none hidden.** A file declares its
shapes, and JSON as GGG sends it is always accepted. Shapes cut about
a third of the bytes (7.4 kB to 4.8 for the process tests' worlds, 6.7
to 4.6 for search's). No world needed a default or a Rust callback. A
shape can add or change a key and cannot drop one, so where a test
needs a key absent the line is written whole. Search has its
shorthand, and nothing is filled in that the file does not say.

**How a time is written: `at=<seconds>`**, counted from an instant the
runner names. Search names 0, so its times read as the store's own
(`at=40`). A process test names its now, so its times are ages
(`at=-20`). One meaning served both. "Three days and a minute ago" is
`at=-259260`, which nobody reads at sight; one row had one. **Mine:**
leave it as seconds with a comment until three rows want better.

## 7. Mine: what I would cut or mend

The vocabulary as tried is about forty words: 12 world verbs, 11
search case verbs, 6 checks, 6 path steps, 8 CLI line kinds. Counted
in the trial's files:

- **Two ways to name a case's world**: `world <name>` (16 rows) and
  `@ use <name>` (10 cases). Keep `@ use`, which costs no code.
- **`lacks` has two forms**: bare words in any case in search, a JSON
  string in exact case in the CLI. One form, one rule on case.
- **The path step `-1`, the last element, has three uses.** An index
  says the same. Cut it.
- **One shape has two names**: search's `item` is the process tests'
  `gear`, and `tab` is declared twice. One name, one shapes file.
- **Three verbs serve one row each**: `against`, `follow`,
  `show-body`. Keep them: each is one of the crate's own entry points
  and one line of the runner. The rule for a new verb: it names a
  product entry point, or the test stays Rust.
- **Indentation has two meanings by depth**: under four spaces an
  element, four or more a continued line. By my reading of the reader,
  not run: a tab indented by four under a `stashes` line is joined to
  that line and dropped without a word. Mend: refuse words a line does
  not read.
- **Comparing two whole answers goes back to Rust.** A row says "as
  the other answer" one key at a time, so a key added later is not
  compared (section 10). It is eight lines of Rust.
- **For the CLI, if it ever adopts**: `# exit <n>` exists for one
  case, and `#` means both a comment and, before `holds`, `lacks` or
  `json`, a check.

## 8. If the tool offered the format

The owner's answer stands: a tool of the tests alone until a second
real consumer asks. The design above assumes it. **Mine:** what would
change if `acq` or the mock read world files.

- **The reader would split along the format's two layers.** The daemon
  may link the store and not the planner (C1). What GGG said could be
  read where the mock can reach it; the owner's prices and policy are
  written through the planner and could not sit there.
- **A malformed file would be a structured error, never a panic**
  (C47). Today the reader panics with the file and line, which is
  right for a test.
- **The file would be a stored format**, with a version line: the
  owner's boundary.
- **A written world is facts no GGG answer brought**, so it would be
  confined to the mock's world, as a tree build already is (C88).
- **Answers other than 200**: the daemon's tests need them and no
  world in the trial had one.

The nearest second consumer is in the tree already: the `seeded-world`
example that the mock-session skill runs, which on the branch reads
the file. One step short of offering the format is that example taking
a world's name.

## 9. What the trial could not show

Each with whether it matters for the decision, which is my judgment,
and the smallest way to close it.

**The builder chose the faults and wrote the cases.** It matters: 34
of 34 is the only evidence that nothing was lost, and it says the rows
hold what the builder thought to break. Close: before search lands, an
agent that did not write the rows maps each of the old file's 141
assertions to the check that holds it. C154 asks for that line at a
retirement anyway.

**26 tests became 3.** The test runner selects, times and reports a
whole table as one test, so one row cannot be run alone. It does not
matter yet: the table ran in 0.27 seconds (one run, from the kept
logs). Close, when a table passes a second: the runner reads one
environment variable naming a row, and a failure prints the line that
runs it again.

**The two search steps that landed just before the trial**
(`5e5f4c58e`, one reader of a count's route; `455bf3737`, the
reference check moved). The rows ask through the same door as the
tests, so they hold what the tests held: no route followed, no answer
held to the reference. Nothing is lost. Not tried: a runner is one
place where every row could have both at once. Close: time the table
with each switched on, in the adopting step.

**Nobody but the builder has read a failure.** How a row's failure
reads to an agent is answered by the text in section 4 and not by use.
Close, with no build: give two fresh agents the kept output of three
planted faults, the rows' to one and the Rust's to the other, and
compare how each finds the cause.

**The ten CLI tests were the best fit**: no daemon, one small world.
So I draw nothing from them about the CLI's other 295.

## 10. Where the files and the builder's report differ

- **"Nine of ten needed a new kind of line."** Nine use `?`. Four of
  them use it only on `--json` commands, which the reader's own
  proposal already ran with no output recorded. Five needed what the
  reader had not listed: a text command not recorded. The rule fails
  either way.
- **"Three search assertions are said otherwise."** So they are, and
  not all for the worse. One is weaker: two spellings' totals were
  compared whole and are now compared key by key. One is stronger
  ("the zero block is there" is now "it lists the term"). One is about
  equal (the word "legacy").
- **Not in the handoff: two CLI tests say less.** `auth status` had to
  start with a sentence on stdout and now must hold it on either
  stream. An age had to end the `total` line and now must end some
  line. No planted fault probes either.
- **"A ruling can cite a row: read, not tried."** Tried (section 5).
- **Not in the handoff: the gate.** The full gate was green on the
  converted tree, by the builder's kept log (2,153 tests).
- **By my reading of the runner, not run:** `$ acq --json …` would be
  recorded, where the harness's own `run` refuses to record JSON.

## 11. Times

```sh
audits/test-cost-2026-12/tools/trial-times.sh 1525452b3 4d98ae32a
```

Measured on 2026-12-22 by the session that ordered the trial, alone on
the workstation (24 cores), after this note was written. For each
crate, before and after: one edit of each kind up to a rebuilt test
program, and the trial's tests run. Each figure is the median of five
runs, in seconds; no run was more than 0.06 s from its median
(`data/worlds-trial/times.txt` has every run).

| crate | what | before | after |
| --- | --- | ---: | ---: |
| search | a row edited | 2.32 | 0.22 |
| search | another test file edited | 2.30 | 2.31 |
| search | product code edited | 5.91 | 5.93 |
| search | the trial's tests run | 0.39 | 0.49 |
| CLI | a row edited | 1.01 | 0.22 |
| CLI | another test file edited | 1.01 | 1.00 |
| CLI | product code edited | 1.91 | 1.91 |
| CLI | the trial's tests run | 0.31 | 0.32 |

What they say, against what the note above made depend on them:

- **Time is not the case for case files.** A row edit compiles nothing
  after, as built: 0.22 s is cargo finding nothing to do. But the edit
  it replaces cost 2.3 s in search and 1.0 s in the CLI. Two seconds
  an edit is saved in search and under one in the CLI. Section 1's
  recommendation for search rests on its lines and its faults caught,
  and the times neither add to it nor take from it.
- **"Compiling the reader in more crates costs nothing visible"**
  (section 3) stands: another test file edited costs the same before
  and after in both crates, inside the spread of the runs.
- **The CLI.** Section 1 would bring a second CLI trial forward if a
  case file saved most of what editing a CLI test costs today. In
  proportion it does (0.8 s of 1.0 s); in seconds there is nothing to
  save, so this does not bring one forward. The count by script of
  plain commands over a written world is the condition left.
- **Search's tests run a tenth of a second slower** after (0.39 s to
  0.49 s), the price of reading the worlds and cases when the tests
  start. The CLI's do not move.

These are the edit loop on a warm tree. They say nothing of a cold
build or of the gate's whole test stage, which the trial did not
measure.

## 12. Figures

Lines of code are lines neither blank nor all comment, counted by
`tools/code-lines.py` at the two commits. I ran it again and it agrees
with the handoff.

| file | before | after |
| --- | ---: | ---: |
| search `acceptance.rs` | 1,076 | 14 |
| search `cases.rs`, the runner | 0 | 164 |
| search `main.rs` | 43 | 44 |
| `world.rs`, the reader and writer | 0 | 373 |
| **search, the reader charged to it** | **1,119** | **595** |
| client harness `seeded.rs` | 515 | 155 |
| CLI `seat_faults.rs` | 4,347 | 3,825 |
| CLI `cases.rs`, the runner | 0 | 147 |
| CLI harness `mod.rs` | 1,388 | 1,398 |
| CLI `main.rs` | 31 | 32 |
| **frontends, the reader charged again** | **6,281** | **5,930** |

| the frontends counted three ways | before | after | gone |
| --- | ---: | ---: | ---: |
| every file touched (the plan's rule) | 6,281 | 5,930 | 6% |
| the ten tests, their loader, the shared world, all that runs them | 1,041 | 690 | 34% |
| the ten tests and their loader against what runs them, the reader charged to search | 526 | 162 | 69% |

The third row is arithmetic of mine, and it is the case for looking at
the CLI again later, not a result.

| data that nothing compiles | lines |
| --- | ---: |
| search: the table of cases | 378 |
| search: four world files | 86 |
| process tests: five world files | 117 |
| CLI: ten case files, which took in eight goldens of 256 lines | 430 |

| what the ten CLI cases use | count |
| --- | ---: |
| `$` commands, recorded | 16 |
| `?` commands, checked only | 21 |
| of those, `--json` | 12 |
| `# holds` / `# lacks` / `# json` / `# exit` | 38 / 8 / 19 / 1 |
| `@` world lines, the ten `@ use` apart | 66 |

| what the sixteen search rows use | count |
| --- | ---: |
| questions: `ask` / `request` / `show` / `describe` | 55 / 4 / 6 / 3 |
| questions in one row each: `against` / `follow` / `show-body` | 2 / 2 / 1 |
| checks: a path and its JSON / `ids` / `as` / `holds` / `lacks` / `absent` | 110 / 42 / 12 / 5 / 5 / 4 |
| checks in all, where the Rust had 141 assertions | 178 |
