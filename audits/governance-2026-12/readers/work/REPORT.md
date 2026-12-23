# Where the work went

Lens: a measurer. Measured 2026-12-22 at `22e44c8d4`: 5,348 non-merge
commits since 2026-08-16. Every script and table named here is in this
folder.

## 1. Summary

1. **Nothing has been released since 2026-10-22.** `v1.0.0-alpha.1` is
   the only release (29 archive downloads, some perhaps the owner's own
   machines). 4,038 commits stand after its tag. By the strict meaning,
   work since then has reached the owner and whoever builds from source.
2. **About a quarter of commits change what someone meets.** In a
   hand-labelled sample of 323, 23% (+-6) add to or fix what a user, an
   agent or GGG would meet; 55% (+-7) are rules, process or records only.
   The user-facing share shows no rise: 26, 20, 31, 17, 15% over five
   periods, each +-9 to 12, so no trend is proven either way.
3. **By step the picture reverses.** Of 242 steps closed since
   2026-11-09, 133 (55%) gave or fixed something a user or an agent meets.
   The overhead is inside each step: one that adds a capability averages
   12.9 commits, of which 5.1 change the product, 1.9 are briefs, 2.9 save
   reviews and 1.6 touch rules or the road.
4. **The command and tool surface was nearly complete by 2026-11-08** (56
   verbs, 30 MCP tools; now 57 and 31). 46% of all commits came after. They
   went into fixes, search words, the desktop window, and `acq web`, which
   took 23 of the 133 user-facing steps and is now to be deleted, never
   released.
5. **Output follows hours.** User-facing steps closed per clock hour that
   holds a commit ran 2.8 to 5.0 per ten hours for seven weeks, with no
   trend. The weekly swings are hours.
6. **Reading before acting was cut twice and is growing back.** A daemon
   builder: 110 KB (10-18), 73 (10-25), 128 (11-08), 81 (11-29), 94 now. The entry file
   went from 15 KB to 24 KB from 10-25 and was in neither cut.
7. **Checks accumulate.** Numbered checks in `arch-check.sh` went from 3
   to 13 in two months, with one retired. The gate lost one stage for good
   after a day; two other stage removals were reversed.
8. **Tests outgrew the product**: 0.72 test lines a product line in
   August, 1.70 now (code lines).

## 2. Findings

### 2.1 Commits by path, week by week (question 1)

`churn.py` classes each changed line; `weekly.py` and `table.py` print
shares. A commit takes one class, the first that fits: product (a
shipping code or table line changed, comments aside), tests, tools and
CI, user documents, rules, records, research. Rust is split
product/test by path and by `#[cfg(test)]`. **R** is defined in 2.7.
**Hours** are clock hours holding a commit. Percentages; "Lines" leaves
out research files and game tables.

