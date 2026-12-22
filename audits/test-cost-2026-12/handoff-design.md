# The worlds trial: what it found

Plan step 3.2, run 2026-12-22 on the branch `worlds-trial`, which never
goes to main. Before is `1525452b3`; after is `4d98ae32a`, the last
commit that changes a crate. The tests are
main's at `dc1cf24df`. This page is the input to step 3.3; it designs
nothing.

## The answer

**Search passes. The frontends do not.**

| | search | frontends |
| --- | --- | --- |
| the plan's stop rule: a third of the compiled lines gone | **47% gone** (1,119 to 595 lines of code) | **6% gone** (6,281 to 5,930) over the files touched: fails |
| the same, over the converted tests and the table alone | the same files | 34% gone (1,041 to 690), just past the third; 25% by lines with comments, short of it |
| planted faults caught, before and after | 19 of 19, both times | 15 of 15, both times |
| the reader's own rules | passes all four | fails one of three: new line kinds |

Both together, over every file touched: 7,400 to 6,152 lines of code,
17% gone.

Two frontends figures are given because the count has two fair bases.
The step said to count the files touched, and `seat_faults.rs` keeps 61
tests that were never to be converted, so a third could not have come
off that file. Over what was converted the figure is 34%, a margin of
four lines, which is no margin. The verdict stands on the first.

Why the frontends gain little: the reader and writer are 373 lines of
code and replace a table of about the same size. The gain is in the
cases. The ten tests were 486 lines of code; their runner is 147 and
does not grow with an eleventh.

## How the lines were counted

As the record counts them (`reports/support-code.md`: "lines of code",
the rest "comment and blank"): lines neither blank nor all comment.
`tools/code-lines.py BEFORE AFTER GROUP=FILE,...` counts files at two
commits. The reader, both runners and the harness's changes are charged
against the saving, and the reader is charged whole to each consumer.

| file | before | after |
| --- | --- | --- |
| search `acceptance.rs` | 1,076 | 14 |
| search `cases.rs`, the runner | 0 | 164 |
| `world.rs`, the reader and the writer | 0 | 373 |
| client harness `seeded.rs` | 515 | 155 |
| CLI `seat_faults.rs` | 4,347 | 3,825 |
| CLI `cases.rs`, the runner | 0 | 147 |
| CLI harness `mod.rs` | 1,388 | 1,398 |
| the two `main.rs` | 74 | 76 |

The 1,041 is the ten tests (486), the loader of the two-league world
(40) and `seeded.rs` (515).

The data that came in, which nothing compiles: search 457 lines (371 of
cases, 86 of worlds), 51% of the bytes of the Rust they replace; the
CLI's ten cases 430 lines, the process tests' worlds 117. Eight goldens
(256 lines) went into the cases.

**Compiled more than once.** `world.rs` is included by path, as
`seeded.rs` was, so every test binary that includes it compiles it. The
MCP, window, desktop and verbs crates now compile 528 lines where they
compiled 515, and search compiles 373 it did not. The table left Rust;
the cost of the include did not.

Times are not here: `tools/trial-times.sh 1525452b3 4d98ae32a` measures
them, alone on the machine.

## Each reader's rule

| rule | what stood |
| --- | --- |
| search: more than a quarter of the assertions need Rust | no: one property of 16 tests, AQ4's loop over every printed id |
| search: the files exceed 60% of the Rust they replace | no: 37% by lines, 51% by bytes |
| search: a failure is not a named difference | no: it names the row, the file and line, the question, the check and what stood |
| search: a retired assertion has no row holding it | no, with three said otherwise (below) |
| frontends: more than 2 of 10 need a new line kind | **yes: 9 of 10** use `?`, a command run and checked and not recorded; 1 uses `# exit` |
| frontends: a world needs a default or a Rust callback | no |
| frontends: a case and its world are longer than the test and its golden | no, for all ten by lines; one is longer by bytes (6,967 against 6,554), the 40-tab world its Rust made in a loop |

`?` was a choice, not a need of nine: a `$` command with its whole JSON
recorded would do. The Rust tests did not record those answers either,
and recording them would put every JSON field in a golden. It is still a
line kind the reader did not foresee, so the rule is failed as written.

Three search assertions are said otherwise than before:

- The category spelling's `total` was compared whole with the class
  spelling's. A row compares each key it has now. A key added later is
  not seen.
- "The zero block is there" is now "the zero block lists the term".
- "`legacy is` stands nowhere but in one sentence" is now that the
  answers and `show` lack the word and the description ends with the
  sentence.

## The planted faults

34 faults, 19 in search and 15 in the CLI, listed and made patches
before anything was converted (`data/worlds-trial/`). Each was planted
alone, the tests built and run, and the fault taken out. `before.csv`
and `after.csv` name what caught each. Every fault
was caught both times, by the same test or the row that took its name.
The one difference is AQ4, which became a row and a loop: its two faults
are now caught by the row. No fault here reaches the loop alone.

They were chosen by the session that wrote the cases, so they say the
conversion lost nothing they reach, and no more.

## The format as built

