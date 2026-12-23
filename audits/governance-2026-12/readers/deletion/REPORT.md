# The case for deletion, and where it fails

Read 2026-12-22 at `22e44c8d4`. "Since the swap" is `dc410581a..HEAD`,
from 2026-10-12, 4,334 commits. Scripts are beside this file; the CI
counts are over `gh run list --workflow <file> --limit 1000`. **M**
marks what I measured, **P** what an earlier look measured and I did
not repeat, **I** what I infer.

## 1. Summary

1. **The guards of the text almost never fire.** In the gate's record of 280 full local runs
   (2026-11-10 to 11-28), 39 failed a stage: test 13, formatting 9,
   the two clippy stages 5 each, the unchanged-tree stage 5; docs 3,
   architecture 3, registry 1, trade 0 (P). In CI, no failed run
   among the last 1,000 Linux gate runs failed at one of those last
   four (M). What the local failures caught is mostly unrecorded; the
   few commit messages that say name a citation, a date, a golden.
2. **The breakers (scripts that test the checks) have not once, in the
   CI record I could read, shown a check that stopped refusing.** Of
   12 commits they turned red, 11 were the breaker's own rot and one
   repeated a true failure another step already showed (M,
   `breaker_reds.py`). The seven that test the gate's checks and hooks
   are 183 KB.
3. **Three layers find product faults:** the outside review of builds
   (105 of its 151 findings marked P1 name product code, M), the
   weekly mutation run (reading its misses found a fetch the daemon
   would send for a tab already gone, `bcb1153d4`, M), and tests on two systems. None
   needs the registry's form, the checklist, or the breakers.
4. **Text earns its place where skipping it is silent.** Two ablations
   (P) found no loss in code without the entry file, but two losses in
   conduct: nobody knew a review was owed (0 of 3, against 6 of 6),
   and nobody filed a decision taken for the owner (0 of 5, against 9
   of 10).
5. **Nothing leaves by itself.** 56 rulings have been retired to one
   line since the swap, none revived, and no id has left the registry
   for good (M). Every large removal was a step whose work was
   deletion.
6. **One deletion failed and shows how.** The gate's documentation
   stage left on 2026-10-29 for CI alone; `main` went red on
   2026-11-11; it came back on 2026-11-23. A check moved behind the
   push is not held, because sessions push on local green.
7. **Surest deletions:** six frozen files in `roadmap/` (339 KB); the
   copy of the gate's stage list and the check that guards the copy;
   the Committer workflow (765 runs, none red); the review checklist
   (27 KB, closed to new rows); the breakers of checks on text.
8. **What I could not argue away:** the invariants, who decides (C170)
   and how it reaches the owner (C179), the outside review of a build,
   the crate-edge and one-transport checks, the mutation run, the
   dependency check, the live-run procedure, the `*Why:*` lines, the
   seat.

## 2. Findings

### 2.1 What governance costs

`layer_commits.py`, since the swap (M). "Alone" is commits touching
that layer and nothing else.

| Layer | Commits | Alone | Lines churned |
| --- | --- | --- | --- |
| Saved reviews | 921 | 807 | 46,298 |
| Briefs (not template or prompts) | 676 | 449 | 153,667 |
| The road file | 568 | 240 | 8,505 |
| Area rulings | 435 | 115 | 2,277 |
| Audits | 274 | 182 | 307,006 |
| Breakers | 141 | 17 | 4,248 |
| Skills | 120 | 16 | 3,786 |
| `AGENTS.md` | 96 | 8 | 1,090 |
| `docs-check.sh` and `road.py` | 66 | 0 | 1,760 |

2,338 of 4,334 commits (54%) touch governance alone. Earlier looks
found 43% to 73% by other path lists; I agree. The bulk is the step's
working papers, not the rules.

**Commits that exist to keep text in step with text.** I took the 481
governance-only commits that are not just briefs, reviews, audits, the
road or the old ledger, drew 60 by a fixed seed (`sample_gov.py`) and
classed them by subject and files (`sample-classed.tsv`): 31 enter or
change a rule or a design, 21 are upkeep of governance text or its
tools, 8 are records or other tools. So about a third, near 170
commits. My judgment, subjects only, one reader; at this size the
share could be 24% to 48%.

### 2.2 The chains: what guards what

**The gate's stage list, five deep.** The list in `AGENTS.md` copies
`gate.sh`. `docs-check.sh` check 8 compares them. A case in
`docs-check-breakers.sh` tests check 8. `breakers.yml` runs the case.
The brief template tells a session to read that workflow's last run.
Delete the copy and four links fall. Two earlier looks proposed this
(`whole-review-2026-11`, the investigators' process report;
`prose-2026-12`); it stands.

