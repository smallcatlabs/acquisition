# What a build and a test run cost, and what lowered it: the build-cost record

The work of #663, 2026-12-24, on the owner's question whether the time
to compile and run the tests could come down. One session
orchestrated; five readers, two investigators on the hosted Windows
runner and one on the slow tests did the reading and the measuring.
The corrections to the issue's own body are its first comment.
The decision trail is `trail.tsv` beside this file, one row a decision
with its evidence.

**The machines.** The Mac: the owner's MacBook Air, Apple M4 (four
performance and six efficiency cores), 32 GB, macOS 27.3.1, rustc
1.99.0, cargo-nextest 0.9.149. Hosted Windows: GitHub's
`windows-latest`, four cores, where one runner built about 1.6 times
faster than another, so only readings within one job are compared.
The Linux gate on `main` runs on the owner's own 24-thread machine and
was not measured.

**How far to trust the figures.** Each is one machine's. The owner's
word on them, 2026-12-24: "some of these measurments might be noise or
specific to my hardware, so we don't need to over-optimize." A change
was taken where its gain was large against the run-to-run range and
its cost small, and parked otherwise.

## The yardstick

`yardstick.py`, beside this file, measures a tree from outside it:

    python3 -I yardstick.py <frame> <runs> <tree> <label> [<tree> <label> ...]
    python3 -I yardstick.py report

It alternates the runs across the trees it is given, and records wall
time, the kernel's CPU time of the children, each unit's time from
cargo's timings, and for a suite run the summary, the summed seconds
by binary and the name of every test that did not pass. The frames:

- `edit:<name>`: one line is toggled in a named file, and every test
  binary is rebuilt incrementally. The files are named in the script:
  the store's and the search's source, and a test file of the search,
  the CLI, the daemon and the planner.
- `cold4`: every workspace unit from nothing, four jobs, no
  incremental, third-party crates kept: the shape of a CI build.
- `run`: the whole suite under nextest.

A tree to measure is a copy of the workspace with its `target/`
(`cp -cR`, an APFS clone), changed by hand. `results.jsonl` holds
every run of this record; `round2.sh` to `round6.sh` are the commands
as they ran, with the session's scratch paths in them. The Windows
readings were taken by drivers on spike branches, since deleted:
`windows/compile.py` is the compile's, and `windows/split.py`,
`bybin.py` and `med.py` read a test step's log into the tables here.
`ci_compare.py` sets one Linux and one Windows log side by side, test
by test. A copy that
keeps its sources' modification times rebuilds nothing and keeps the
first tree's world path compiled in, which fails one CLI test
(`provider_default::c88_…`) in the copy: that failure in the `run`
rows of a copied tree is the copy's, not the change's.

## Where the time was (the Mac, at `27287798d`)

| What is waited for | Wall, median | CPU |
| --- | --- | --- |
| Every test binary after a store source edit | 26.9 s (26.7 to 29.5) | 215 s |
| ... after a search source edit | 28.8 s (27.9 to 32.4) | 211 s |
| ... after a search test edit | 8.8 s (8.5 to 12.0) | 42 s |
| ... after a CLI test edit | 4.2 s (4.2 to 4.3) | 16 s |
| ... after a daemon or a planner test edit | 3 to 4 s | 5 to 6 s |
| Every workspace unit from nothing, four jobs | 107.0 s (104.7 to 122.1) | 421 s |
| The whole suite | 76 to 78 s when no test hung | about 735 summed test-seconds |

The suite was the larger wait whenever it ran whole, and it was not
steady: one test hung to the runner's 120 s limit in three of five
runs of one round.

## What was taken