| Week | Commits | Prod | Test | Tool | User | Rule | Rec | Res | Lines prod/test/tool/rule/rec | R | Hours |
|---|---|---|---|---|---|---|---|---|---|---|---|
| W33 | 8 | 25 | 0 | 0 | 0 | 50 | 0 | 12 | 48/6/0/4/0 | 0.33 | 6 |
| W34 | 68 | 34 | 3 | 3 | 6 | 32 | 0 | 4 | 46/30/0/18/0 | 0.79 | 24 |
| W35 | 97 | 32 | 5 | 9 | 10 | 21 | 0 | 7 | 46/28/4/17/0 | 0.82 | 43 |
| W36 | 153 | 37 | 2 | 10 | 3 | 26 | 14 | 3 | 40/28/5/13/12 | 0.67 | 52 |
| W37 | 250 | 22 | 11 | 8 | 1 | 34 | 7 | 12 | 28/33/8/10/16 | 0.34 | 74 |
| W38 | 137 | 11 | 4 | 1 | 1 | 15 | 31 | 35 | 37/30/0/1/30 | 0.13 | 45 |
| W39 | 163 | 28 | 9 | 6 | 0 | 36 | 1 | 18 | 39/44/5/11/1 | 0.49 | 52 |
| W40 | 36 | 3 | 0 | 25 | 0 | 11 | 0 | 61 | 22/22/50/6/0 | 0.04 | 10 |
| W41 | 103 | 27 | 6 | 8 | 0 | 17 | 1 | 37 | 36/49/7/2/3 | 0.47 | 39 |
| W42 | 235 | 39 | 9 | 12 | 1 | 19 | 16 | 2 | 20/21/10/28/18 | 0.96 | 66 |
| W43 | 369 | 35 | 11 | 7 | 2 | 28 | 14 | 0 | 28/41/3/8/20 | 0.74 | 69 |
| W44 | 872 | 25 | 12 | 8 | 0 | 21 | 31 | 1 | 17/52/3/2/25 | 0.45 | 110 |
| W45 | 418 | 30 | 10 | 2 | 0 | 16 | 41 | 0 | 24/42/1/1/32 | 0.50 | 70 |
| W46 | 257 | 22 | 6 | 6 | 0 | 26 | 39 | 0 | 42/20/4/4/30 | 0.33 | 45 |
| W47 | 222 | 23 | 9 | 5 | 0 | 15 | 41 | 1 | 37/43/6/2/10 | 0.37 | 41 |
| W48 | 529 | 16 | 13 | 8 | 0 | 16 | 45 | 0 | 22/31/4/1/42 | 0.26 | 82 |
| W49 | 334 | 27 | 10 | 8 | 0 | 16 | 38 | 0 | 28/28/2/2/39 | 0.49 | 61 |
| W50 | 530 | 32 | 6 | 4 | 0 | 12 | 44 | 0 | 12/14/2/0/72 | 0.56 | 89 |
| W51 | 283 | 27 | 9 | 5 | 0 | 9 | 49 | 0 | 29/35/4/0/31 | 0.46 | 40 |
| W52 | 284 | 25 | 12 | 12 | 1 | 17 | 32 | 0 | 10/17/3/0/69 | 0.48 | 28 |

W33 is one day. A few commits outside these classes (the C++ app's,
to W41; comment-only ones) make rows fall short of 100. Whole period, by
commits: product 26, tests 9, tools 6, user documents 1, rules 19,
records 30, research 4. By lines: product 23, tests 29, tools 3, user
documents 1, rules 5, records 39.

What the numbers cannot show: a line moved between files counts twice; one
raw data file can fill a week. W50's 72% records is mostly the lanes model
and its traces (`328007aff` alone is 83,069 lines), and W52's is mostly
the deletion of old briefs and reviews (`e54211010`, 76,269 lines). Read
the commit shares, not the line shares, for records.

Check on the classifier: product lines added less removed (231,383 -
89,906 = 141,477) against the product lines standing at the end (141,333).

Agreement with the earlier look (`../../data/commits_weekly.tsv`): its
"prose only" share is 52% in W44 and 61% in W48; my rules plus records is
52 and 61. The November baseline and re-measure (49.5%, 52.0% governance
only) agree too. I differ on the product side: it counts any touch of
`crates/`, tests and comments included (40% in W44, mine 25%).

### 2.2 What commits change for a person (question 2)