World, one reader for both (`acquisition-client/tests/harness/world.rs`):

```text
login "Alice#1234" u-alice
stashes pc/Standard
  tab t1 Rings {"index":3}
stash pc/Standard/c1 tab c1 "~price 3 chaos"
  orb i-noted {"stackSize":5,"note":"~price 5 chaos"}
stash pc/Standard/t1 at=-20 tab t1 Rings
price item/ash {"version":1,"type":"exact","amount":"30","currency":"divine"}
```

A search case (`acquisition-search/tests/cases/acceptance.cases`):

```text
case oq3_a_mod_a_base_a_unique_socket_colours_each_its_own_query
why OQ3: the colours two ways (C101) ...
world acceptance
ask linked(blue>=2)
  /rows/0/matched/0/shows [{"shown":{"part":"link group","text":"B-B-R"}}]
```

A CLI case (`acquisition-cli/tests/cases/`), its streams under it as a
golden has them:

```text
# `show` printed `price   none (none)` for an unpriced item ...
@ use two-leagues
$ acq show i-std
# lacks "(none)"
--- stdout
...
```

A line `@ <a world's line>` between two commands changes the world
there, and means the same in both kinds of case.

## For the design note

**The syntax.** Lines, a verb then words then at most one JSON value.
- One syntax held both consumers' worlds, and the line a world is
  written in is the line a case changes it with.
- It needed no new dependency. TOML was not built, so nothing here
  compares the two.
- The reader is hand-written: splitting, JSON and paths are part of the
  373 lines.
- A search query is written bare, with no quoting: `ask name="Iron Ring"`.
- The two kinds of case are not one syntax. Search's checks are indented
  lines; the CLI's are `# ` lines, because a transcript was there first.
  They share the paths and the comparison.

**Whether an item has defaults.** None is hidden. A file declares a
`shape`, and JSON as GGG sends it is always accepted.
- Written out whole, the client's worlds are 7.4 kB against 4.8 kB with
  shapes, and search's 6.7 kB against 4.6 kB: shapes save about a third.
- The frontends used four shapes and search two. `tab` is the same in
  both; search's `item` is the frontends' `gear` under another name.
- A shape can add or change a key and cannot drop one. Where a test
  needs a key absent, the line is written whole.
- A shape does not reach inside a nested list, so folder children and
  the wickerman's items are written whole.
- The seeded world read from the file equals the Rust table row for row,
  as text.

**How a time is written.** One field, `at=<seconds>`, an offset from an
instant the runner names.
- Search names instant 0, so its times read as absolute: `at=40`.
- The frontends name the test's now, so theirs are negative: `at=-20`.
- One meaning served both; neither needed the other's form.
- "Three days and a minute ago" is `at=-259260`, which nobody reads at
  sight. The case says it in a comment.

## What else the trial showed

- **How it sits with the two search steps** (`5e5f4c58e`, `455bf3737`).
  The runner asks through `common::ask` and `common::answered` and no
  other way. The reference check holds an answer only in a test that
  holds its asks; `acceptance.rs` did not, and its rows do not. Rows
  could be held in the runner, for all of them at once; that was not
  built or timed. The runner does not follow a count's route: the routes step measured that in
  the door at 42% more time and left it a call (`common/routes.rs`,
  `members`). `acceptance.rs` did not call it either. A row cannot say it
  yet; a check that calls `members` is the smallest addition.
- **One test per directory of cases.** Adding a case compiles nothing.
  The price: nextest runs, times and selects the whole table as one
  test, so one row cannot be run alone, and the count of tests falls (26
  became 3 here).
- **A loop is written out.** One of ten worlds had one: 40 lines of tabs.
- **A case file is refused if it checks nothing.** A recorded command
  with no `# holds`, `# lacks` or `# json` under it stops the case, so a
  regeneration cannot stand alone (C122).
- **Search's rows are never regenerated; the CLI's streams can be.**
  The authored lines are kept by the regeneration.
- **A ruling can cite a row today.** By its rule 7 the registry's checker
  takes a `Pinned` that names the file and a name standing in it, which a
  row's is; that was read, not tried. No ruling
  was changed here: the ones that name `acceptance.rs` name the file,
  which stays, and `bothy.py check` passes. If this lands, C102 and C107
  should name the case file.
- **No product code was changed.**

## To fold into the plan and the ideas

- `plan.md` 3.2: done; search passed, the frontends failed by the count
  the plan names and by one reader's rule.
- `plan.md`, the stop rule: say what the lines are counted over, the
  converted tests or the whole files. The two gave opposite answers here.
- `plan.md` 3.4: search first is supported. The frontends are not
  supported by this trial. Whether a larger conversion would pay is
  arithmetic from ten tests (49 lines of code each, replaced by a fixed
  runner), not something the trial measured.
- `ideas.md` 26 and 27 (a world is a log; the case is the hard half):
  both held up. Every world converted was a log of responses and a few
  owner's lines, with no callback. The new line kinds were all the
  cases'.
- `ideas.md`, open: the harness is compiled once in every crate that
  includes it. The format does not change that.