| Change | Commit | Measured |
| --- | --- | --- |
| The hosted Windows gate's tests keep their worlds on the drive the runner works on | `70c1af40c` | the test step, eight alternating runs a side in four jobs: median 526 s (419 to 636) to 296 s (285 to 314) |
| The CLI is compiled unoptimised, its command on an 8 MB thread | `40652f9e2` | a CLI test edit 4.2 s to 1.9 s (six a side); from nothing 107.0 s to 95.0 s (five a side); the CLI's tests run in the same time |
| A daemon is started once the world's lock is free, and one that ended in failure is said at once | `37e1dbc80` | the hang gone: 0 timeouts in 14 suite runs, where the tree before had 3 in 5 |
| A browser that is started and never listens is refused by name | `edfe34d56` | a hang that printed nothing now prints what the browser wrote, after 60 s |
| The build cache's key includes the root manifest | `280d0575c` | without it a profile change made the hosted Windows build 7 m 35 s on every run, against 1 m 49 s |
| Debug info is no longer packed (the owner's answer on #666) | `85792f3e7` | a store source edit 28.6 s to 22.1 s, a search source edit 26.6 s to 20.6 s (six a side, other work on the machine) |
| No link-time optimisation in the dev profile | `5c8e57ef4` | against the tree with every change above, five a side: a store source edit 15.6 s to 9.4 s, a search source edit 17.7 s to 10.1 s, a search test edit 6.8 s to 3.3 s; from nothing 90.1 s to 70.7 s (three); the suite 81.2 s against 79.3 s (four); the hosted Windows gate's two compiles 357 s to 285 s (two a side in one job) |

Where that leaves the Mac, each figure the last round's, against the
first table's:

| What is waited for | At the start | After the build changes |
| --- | --- | --- |
| Every test binary after a store source edit | 26.9 s | 9.4 s |
| ... after a search source edit | 28.8 s | 10.1 s |
| ... after a search test edit | 8.8 s | 3.3 s |
| ... after a CLI test edit | 4.2 s | 1.9 s (before the last two changes; not measured again) |
| Every workspace unit from nothing, four jobs | 107.0 s | 70.7 s |
| The whole suite | 76 to 78 s, or 190 s when a test hung | as at the start when no test hangs, and the hang that took three runs of five is gone |

The suite's figure moves by about ten seconds between rounds on the
same tree, so only the two sides of one round are compared.

## What was taken and taken back

**A page's timers ten times faster under the browser harness**
(`0075be091`, taken back by the commit titled "tests: a page's timers
keep their real delays again"). The slow browser tests wait out the
page's five-second idle re-read, three times each. A script installed
by the harness ran every `setTimeout` of a page after a tenth of its
delay and kept the delay asked for. On the Mac the ten slowest tests
fell from 147.6 s to 33.4 s summed, and the suite from 76.5 to 77.1 s
to 70.5 s (67.5 to 72.2), five a side. On the hosted Windows runner
`window::the_bar_is_the_programs_last_answer_whichever_request_is_lost`
then failed once in four runs of `main`: a reading started between two
of the test's steps, where it expects none. The tests are written on
the unstated ground that the idle reading is five seconds away; at
half a second, on a runner several times slower than the Mac, it is
not. Every such gap in every browser test had lost nine tenths of its
margin, so the change was taken back whole. It had been verified on
the Mac alone. The shape that keeps the margin, a test asking the page
for its next reading, is #668.

Each of the ten alone on the Mac, median of three, as it is and with
the faster timers (what #668 has to gain):

| Test | As it is | Faster timers |
| --- | --- | --- |
| `window::the_bar_is_the_programs_last_answer…` | 32.7 s | 5.7 s |
| `window::a_person_scrolls_and_types…` | 15.9 s | 2.1 s |
| `window::a_list_whose_store_cannot_be_read…` | 15.8 s | 2.0 s |
| `window::a_landing_redraws_the_list_by_itself…` | 15.8 s | 2.0 s |
| `window::a_clicks_refusal_stands…` | 16.1 s | 2.4 s |
| `window::a_click_refreshes_the_league_shown…` | 15.9 s | 5.4 s |
| `window::a_refresh_started_elsewhere…` | 12.9 s | 3.2 s |
| `window::the_refresh_draws_the_rounds_lines…` | 7.9 s | 2.8 s |
| `first::a_leagues_button_is_drawn_again…` | 6.6 s | 1.8 s |
| `first::a_new_player_goes_from_sign_in…` | 8.0 s | 6.0 s |

## What was declined or parked, with its number

- **Compiling each optimised library once** (the search's, the
  planner's and the store's unit tests moved out). The ceiling, with
  those 435 tests not built at all: from nothing 106.9 s to 80.1 s, a
  search source edit 28.8 s to 22.8 s. Moved rather than deleted the
  saving is smaller, about 89 names become public, and the gate's test
  command changes, since `--all-targets` compiles a library in test
  mode whatever `[lib] test = false` says. Declined.
- **The gate's test command without `--all-targets`.** 108.1 s against
  106.9 s: nothing.
- **The three one-test binaries folded.** Closed before this work: the
  owner's "don't fold" of 2026-10-30, and about 3 s of wall then.
- **Debug info unpacked.** The same gain as not packing, and 105,971
  object files left behind after about thirty rebuilds. Declined for
  "off", above.
- **The search's tests in an unoptimised package of their own.** A
  search test edit 8.8 s to 4.2 s, from nothing 106.9 s to 86.5 s, and
  the tests run in the same time (112 against 104 test-seconds), so
  optimising the test code buys nothing. Parked: the trial was a
  symlinked directory, and a fifteenth crate wants a design.
- **The mock's rate-limit windows divided for every test.** 29 of
  about 800 test-seconds, the suite's wall time unmoved, and
  `decisions/frontends.md` already declines it until a measurement
  shows otherwise. Declined.
- **More test threads.** At 10, 16 and 24 threads the suite took 72 to
  80, 65 to 70 and 62 to 67 s; the summed test-seconds doubled, slow
  marks appeared and one more browser test failed. The suite is bound
  by the processor at ten. Declined.
- **A job's first readings sooner.** A product change worth about 2 s
  of the suite and up to half a second of each short command: #665.

## Windows

The hosted runner's own temp directory is on its system disk, where a
4 KB write and its flush took 2.0 ms against 0.24 ms on the drive the
checkout is on, and a store's fifteen full-sync commits 70 ms against
9.3 ms. Defender was ruled out: it is off on a hosted runner, and
switching it on changed nothing. No wait of the client's or the
harness's that only Windows meets was found. With the temp directory
moved the processor is the limit. Eight test threads on the four cores
was faster and failed browser tests in every run. PowerShell is
started 213 times by the printed-command tests, about 30 s of wall by
division, and was left alone.

**The compile** (the second investigator, runs 51695188466 and
51700061583). The hosted runner's two compiles, about 350 s together,
are bound by the processor, four cores about 95% busy. Linking, the
debug files included, is about 3%. The search, the planner and the
store are about 79% of the compiler's work, and the largest pass was
the thin link-time optimisation between a crate's own codegen units,
now off for every platform. Within one job, median and range:

| Setting, in the job's environment | Runs a side | As it was | With it |
| --- | --- | --- | --- |
| No debug info for the workspace | 4, 4 and 2 in three jobs | 347, 222, 357 s | 298, 202, 317 s |
| No link-time optimisation | 2 | 357 s (351 to 364) | 285 s (279 to 291) |
| Both | 2 | 357 s | 258 s (257 to 259) |
| Line tables only; another linker; the test step first; 16 codegen units | 4 or 2 | | no gain |
| The three crates unoptimised | 2 | 354 s | 153 s, and the suite 400 s to 640 s |

No debug info on the Windows job alone, 9 to 14% of its compile, was
parked: the gain is modest, and the job would build something a local
build does not.

## Faults found on the way

- The build cache's key did not read the root manifest, so a profile
  change made every later run rebuild the third-party crates and save
  nothing (`280d0575c`).

- `acquisition-verbs::daemon a_windows_login_at_each_state` hung
  because a restarted daemon was refused by the world's lock, which a
  stopped daemon lets go last. Fixed in the harness (`37e1dbc80`).
- `window::the_bar_is_the_programs_last_answer_whichever_request_is_lost`
  hung once between a login's start and its profile; not explained:
  #664.
- `login::a_logins_link_is_handed_once_to_the_persons_own_browser`
  read the record of the window's stand-in browser before the stand-in
  had written it: one failure in 14 loops of the login tests, and two
  in whole-suite runs. The record is now
  written, then a file that says the record is whole, which the test
  waits for. A first fix moved the record into place with `mv`, which
  a test's path does not hold: 30 loops of 30 failed, and none of it
  was committed. With the file: 0 of 30.
- A browser hung at its start once in about two thousand starts; the
  cause is not known, and the harness now names it (`edfe34d56`).
- A test run again from its own installation put a daemon's socket
  path past its cap under macOS's temp directory (`27287798d`).
- The trade check's message says a sibling clone is "past the pin"
  when it is behind it. Not filed.

## The reviews

Two outside readings (Codex, read-only), saved under
`roadmap/reviews/` until the close: no functional fault in either
range. Their findings were this record's absence from the tree, two
frames with fewer than five runs (completed above), a wait in the
browser start that a closed pipe could leave unbounded, and a pace
check that an unpaced reading could pass. The last two were fixed in
`79da8610f`, each shown failing under its break; the pace check's fix
went out again with the timers it rested on.