`sample.py`: 17 commits a week drawn at random (seed 20261222), W33 joined
to W34, C++-only commits left out, n = 323. **How I read them:** the
subject, the first 430 characters of the body and the lines by class, not
each diff; I then re-read 20 with longer messages and file lists and
changed none, though two (#147, #245) could sit in a neighbouring class.
One reader, no second rater. `labels.py` weights by week.

| Period | Adds | Fixes | Unseen product | Tests | Tools | Process, records | Research | Adds+fixes |
|---|---|---|---|---|---|---|---|---|
| W34-37 (to 09-13) | 7 | 18 | 9 | 4 | 5 | 44 | 12 | 26 +-11 |
| W38-41 (to 10-11) | 9 | 12 | 2 | 2 | 2 | 54 | 20 | 20 +-10 |
| W42-45 (to 11-08) | 6 | 24 | 1 | 12 | 4 | 52 | 0 | 31 +-12 |
| W46-49 (to 12-06) | 8 | 9 | 5 | 10 | 6 | 53 | 10 | 17 +-9 |
| W50-52 (to 12-22) | 6 | 9 | 0 | 0 | 6 | 68 | 12 | 15 +-11 |
| All | 7 +-4 | 15 +-5 | 3 | 7 | 5 | 55 +-7 | 8 | 23 +-6 |

"Adds" includes a commit that builds part of a capability. The path class
is a fair proxy: of 79 sampled product commits, 69 were user-facing and 9
invisible. Fixes outnumber additions about two to one, and many fixes
answer a review of code days or minutes old; I did not split those out.

### 2.3 Closed steps (question 3)

The `Step:` trailer begins 2026-11-09; about 130 earlier subjects say
"closed" with no trailer and are not classed. `steps.py` finds each step's
commits by its id, its brief and its reviews; `step-labels.txt` holds my
class for each, from the close's subject and the opening of its message.

| Week | Steps | Adds | Fixes | Unseen product | Tests | Tools | Process | Median hours | p90 | Median commits |
|---|---|---|---|---|---|---|---|---|---|---|
| W46 | 40 | 4 | 11 | 4 | 5 | 7 | 9 | 0.2 | 1.9 | 4 |
| W47 | 23 | 11 | 8 | 1 | 1 | 1 | 1 | 0.5 | 6.5 | 8 |
| W48 | 47 | 14 | 9 | 5 | 6 | 3 | 10 | 0.7 | 3.1 | 9 |
| W49 | 32 | 8 | 9 | 4 | 1 | 3 | 7 | 0.7 | 2.6 | 5 |
| W50 | 45 | 10 | 22 | 6 | 2 | 2 | 3 | 1.4 | 16.1 | 9 |
| W51 | 26 | 4 | 9 | 5 | 3 | 3 | 2 | 3.2 | 21.1 | 10 |
| W52 | 29 | 8 | 6 | 1 | 5 | 5 | 4 | 0.7 | 244 | 7 |
| All | 242 | 59 | 74 | 26 | 23 | 24 | 36 | 0.7 | 15.6 | 7 |

- The span runs from the first commit naming the step to its close, by
  author time. It omits thinking before the brief was committed. W52's
  tail is work built on branches on 12-17 and landed on 12-21.
- Steps got longer in W50 and W51, when the hard parts of the sender and
  the million-item corpus were built.
- Mean commits a step, by kind (`inside.py`; ids of one plain word left out):

| Step class | Product | Tests | Tools | Brief | Review saved | Rules, road | Other | Total |
|---|---|---|---|---|---|---|---|---|
| Adds (56) | 5.1 | 0.8 | 0.1 | 1.9 | 2.9 | 1.6 | 0.6 | 12.9 |
| Fixes (73) | 2.6 | 0.5 | 0.2 | 0.9 | 2.0 | 1.0 | 0.4 | 7.5 |
| Unseen product (26) | 2.5 | 0.6 | 0.1 | 1.0 | 1.8 | 0.7 | 0.5 | 7.1 |
| Tools (24) | 0.5 | 0.3 | 2.1 | 0.5 | 2.0 | 1.0 | 0.3 | 6.7 |

  A saved review is one file and cheap; a count of commits overstates its
  cost. What it cost in agent time I could not measure.

### 2.4 What a session must read (question 4)

`reading.py`, `reading.txt`; bytes. From 11-29 the builder's figure runs
that commit's own `bothy.py pack --path` on a scratch copy.

| Week ending | Entry file | Builder | Closer | Answerer |
|---|---|---|---|---|
| 08-23 | 0 | 42,856 | 42,623 | 42,623 |
| 08-30 | 2,944 | 109,000 | 108,767 | 108,767 |
| 09-06 | 5,212 | 81,657 | 96,141 | 46,884 |
| 09-13 | 7,654 | 109,975 | 68,233 | 71,326 |
| 09-20 | 6,472 | 106,300 | 36,771 | 72,051 |
| 09-27 | 6,897 | 106,909 | 59,609 | 73,582 |
| 10-04 | 6,897 | 106,909 | 59,414 | 73,582 |
| 10-11 | 7,144 | 108,506 | 60,987 | 76,709 |
| 10-18 | 8,409 | 110,211 | 53,469 | 85,596 |
| 10-25 | 15,246 | 73,342 | 42,538 | 72,205 |
| 11-01 | 16,527 | 102,836 | 61,873 | 82,361 |
| 11-08 | 16,617 | 127,703 | 83,048 | 93,837 |
| 11-15 | 20,365 | 85,591 | 50,256 | 98,370 |
| 11-22 | 20,789 | 88,263 | 52,405 | 100,083 |
| 11-29 | 22,418 | 81,203 | 56,980 | 112,081 |
| 12-06 | 22,702 | 81,594 | 52,311 | 114,230 |
| 12-13 | 23,948 | 91,197 | 54,863 | 118,893 |
| 12-20 | 23,948 | 92,351 | 55,069 | 119,486 |
| 12-22 | 24,456 | 94,196 | 57,104 | 125,052 |

Assumptions. *Builder*: changes `daemon.rs` with one test file and a brief
of that week's median size; reads what the entry file of the day named,
with the module doc. *Closer*: entry file, process rulings, road,
session-close and cold-review skills, brief template (before 10-20:
README, CONTEXT, the skill and the slice's open record; 09-20 found no
open record). *Answerer*: entry file, first section of the process
rulings, mock-session skill, CLI reference (88 KB now, and `--help` is an
allowed substitute, so its floor is about 36 KB). Code read is in none.

- The two real cuts were structural: the reset of 10-20 (slice records and
  README off the path) and the road's cut of 11-09 (57,579 to 4,950
  bytes). After
  the first the total rose 74% in two weeks; after the second it held for
  a month and has risen 16% since 11-29.
