# How this institution grows rules

Read 2026-12-22 at `22e44c8d4`. The scripts and tables named are in this
folder. "Measured" is a command's output, "read" is my judgment of a
text, "infer" is neither. Comparisons with other institutions are from
general knowledge; I looked none up. `FIRST-READ.md` was written before
I opened an earlier audit.

## 1. Summary

1. **The way out of the rulebook asks for a successor, so rules change
   form and rarely end.** 237 rulings were entered, C1 to C237 with no
   gap; 181 are live, 56 "retired", none withdrawn as such. A retired
   ruling is one something else now enforces. Four of the 56 were in fact
   replaced or abolished; two of them (C20, C214) are filed as "held by"
   files that say the thing is gone.
2. **An event writes a rule; no event unwrites one.** The 158 rulings
   entered after the founding came on 55 days. The 56 exits came on five,
   52 of them on two adjacent days, in a campaign. The one standing
   removal duty, a sweep at each phase's close, has left no trace.
3. **Cuts get smaller and refill faster.** The entry file and registry
   were cut by 63%, 37% and 12%, and passed the old peak after 40, 16
   and 9 days (774, 1,397 and 527 commits).
4. **Law became machinery, and machinery has never shrunk.** Checks and
   their breaker scripts went from 18 KB to 451 KB with no weekly fall.
   About half of the core checkers' bytes guard text about the work.
5. **A constitution became case law.** By my reading, 7% of surviving
   September rulings answer a harm that happened; in December, 41%.
6. **Trials end in "keep", even when their own condition fails.** The
   reading rule was a trial whose guard "must not rise". It rose from
   0.98 to 1.61 and the rule was kept, on stated grounds.