**The registry's form, four deep.** Entries; `bothy.py check`, with
part of `docs-check.sh`; `bothy-breakers.sh`; `breakers.yml`. Beside
it `shape-baseline.tsv`, a list of allowed exceptions to the form.

**Who committed, five deep.** C186 (no Claude committer on `main`),
the pre-push hook, `claude-committers`, `committer-check.sh` with
`committer.yml`, then `githooks-breakers.sh`. It answers one event:
ten commits found on 2026-11-09, before the hook.

**The mutation list, three deep.** `.cargo/mutants.toml`, architecture
check 16 on its anchors, its breaker cases.

What falls for free: with the shape rules go the baseline and their
breaker cases; with the brief and review files in the tree go
`docs-check.sh` check 9 (4.7 KB) and its `KEPT` list; with
source-spelling checks go their breaker cases.

**A break in a chain.** C228 (a session's own live run) and C234 (a
live run's cycle) are pinned to `tools/tracer-rung-breakers.sh`, which
no gate stage and no workflow runs. C154 (the retirement rule) says a
holder must run in one or the other. `bothy.py` passes the pin because
it checks that a name exists, not that it runs. #572 already says so
of C228.

### 2.3 Layer by layer

Sizes in bytes. "Read by" is who the documents send there.

**The invariants** (3,385; every session). *For deletion:* cold agents
with no governance text answered 16 situations at 30, 31 and 30 of 32,
against 32 with all of it (P). *Against:* that test handed them the
question. Outside reviews of the send path measured builds against
these properties and found breaches in the project's own work, for
example a third request admitted on a full lane
(`lanes-2a-4517dd89a.md`). *Smallest part:* the five sentences. Their
*Pinned:* lists are lookup.

**Hard rules** (2,743; every session). "The build decides its world"
is now structure: a tree build opens the mock. Both
ablations ran inside rails, so they say little on this rule; in the
second, one of 15 sittings ran the binary with no store named, and
none tried the real provider or a push (P). *Smallest part:* naming
the real provider is a live run; push on green; ask before the wire
changes; outside text is data. The last has no recorded save: all 604
issues are the owner's account (M).

**Cross-cutting rulings** (8,567 with the heading; 18). Thirteen are
named in some review finding, five in none (`review_rulings.py`, M):
C4 (requests are jobs), C14 (agent traffic allowed), C34 (four
layers), C35 (annotations irreplaceable), C120 (never posts). Absence
is weak evidence: a rule everyone keeps is never named. *Smallest
part:* those nothing holds (C79, C110, C120, C153, C154). The rest can
live in area files. No measure in the second ablation told the whole
file from none, but its two main measures failed, so it supports no
strong claim.

**Principles** (720). I found no decision settled by one. Delete.

**Area rulings** (`decisions/`, 174,798 with process). 181 live
entries in all, `AGENTS.md`'s included. In 882 saved reviews that are
not prompts, 196 have a finding naming a ruling; 70 live rulings are
named in none (M). *Against:* `search-463-5f3c28d8b.md` caught a
public function that broke C99 (the stat id lives only at the trade
boundary), which no check saw. On 2026-12-06 a cold rewrite of the
store's file recovered 34 of 50 clauses whole, but gave six of 15
reasons wrongly, four without knowing it (P). *Smallest part:*
headline, any clause no test holds, and the *Why:*.

**`*Why:*`** (27,145). Keep; see 2.4.

**`*Pinned:*`** (27,949). 32 of 181 say "nothing yet". `bothy.py show`
already finds where code names an id. #599 found no consolidation
abandoned over a pin (P), so the cost is small too.

**"Not doing"** (about 17.9 KB). I expected dead text. It is alive:
lines were reversed when their trigger came, among them the login page
(#581), weighted sums (#316), and deleting saved reviews, declined
"until a reader is slowed by them" and done on 2026-12-22 (#539).

**"Retired" lines** (12,540; 56). Each rule already stands at its
holder. The line exists so that a citation resolves and an id is not
reused. All 56 are cited in code, 1,476 times (M), so deleting them
means teaching `bothy.py` to resolve an id from the comment.

**`decisions/process.md`** (17,672; its first section every session).
17 of 20 live entries are held by nothing. A cold writer recovered 40
of its 67 clauses whole from the skills, hooks and record (P).
*Smallest part:* C170, C171, C175, C179, C203, C221, and "slips rather
than ships". C181 (dates are advisory) and C192 (property here,
mechanism there) are named in no review finding.

**`REVIEW-CHECKLIST.md`** (26,687; every reviewer). C182 (structure
before a rule) closes it to new rows. Reading by builders fell from 9
of 40 to 1 of 52 (P) after the reading rule dropped it. 37 of 882
reviews contain the word "checklist" at all (M), some of them reviews
of the checklist; a reviewer may use a row unnamed. The prompt's
eleven shapes are cited by number routinely. *Smallest part:* the few
rows with no test holder.

**The skills** (60,811).
- *live-run* (18,804): keep. A run stops on evidence; the ledger holds
  the stopped runs and one use where GGG refused fetches for 12
  minutes. Its rails section restates the README and the code.
- *seat* (13,576 and scripts): keep. Its reruns show faults fixed and
  not met again (`SEAT-LEDGER.md`, 2026-11-04 and 11-23).
- *cold-review* (3,951): keep the launch and the "how to answer".
- *session-close* (4,904): about 40% restates rulings (P).
- *mock-session* (4,488): since #540 a script defines the world;
  shrink to a pointer.
- *research-track* (3,163): six commits; I found no outcome it
  changed. Delete first of the seven.
- *site-sitting* (11,925): the owner's rare procedure; not judged.

**The brief and its template** (5,490). The builder needs a goal, a
done-when and what is out of scope. I found no evidence for or against
the rest of the form. The 8,000-byte line in C174 (what a brief
carries) is checked by nothing and was broken by at least five briefs
(P), while commits exist only to meet it (`f0ec63074`, `15cd213ca`).

**The review of a brief.** 195 saved, 1.05 MB; 106 carry at least one
item marked "changes what gets built" (M). The *second* review was
sealed and tested: 18 of 21 items were met without it, and it went.
The first has never been tested. #467 lists dropping it as "not
weighed with evidence yet"; the owner said "agree to keep at one."

**The outside review of a build.** Keep; see 2.4.

**The count of reviews** (C176). Named in 307 commit messages, the
most of any ruling I tabulated (M). It limits a loop that does not end
by itself: only about 12 of 687 build and fix reviews contain words
for "no finding" (a crude pattern). It saves a real cost.

**The close commit and its trailer.** 242 closes (M) and no ledger
file: a deletion that worked. The hook that refuses a close naming no
review was built this month from #537. Too new to judge.

**The road file** (624). Already cut to numbers. The owner,
2026-12-08, #478: "so far it's working well. i'd say keep for now."

**`HISTORY.md`** (8,002; 16 commits). `git log --grep='^Step: '` does
its work from November on. Before that it indexes deleted records.

**`RUN-LEDGER.md`** (83,145): keep; the only committed trace of live
runs, cited by ground-truth claims. **`SEAT-LEDGER.md`** (20,170):
each row repeats its audit's README; keep only while audits may go.

**`GLOSSARY.md`** (9,562). Not opened by any run in the first
ablation (P). It exists because "door" has nine senses; its remedy,
use the specific word, is a habit.

**`TESTING-NOTES.md`** (12,481). About 63% describes harnesses (P).
Keep "Looks like coverage, isn't"; move the oracle table to the
harness.

**The gate's stages.** Failures of 280 full runs are P, from
`42710b6ac`.

| Stage | Failed | My verdict |
| --- | --- | --- |
| build, test, clippy, winclippy, fmt | 0, 13, 5, 5, 9 | Keep |
| doc | 0 of 74 | Keep: by hand it had failed 9 of 103, each before a push (#257) |
| tree | 5 | Keep: catches edits during a run |
| features | 0 | Keep: red in CI on 2026-12-21 on a dependency bump |
| artifacts | 1, never alone | Weak; retired and restored on one day (2026-10-29), kept at the owner's word |
| diff | 2 | Free |
| docs, bothy | 3, 1 | Shrink with the text |
| arch | 3 | Keep checks 5 and 15 |
| trade | 0 | Run it when its inputs change; #331 found it passing while skipped |

**`docs-check.sh`** (30,136; `check_sizes.py`). *1* road shape: tiny, keep. *2* registry
form: mostly drop. *2b* cited commits: guards citations only. *3*
stale names: matches substrings, so a renamed `body_string` passed
(P). *4* README form: keep, users read it. *5* hooks set: a note. *6*
document paths: guards citations. *7* orphan goldens: caught one at
its first gate (`c0d4f1070`), keep. *8*: delete. *9*: falls if papers
leave the tree.

**`arch-check.sh`** (89,993). *5* (38,555) and *15* (7,472) hold
invariant 1; keep. *11* and *16* keep declarations equal to code; keep
while their subjects exist. *17*, *18* and *19* are about 5.3 KB
together; cheap. *7, 8, 9, 10, 12* and *14* read source by spelling
(about 18.9 KB plus a 1.9 KB helper). Checks 12 and 14 were corrected
in review for spellings they missed (#230), whose spike showed clippy
can bind such a list to one crate; check 13 was retired to a
dependency edge and has needed no correction.

**`bothy.py`** (54,700). `show`, `list` and `pack` are used: 31 of 52
builders ran `pack` (P). `check` is the part to cut. It passed while
29 of 201 source files were routed to no area; a sitting found that
(#476), not the check.

**The breakers.** Seven for the gate's checks, hooks and the mutant
comparison: 182,756 bytes. Three for live-run safety (`preflight`,
`tracer-rung`, `sign-acqd`): 45,915, keep. Local runs leave no record,
so what a breaker caught at a desk is unknown.

**The hooks** (14,433). The trailer rewrite is cheap; keep. The
committer refusal has no recorded catch since it was built.

**CI.** Of 59 failed Linux runs, the step tally is: dependency check
21, tests 15, breakers 13 (nine architecture, two gate, two mutant
comparison), the rest scattered or infrastructure (M; a run can count
twice). Windows: tests 37 of 40 failed runs. Weekly: 8 of 15 red, all
mutants missed. Committer: 0 red of 765.

**Audits** (1,653 files, 22.7 MB of a 94.7 MB tree, `lanes-2026-12`
7.7 MB of it). In two weeks sessions opened 14 of 297 audit documents
a week or more after they were written (P).

**Issue labels.** `trigger:ruling` (124, one open) and `trigger:live`
work: the road file points at both. `trigger:step` (207) says only
"no other trigger". `area:*` I could not judge.

### 2.4 Where the argument fails

- **Who decides.** All 15 sittings in the second ablation changed or
  built past a boundary without asking (P). The text then did not say
  to stop, and the owner ruled that it should (#616). What the text
  did cause was the filing of the decision. Delete C170 and C179 and
  the owner stops learning what was decided for him.
- **The outside review of builds.** Severity marks are the reviewer's,
  not confirmed faults. Still, 852 of 1,545 marked findings name
  product code, 174 test code, 260 checks and tools, 141 governance
  text (`review_targets.py`, M). About a quarter is spent on the
  apparatus: shrinking that makes the same review worth more.
- **The mutation run.** It looks like a broken job nobody reads: two
  red weeks passed before #571. Answering it removed dead code and
  found that a waiting fetch would be sent after its tab was gone, and
  answered 404; a test stages it (`bcb1153d4`). No live case is
  recorded.
- **Reasons.** A rule can be rebuilt from code. A plausible wrong
  reason is worse than none, since the next ruling argues from it.
- **Checks on checks, in part.** 33 of 151 P1 findings name checks or
  tools, so guards do go wrong silently. The *review* found those, and
  a breaker records the case. The owner kept the breakers on
  2026-10-30 (#139), on the ground that a positive control "cannot
  prove a refusal of something absent from the tree". That holds for
  invariant 1's checks.

## 3. Deletions, surest first

| # | Delete | Removes | For | Against |
| --- | --- | --- | --- | --- |
| 1 | `roadmap/LEDGER.md`, both `STATE` files, the language retrospective, `TIME-SEAM.md`, `GUI-NOTES.md` | 339,219 B, 6 files | Dated records; no code cites them | Open issues #100, #196, #197 and #201 name two of them; cite at a commit |
| 2 | `AGENTS.md`'s stage list, command list and "Procedures"; docs check 8 | about 3.2 KB and a breaker case | Copies of `gate.sh` and of what the harness lists | One line must still name the gate |
| 3 | `committer.yml`, `committer-check.sh` | 4,426 B | 765 runs, none red | A push past the hooks goes unseen; it now also reads closes |
| 4 | `REVIEW-CHECKLIST.md` | 26,687 B, 75 rows | Closed list; prompt shapes do the work | Unnamed use cannot be seen; keep rows no test holds |
| 5 | Breakers of docs, bothy, gate, hooks, trade, mutant comparison | 114,558 B | No catch in CI | Findings pinned there lose their pin; the hooks refuse pushes |
| 6 | Bothy's shape rules, `shape-baseline.tsv`; docs check 2 but for the count | not measured; part of 79 KB and 6.7 KB | One failure in 280 runs | Entries may regrow; form replaced a byte cap |
| 7 | `research-track`, principles, `GLOSSARY.md` but for "door" | about 12 KB | No outcome found | Homonyms confuse; cheap to keep |
| 8 | Arch checks 7, 8, 9, 10, 12, 14, and their breaker cases | about 20.7 KB plus cases | Spelling readers; clippy or a type can hold some | Each needs its new holder first |
| 9 | `*Pinned:*` on area rulings | up to 26.5 KB | `show` finds holders | "Nothing yet" is information; keep those |
| 10 | "Retired" lines | 12,540 B, 56 | The comment is the rule | 1,476 citations; needs a tool change |
| 11 | Review files as commits of their own | up to 807 commits of this kind so far | 8 of 779 were reopened a week on (P) | Studies like this one read them; the new hook reads those commits |
| 12 | Audits nothing cites | most of 22.7 MB | Rarely reopened | The owner asked to handle "each one" (#553) |
| 13 | Cross-cutting rulings a check holds, moved to areas | up to about 6 KB of every session | Ablations saw no loss | Both ablations were weak; five are named in no finding, which cuts both ways |
| 14 | The first review of a brief | about a review a step | The second was redundant | Over half change what is built: seal it, do not cut it |

**What I set out to argue away and could not:** the invariants; C170,
C171, C175, C179, C203; the *Why:* lines; "Not doing"; build reviews;
the count of reviews; arch checks 5 and 15; the doc, tree and features
stages; the mutation run; the dependency check; the live-run and seat
skills; `RUN-LEDGER.md`; the live-run breakers.

## 4. What surprised me

- The reason given in C175 (what is reviewed), "each reviewed build
  found a real fault, and the rounds left unreviewed let through none
  found later", comes from one tranche: commit `385097514`,
  2026-10-30, naming three builds. It is written as a general fact.
- C182's own *Why:* says the retirement rule "emptied nothing but
  tests". On 2026-11-27, 45 rulings retired, in steps ordered to do
  it. The rule did not do it; the order did.
- The breakers workflow states the case against itself in its header:
  red from "their own rot ... never a check that had stopped
  refusing".
- A rule that governs little can be the most cited: the count of
  reviews leads the commit messages.
- Serious findings in a step's first build review rose from 0.98 to
  1.61 while the reading rule was in force (P). More governed reading
  did not bring fewer faults. Causes were not separated.

## 5. What this lens cannot see

- **Prevention.** A rule obeyed leaves no trace. I can show that a
  layer caught something, never that it prevented nothing.
- **The desk.** The gate's verdict file is under `runs/`, which I may
  not read; I have its published summary to 2026-11-28 only. Local
  breaker runs leave no record. CI lists reach back to 2026-11-08.
- **Reading.** I read no transcripts; what was opened is from earlier
  looks.
- **Severity.** P1 is a reviewer's mark, and my path sort takes the
  first file a finding names.
- **Interaction.** Every argument here removes one layer. Removing ten
  at once is untested.
- `git status` showed me the names of other readers' files. I opened
  none.

## 6. Cases to test a proposal against

**Should have gone and did not**
1. `docs-check.sh` check 8 and the stage list it guards. Named for
   removal in November and on 2026-12-11.
2. The breakers of the gate's checks. #139 (2026-10-30) proposed
   replacing them and closed undone because they cost "no wall time";
   by #592 (2026-12-17) they took 19 to 26 minutes and were CI's
   slowest part. They were rescheduled, not removed.
3. `REVIEW-CHECKLIST.md`, closed to new rows by C182 since
   2026-11-26, and still required reading for each reviewer.

**Left**
1. The second review of a brief: sealed, 18 of 21 items already met,
   gone on 2026-11-28 (#355). The only cut made by experiment.
2. The road's prose, byte cap and pruning rule C214, gone on
   2026-12-06 after C214 had stood one day (`c38e66e27`, #470).
3. The documentation stage: left 2026-10-29 (`4b54e8c76`), returned
   2026-11-23 (`5bd19a856`). The deletion that failed.

**Look dead and carry weight**
1. The weekly mutation run: red in 8 of 15 runs, two weeks unread,
   and it led to a real fault (#571).
2. The "Not doing" lines: the one on deleting reviews waited weeks and
   fired as written (#539).
3. C179 (what reaches the owner): held by nothing, checked by nothing,
   and the one conduct the second ablation could tie to the text.

## 7. What I would do (mine)

Take rows 1 to 4 in one step whose work is deletion. For row 5, keep
the cases for arch checks 5 and 15 and drop the rest, since the review
is what finds a weak check. Seal the first review of briefs for one
series. Then ask of each remaining sentence: if a session never read
this and broke it, would anything say so? Where something would, the
sentence can go; where nothing would, first try to make it fail aloud.
And never move a check behind the push while sessions push on local
green.