- Of the builder's 94 KB, 48 KB is the pack: the rulings that `daemon.rs`
  and its test cite, printed whole, and other headlines. It was 33 KB on
  11-29. That is now the largest and fastest-growing part.

### 2.5 Sizes (question 5)

`sizes.py`, `sizes.tsv` (weekly; snapshots here). Product and test are
Rust and page lines, comments and blanks included.

| Week ending | Product | Test | Tests | Tools+CI | Arch checks | Breakers | Workflows | Skills (bytes) | Live rulings | Records MB |
|---|---|---|---|---|---|---|---|---|---|---|
| 08-30 | 10,338 | 6,676 | 133 | 516 | 0 | 0 | - | 0 | 0 | 0 |
| 09-13 | 30,383 | 29,229 | 400 | 3,924 | 0 | 3 | - | 3 (13,076) | 88 | 0.2 |
| 10-11 | 54,426 | 61,769 | 780 | 9,694 | 0 | 4 | - | 5 (25,634) | 110 | 0.5 |
| 10-25 | 73,815 | 94,251 | 1,162 | 13,802 | 3 | 5 | 3 | 6 (41,101) | 145 | 2.0 |
| 11-08 | 96,249 | 139,817 | 1,595 | 15,973 | 8 | 8 | 4 | 6 (45,482) | 168 | 6.3 |
| 11-22 | 104,084 | 153,082 | 1,679 | 17,242 | 9 | 10 | 5 | 7 (51,680) | 195 | 7.7 |
| 12-06 | 123,421 | 184,821 | 1,972 | 20,581 | 12 | 10 | 6 | 7 (53,807) | - | 19.0 |
| 12-22 | 141,333 | 216,849 | 2,230 | 24,180 | 13 | 10 | 7 | 7 (59,876) | 181 | 22.7 |

- "Tests" counts `#[test]` attributes; generated cases are one each.
  "Live rulings" counts entries; 56 more are retired (from 11-26).
- Check scripts besides: `docs-check.sh` holds 10 numbered checks (2 on
  09-06, 6 on 09-13, 8 on 10-26); `trade-check.sh` has had no numbers
  since 12-01. The gate has 14 stages (9 at its first commit, 10-26).
- Comments were 11% of product comment-plus-code lines in August, 24 to
  26% since mid-September.
- `arch-check.sh` and its breakers are 158 KB.

### 2.6 What each check was for, and what was removed (question 6)

`checks.py`, `checks.txt` (commit and subject of every one).

*arch-check*: 5 dependency edges (09-07, first in docs-check); 7 one
reader of a group's meaning (09-20, `36a9738a0`); 8 one test binary a
crate (10-21); 9 tests spawn through the harness (10-28); 10 counted
blocking tasks (10-31); 11 probe-exempt routes are one set (11-01); 12
timers through the clock (11-01); 13 reqwest in one file (11-01, retired
the same day); 14 one test clock (11-05); 15 one production transport
(11-10); 16 an excluded mutant stands where named (11-24); 17 a facts file
opens by its account, 18 allocator (12-03); 19 one mock world (12-22).
By their subjects (I read few of the bodies) most came with a refactor
whose result they hold.