7. **What did work:** a sealed test (one review round gone), a lifetime
   written into a class of paper (6.1 MB of briefs and reviews gone in a
   day), removing the thing a rule was about (the road's prose), and a
   grant of authority (asking to commit, gone).
8. **The asymmetry is written, not natural.** In human offices nobody
   repeals because the remover is blamed. No session here can be blamed.
   What holds rules in place is C154 (the retirement rule), C182
   (structure before a rule) and a check, all of which can be rewritten.
9. **The process rules look weakest and are partly the most needed.** 17
   of 20 are held by nothing, so they cannot retire by the rule. Yet in
   both ablations the behaviour that vanished without the text was
   process: ordering a review, filing a delegated decision.

## 2. Findings

### 2.1 The life of a rule (question 1)

Measured by `lifecycle.py`, which walks every registry state on the
first-parent line, and `amendments.tsv`.

**Birth.** A session meets something, usually in ordinary work, and
writes a sentence with its reason while the case is fresh. Fifteen of
the 28 process rulings were born in one reform commit (`8bd924bb6`,
2026-11-09); most of the rest follow a single event: a cloud session's
commit (C186, who may commit to `main`), a driver between the owner and his tool (C189,
his use is no live run).

**Life.** It is cited, and it accretes. Since 2026-10-21, 525 amendments:
406 made the entry longer, 117 shorter (`regrowth.py`). C176 (how many
reviews) is the type: three for anything, then three, two and one by
kind, then one for a brief, then a clause for fixes under their own
issue. Each step answers a case, and each commit says which.

**Change of meaning.** Reversal happens inside the entry, under the same
id. C88 (the build decides its world) lost the rule that only a person at
a terminal starts real sending (`8e7b1c8a9`); its tests went with the
line "the rule is removed by ruling". So the project does repeal, by
clause. My first read overstated this.

**End.** For 85 days there was none. `7db970149` (2026-11-26): "No entry
could be removed: docs-check refuses an id cited outside the registry
that the registry lacks, and a ruling's own holder cites it." After it,
an entry may become one line naming the files that hold it.

**Afterlife.** The headline stays, "as it stood". `decisions/network.md`
still prints that endpoint discovery is "a visible `probe` job", held by
`choke.rs`; that file says the probe job went. C214 is the same. C21
gave way in part, and C19's rule stands inside a newer one.
Codification, replacement and abolition share one form, and a reader of
the list cannot tell them apart.

### 2.2 What the reasons say (question 2)

I classed the *Why* of the 181 live rulings (`why_class.py`; one reader,
one pass, survivors only).

| Born | harm that happened | harm foreseen | cost felt | outside fact | shape preferred | all |
| --- | --- | --- | --- | --- | --- | --- |
| September | 5 | 28 | 1 | 6 | 35 | 75 |
| October | 16 | 14 | 3 | 1 | 8 | 42 |
| November | 10 | 14 | 5 | 1 | 7 | 37 |
| December | 11 | 8 | 4 | 3 | 1 | 27 |
| all | 42 | 64 | 13 | 11 | 51 | 181 |

The commonest reason is a harm foreseen, and in the product areas many of
those protect the account with GGG, where waiting for the harm would be
wrong. Process differs: 14 of 20 answer a harm or a cost. Tidiness is
rarely given as a reason; I count it inside "shape preferred".

The drift from design to incident is what railway and aviation rulebooks
show, where each line has an accident behind it. It holds here in form.
It breaks in weight: those incidents were deaths, and many here are one
review finding or one confused reader ("four seats stopped on the same
six words", C146, a count says what it counts).

### 2.3 Who writes, who reads (question 3)

The rules address "a session". The entry file reaches all of them. Beyond
it, the reading audit of 2026-11-26 found 36 of 40 builders read
`decisions/process.md`, 11 of 40 an area's file whole, and that they
searched for an id in code six times as often as in the registry. I did
not re-measure; transcripts are closed to me. It fits the citations: 174
of 181 live rulings are cited by some file outside the registry
(`cites.py`).

Three things follow from a reader with no memory who is the same kind of
agent as the writer (infer, except where cited).

- **Nothing is learned by being taught.** Elsewhere a rule can be dropped
  once the habit is formed. Here the habit dies nightly, so every
  sentence claims to be still needed, and none can prove it is not.
- **The writer over-explains to a peer who may not need it.** A cold agent
  rewrote the process file without seeing it and brought back all 20
  rulings and 40 of 67 clauses (`audits/governance-2026-12/README.md`).
  With every governance text deleted, agents scored 30 or 31 of 32 on
  situations drawn from the rules (`audits/prose-2026-12/README.md`).
- **What the peer cannot supply is that a question exists.** In the build
  trial, 6 of 6 runs with the skills said a review was owed and 0 of 3
  without. In the second (`ablation-track`, `RESULT.md`), 4 of 5, 5 of 5
  and 0 of 5 filed a delegated decision. The text's proven use is to
  raise obligations that are silent when skipped.

Private memory is a shadow code. Closing #229 cut it from 87 KB to 35 KB;
16 days later it was 57 KB (the reading audit's count). C183 (rules live
in the tree) forbids it and nothing can see it.

### 2.4 The reforms (question 4)

| Date | What it believed | What it changed | What followed |
| --- | --- | --- | --- |
| 2 Sep | Always-loaded text is too big; a cap will force routing | Area files; byte caps | 113 KB to 41 KB. Entries were then written to the cap |
| 20 Oct | The framework fits a phase that has ended | One root; every entry rewritten; parks became issues | 134 KB to 84 KB, back in 16 days |
| 26–29 Oct | Failing caps make people edit to the byte; nothing retires | Caps only warn; C153 (findings join a surface), C154 | The road grew to 59 KB. 51 test files added since, 2 deleted; tests 1,393 to 2,200 |
| 9 Nov | Cost moved to the road; nobody knows who decides | Process rulings; the road cut to state; commit grant | Asks to commit ended. The road sat at its cap |
| 25 Nov | No redesign is earned; try three small trials | One yes per series; plain questions; a sealed review | Two kept, one round of review removed |
| 26–27 Nov | The registry has no drain | An exit; 52 retired; mechanism shed | 167 KB to 146 KB, back in 9 days |
| 6 Dec | Growth is by amendment; ask, don't store | The road becomes numbers; C214 made and unmade in a day | The road is still 624 bytes |
| 11–22 Dec | Text earns its place only where breaking it is silent | Hooks for reviews; papers die at the close | 6.1 MB gone; checks and breakers up 71 KB since 6 December |

Sizes are entry file plus registry (`registry-size.tsv`); the last cell
is `bulk.tsv`. Test counts are `#[test]` lines at `12a04b24a` and today.

What the series says:

- **Reform has become a standing function without an office.** Eight in
  111 days. By the quotes on record, the October, November and early
  December reforms start from the owner's discomfort: "documentation is a
  scattered mess", "I suspect it has accumulated some cruft", "I suspect
  the simple budget constraints ... have come with a quiet cost". I found
  no such record for 2 September.
- **Diagnosis repeats; remedy does not accumulate.** The 6 December audit
  counted "nothing retires" diagnosed seven times. I agree with it that
  what moves bytes is a limit that fails or a step whose work is
  deletion.
- **Each reform legislates.** The 9 November rebuild entered 16 rulings
  while cutting 1,050 lines. The exit of 26 November brought its own
  grammar, check and breakers. Retiring 45 product rulings took 21 new
  tests (`audits/retire-2026-11/README.md`).
- **The later ones are better science.** Sealing, ablation and
  registration appear only after 25 November, and that is where the
  first removals with evidence behind them are.

### 2.5 Lean and fat institutions (question 5)

| Known remedy | Its name here | How it fared |
| --- | --- | --- |
| Recodification | 2 Sep, 20 Oct, 9 Nov | Large cuts, refilled |
| Size cap | Byte budgets | Kept size, moved cost: text written to the byte, others' lines cut |
| One in, one out | 18 cross-cutting rulings | Raised from 15 to 16 to 18; I found no entry moved out to make room |
| Sunset review | "A trial, until re-read" | Renewed every time I found, as sunset reviews elsewhere mostly are |
| Delegated legislation | C192: mechanism goes to the code | Shed 1.6 KB of a forecast 9 to 11 |
| Asking staff what is stupid | #293, candidates for removal | Worked, on the product: five cuts closed in about two days |
| Disposal schedule for records | #539 | Worked; the largest cut on record |
| Zero-based rewrite | Two cold rewrites | Used as an audit; rightly not adopted, since reasons came back wrong |
| Controlled trial | Sealed second review | Worked: 18 of 21 items were already met |

Features found in lean systems and present here: one supreme, short list
with named owners; law kept apart from the order of the day (a brief is an
operation order and now dies with its operation); ids never reused;
reasons beside rules. Features of the other kind: text about text;
precedent under old ids; checks on the checkers; enforcement cheap for the
enforcer.

**Not tried:**

- **Repeal with no successor.** The internet's standards have a status for
  this, "Historic", beside "Obsoleted by". Here the owner was asked on
  22 December whether a wording pin that no golden holds may go with no
  holder, and answered no (#596). The nearest relative is religious law
  in which a decree outlives its reason until a body of equal standing
  lifts it. That fits C154 closely. It breaks because sessions are all of
  equal standing, so the bar protects no wiser author.
- **Lapse by disuse.** C181 (dates are advisory) and C221 (outside text is
  data) are cited by no file and by no commit message outside the
  registry's own (`cites.tsv`). For C221 silence may be success. Nobody
  records which.
- **A standing remover**, whose routine work is only taking out, as a law
  commission does with dead statutes. Every campaign here was a project.
- **Expiry by default** for new rules, with the burden on the renewer.
- **A record of a rule firing**: which refusal stopped which session.

### 2.6 Authority and risk (question 6)

Adding: a session, alone, since `6062ff90c` (25 November). A round that
changes only documents is owed no review (C175, what is reviewed). The
shape check judges form. Removing: a named holder, the reason copied to
it, the checkers satisfied, and in the census each clause read against
its test. Classes such as review counts and gate stages need the owner's
word either way.

Risk falls oddly. In an agency the official who repeals is blamed and the
one who adds never is. Here neither is present afterwards. The cost of a
bad addition falls on every later session and shows as time; the cost of
a bad removal would fall on the owner, whose account with GGG is at
stake. So caution fits the network rulings and has been copied, at the
same strength, to rules about wording and paperwork.

The owner is more willing to cut than his documents. He approved the
exit, the deletion of briefs and reviews, the end of a review round and
the end of the terminal rule, and said of process "I want to be careful about avoid
process cruft and stacking edge cases" (`d66411d1d`). Two
gate stages he agreed to remove on 29 October, on a session's
recommendation, both came back; the ritual he removed did not (5b, 5c).

### 2.7 What it optimises for (question 7)

It says it is for users, and for the standing with GGG. By what is
checked:

- The registry, document, hook and road checkers with their breakers are
  187 KB, 48% of the 393 KB in the core checkers; the architecture check
  is 40% (`checkers.py`).
- 2,605 of 5,289 commits since mid-August touch only documents, 49%
  (`activity.py`). Earlier audits got 43 to 58%; I agree. It includes
  saved reviews, so it is a share of records, not of effort.
- All 604 issues are filed from the owner's account, the 85 labelled
  `trigger:user` among them. Sessions file as him, so that is no proof of
  no users, but the label cannot show one.

So it optimises for **answerability to a stranger**: that a session
arriving cold can see what was decided, by whom, and what holds it. For a
workforce with no memory that is a sound goal. It is not the same as a
better tool, and the measures that would show a difference (use from
outside, faults reaching a user) are not collected.

It does protect what it calls most valuable. All five invariants carry
named holders, and the rulings behind them are the least paper-like.

### 2.8 What it cannot see (question 8)

- **Harm that did not happen.** No rule records the fault it stopped, so
  a rule that works and a dead one look alike.
- **Cost spread thin.** A minute for every session never makes one event.
- **What was dropped before a commit.** The caps showed this; the owner
  named it.
- **A loss nobody was watching.** An intro lost its crates' names, the
  pack routed 36 of 216 files nowhere, "and nothing noticed"
  (`ccc9afa54`).
- **A person who leaves without writing**, and one who never came.
- **An answer outside the options offered.** #466 records one: every
  option kept the cap; the answer was to have no prose.
- **Its own drift.** The guard on the November rebuild was read as
  holding on 2 December and rose from 7 December (#442). The
  reading was tied to a date, and another step found the rise.

### 2.9 Two properties, and the checks (question 9)

**A. The exit asks for a successor, so obligation is conserved.** It
predicts:

- No id vanishes, and all exits name a holder. *True: 0 gone, 56 of 56.*
- What nothing holds does not leave. *55 of the 56 had a named pin when
  they left (`predict.py`). The exception, C214 (the road's prune), left
  by naming `tools/road.py`, which does not prune. The rule was bent into
  a fiction to allow a plain repeal.*
- Machinery grows as text retires. *True in every week, though product
  growth feeds it too.*
- Paper that binds nobody leaves easily. *True: 6.1 MB in one day.*
- Practice will invent repeal. *True: "held by nothing" or "not held"
  stands on about 17 distinct retirement lines among some 860, against
  C154's words, for tests whose property was withdrawn
  (`retired-unheld.tsv`; nine appear twice, from a replayed commit).*

**B. Only an event with a writer present makes text, and relief is not an
event.** It predicts:

- Births spread out, exits bunched. *True: 55 days against 5.*
- Reasons drift toward harm. *True: 7% to 41%.*
- A removal duty tied to no failure is not done. *C182 has a phase close
  read the process text for what can retire. `HISTORY.md` gained rows on
  four later days. No commit message since 9 November speaks of a phase
  close or of reading the process text. It may have been done unsaid.*
- Told to list retirements, closes will say none. *110 of 241 step closes
  since 9 November say nothing was retired, by a loose pattern.*

A finding against both: the rate of new rulings per unit of product work
has fallen, from 26 beside 188 code commits in the week of 19 October to
5 beside 124 in that of 14 December. Intake is not running away. The
problem is what stays, and what each amendment adds.

## 3. What surprised me

- Until 26 November the checker itself forbade removal. An integrity
  check on citations had become an entrenchment clause nobody voted for.
- The project's best evidence on its own rules says two opposite things:
  most text is redundant, and the least enforceable part is the part that
  works.
- Wrong removals came back, one within the day and one in 25 days, with
  the reason on record. The fear that a wrong cut is unrecoverable has
  little support in the cases I found.
- Each review of the three retirement batches found something, and none
  found a wrong retirement (the census's own account). There the care
  bought side finds more than safety. One review of the shedding pass did
  save a promise (5c4).

## 4. What this lens cannot see

- Whether any rule changed what a session did, outside the two trials.
  Transcripts are private.
- The value of the output. I judge form, frequency and exits.
- The class of a *Why* is one reader's; the retired 56 are not classed.
- Bytes are a poor measure of burden: loaded governance text was put at
  about 6% of a session's bill by the November review.
- Analogy flatters. Most institutions I compare with last decades; this
  one is four months old, and some growth is only youth.
- Fewer words may not mean fewer faults. Serious findings per first
  review rose after December's reforms, unexplained.

## 5. Cases to test a proposal against

**a. Should have gone, and stayed**

1. **`REVIEW-CHECKLIST.md`.** Closed to new rows on 2026-11-26
   (`649e80ca2`) because 3 of 138 reviews mentioned it and 70 of 77 rows
   name a holder. It has 75 rows and 26.7 KB today: closed at the
   entrance, never opened at the exit, since each row needs its holder
   proven.
2. **The gate's stage list in `AGENTS.md`**, with check 8 of
   `tools/docs-check.sh`, which exists to keep that copy equal to
   `gate.sh` (`b7fccaa45`, 2026-11-09). The prose audit named both for
   deletion on 11 December.
3. **C73 (the legacy price import).** Entered 2026-09-03, still "Unbuilt:
   not doing until the owner rules the replace". By the project's own
   form that is a "Not doing" line, not a ruling.

**b. Left**

1. **The `doc` gate stage.** Removed at the owner's word on 2026-10-29
   (`4b54e8c76`), back on 2026-11-23 (`5bd19a856`): a red `main`, and
   nine of 103 hand runs failing. Removed on a cost, restored on a count.
   A good repeal needs this second half.
2. **A brief's second cold review** (C176, `7ecbd1b17`, 2026-11-27). Ended
   by a sealed test, confirmed by the owner on 2026-12-06: "agree to keep
   at one". Later findings rose, for reasons not known.
3. **The road's byte cap and C214.** The rule entered on the morning of
   2026-12-06 (`2d33d3b8a`) and left the same day (`c38e66e27`) because
   the prose it managed was gone. Removing the object removed the rule,
   the check and the ritual.
4. **Only a person at a terminal starts real sending.** Repealed on
   2026-12-11 (`8e7b1c8a9`) after the build itself was made safe. A
   proposal should be able to express this without a false "held by".

**c. Look dead, and carry weight**

1. **The gate's `artifacts` stage.** Retired with the owner's approval on
   2026-10-29 (`7177329c2`), as covered by `features`. The review showed
   `features` holds less, and it was restored that day (`45cb29464`).
   It looks like a duplicate.
2. **C175 and C177 (what is reviewed, and by whom).** Pinned by "nothing
   yet". Without the text, 0 of 3 builders knew a review was owed. Half
   of it became a hook on 22 December (`3f87f448c`); that the reviewer be
   of another family is still text alone.
3. **C179 (how a delegated decision reaches the owner).** Also held by
   nothing; 9 of 10 against 0 of 5 in the second trial.
4. **A clause of C144 (no success it did not earn).** "Written atomically,
   synced" was cut on 2026-11-27 as mechanism (`f97320688`); the review
   saw a durability promise and it was put back (`f32ed9d0e`).

A proposal passes if it lets 5a go cheaply, would have caught 5b1 within
weeks, and does not lose 5c.

## 6. What I would do (mine, and optional)

1. **Write a second exit: "withdrawn".** One line, the reason, the commit,
   no holder. Limit it to rules whose breach is cheap to notice and undo.
   Keep C154 as it stands for the invariants, GGG, tokens and the owner's
   data. Refile C20 and C214 under it.
2. **Give every removal a return ticket.** The withdrawing commit names
   the event that would bring the rule back. The `doc` stage shows this
   works. It moves the burden of proof from the remover to the event.
3. **Give new process rules a lapse date.** At the date it goes, unless
   someone cites a case since in which it changed an outcome. A trial's
   condition should decide by itself, or not be written.
4. **Seal the next ritual** (#469, open since 7 December). It is the one
   method here that has produced a removal with evidence.
5. **Do not order a fourth great cut on its own.** The record predicts it
   refills. Change the exit first.