*docs-check*: byte budgets and stale identifiers (09-02); README form
(09-07); clone hooks (10-15); cited commits (10-20); goldens and document
paths by 10-26; stage list (11-09); working papers (12-22).

*Gate stages*: nine wrapped existing commands (`b3258038b`, 10-26);
`build` and `artifacts` came of a build that still had work after the
test run (#88, 10-27);
`fixtures` and `tree` from a gate that rewrote goldens (10-28); `features`
and `winclippy` (10-29).

*Removed and stayed removed*: `fixtures` (`6e7610c64`, 10-29), check 13
(`24052df03`, 11-01), the brainstorming-notes check (`202e46596`, 10-20),
byte budgets on documents (the last, the road's cap, `c38e66e27`, 12-06),
and drivers and scripts: soak, persistence, first-contact, two readers.

*Removed and put back*: `artifacts` (out `7177329c2`, back `45cb29464`,
same day) and `doc` (out `4b54e8c76` 10-29, back `5bd19a856` 11-23).

*What fires*: the project's own count for 11-10 to 11-28 (`42710b6ac`; I
could not open the file it read) is 280 full runs, 39 failing: test 13,
fmt 9, clippy 5, winclippy 5, tree 5, docs 3, arch 3, diff 2, bothy 1,
artifacts 1; build, doc, trade and features none.

### 2.7 One honest ratio (question 7)

**R = commits that change shipping code for each commit that changes only
rules, records, research, user documents or comments** (`ratio.py`; column
R above). It peaked at 0.96 in W42 (the trade import and the release), has
stood between 0.26 and 0.56 since W44, and is 0.48 now. I prefer it to
lines because no data file can swamp it, and to the hand sample because
anyone can recompute it weekly.

Weaknesses: it counts a saved review (one file, no thought) like a day's
build; it rises if a session squashes; product commits include invisible
refactors (9 of 79 sampled); it says nothing of value; and it treats a fix
of last hour's code as product. Two companions keep it honest: steps
closed that a user would meet, and **days since the last release** (61),
which no commit count can flatter.

By volume written, the means are larger still: since August, 19.4 MB
of Markdown was added (3.3 MB reviews, 4.4 MB briefs) with 8 MB of
commit messages; a commit message averages 1.3 to 1.8 KB since
mid-September.

### 2.8 Throughput (question 8)

`capability.py`, `capability.txt`, from the two references' histories.

| Week ending | Verbs | Flags | MCP tools | Parameters | Commits since last row |
|---|---|---|---|---|---|
| 09-13 | 50 | 62 | 17 | 35 | (first reference) |
| 10-11 | 49 | 80 | 18 | 40 | 439 |
| 10-25 | 50 | 88 | 25 | 76 | 604 |
| 11-08 | 56 | 109 | 30 | 110 | 1,290 |
| 11-22 | 55 | 112 | 30 | 111 | 479 |
| 12-06 | 57 | 113 | 31 | 113 | 863 |
| 12-22 | 57 | 113 | 31 | 113 | 1,097 |

The references miss the search language's words, better answers, `acq
web` (14 GET pages; my count reads only its router from 11-29) and the
desktop window (first commit 11-29; 26 steps, 15 of them user-facing). So this is
not "nothing shipped"; it is that the way in for commands stopped
widening and the work moved to a new frontend, correctness and speed.

`acq web`: first commits 10-25; 257 commits touch its files; its source
took 18,007 added lines and 12,970 lines stand, 9% of the product. On
11-19 it was ruled a bootstrap (C191), on 11-27 its new work was parked
(#354), on 12-15 its removal was ruled (#582). It has been in no release.

`hours.py`: product commits per hour holding a commit were 0.3 to 1.4
through W42 and 1.0 to 2.5 since. User-facing steps per ten such hours:
3.3, 4.6, 2.8, 2.8, 3.6, 3.2, 5.0. The November meta audit reached the
same reading from session transcripts. My proxy misses hours that ended in
no commit and cannot see parallel lanes.

## 3. What surprised me

- The step and commit pictures disagree this much. "Half the commits are
  governance" is true and does not mean half the steps are.
- The project knew the governance share: it measured it in November and
  December and got my numbers. The re-measure of 12-02 recorded a rise
  (49.5 to 52.0%) and closed, because its guard was review findings and
  not this share.
- A limit works as a target. Before C174's 8,000-byte line the median
  brief peaked at 13,220 bytes (W44); after it the weekly median has sat
  between 7,613 and 7,988, and 68 of 154 briefs peaked in the last 500
  bytes (`briefs.py`).
- All 604 issues are filed from the owner's account, 85 of them labelled
  a user's report. One comment is from anyone else.
- The largest single deletions of rules text were followed by regrowth
  within weeks; the largest deletions of records (12-22) are too new to
  judge.

## 4. What this lens cannot see

- Agent time and tokens: a commit is not a unit of cost. The thinking
  behind a review or a brief is invisible here.
- Faults that never happened. Counts show what a check costs, not what it
  prevented; a stage that never fires may still deter.
- Value: `acq accounts forget` and a reworded line are one step each.
- Whether sessions read what they were told to. I measured the asking.
- Reds before the push, beyond the one count quoted in 2.6.
- Steps before 2026-11-09, and any second opinion on my labels.

## 5. Cases to test a proposal against

**Should have gone by this evidence, and did not**

1. `REVIEW-CHECKLIST.md`: closed to new rows on 11-26 (`649e80ca2`, C182,
   structure before a rule); 90 table lines on 11-23, 89 now, 26,687 bytes.
   The review prompt still sends each reviewer to it. The rule that rows
   retire has retired almost none.
2. `roadmap/LEDGER.md` (139,198 bytes) with the two `STATE-*` files
   (110,382): C178 (the close commit) made `git log` the ledger on 11-09
   and says no file retells it. Nobody is sent there; the cost is search
   noise only, which is why nothing pushes it out.
3. C174's byte line (a brief's size): it halved briefs, then became
   the length to write to. Test whether a proposal can keep the first
   effect without the second. "Should go" is my weakest call here.

**Left**

1. The persistence live driver: its one live run was 08-30 (#287). It was
   then edited in over twenty commits, ruled "yes, retire it" on 12-15 and
   deleted on 12-22 (`65b665c29`), each property named with its holder.
   Sixteen weeks of upkeep for a tool nobody ran.
2. Arch check 13: added and retired on 11-01 (`d6208e382`, `24052df03`)
   when a crate edge made the fault impossible. The cleanest exit.
3. The road's prose, cap and C214 (the prune): 57,579 bytes on 11-08,
   capped, then replaced by issue numbers (C180, `c38e66e27`, 12-06). The
   owner, 12-08: "so far it's working well. i'd say keep for now." (#478).
   It has not grown back, because there is nowhere to write.

**Looks dead, carries weight**

1. The `artifacts` stage: retired on 10-29 as covered by `features`; the
   review the same day showed `features` holds less, and it returned
   (`45cb29464`). It fired once in 280 runs.
2. The `doc` stage: moved to CI on 10-29 to save 81 s; two broken links
   then passed the local gate and one turned `main` red (#257). Back on
   11-23. It fired in none of the counted runs.
3. C144's last clause (the account index is written atomically): cut on
   11-27 as mechanism (`f9732068`), restored the same day (`f32ed9d0e`)
   because a user's account selection after a crash rests on it.
4. C27 (a client that disappears leaves its jobs running): kept out of the
   retirement wave (`376d74c76`) since no test holds it on Windows.

## 6. What I would do (mine, optional)

1. Cut the release that #477 says waits on the owner's word, then report
   days since release beside every governance measure.
2. Leave the count of process steps alone and make the inside of a
   user-facing step lighter: save a step's reviews in one commit at its
   close, or outside the tree. That moves the numbers without removing a
   review.
3. Shrink `bothy.py pack` for the daemon before `AGENTS.md`: it is twice
   the size and growing faster.
4. For any new check, name the event that would retire it. Of the exits
   found here, the lasting ones had a named replacement holder.
5. Decide a frontend's fate before its second month: `acq web` is the
   largest avoidable cost I can point at, though its search form and its
   sittings taught the desktop window what to build, which I cannot price.
