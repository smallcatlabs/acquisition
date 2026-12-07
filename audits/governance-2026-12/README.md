# The governance investigation of 2026-12-06

The record of one day's look at how this project governs its own text:
what was measured, what the owner and the session concluded, the ideas
left on the table, and what the session chose to do. It is a dated
record and is on no reading path. The step it led to is `process-460`
(`git log --grep='^Step: process-460'`).

## The question

The owner, starting from #459 (the road over its byte cap): "I suspect
the simple budget constraints this project uses have come with a quiet
cost we have not accounted for. One example is that when something
gets trimmed before it gets committed, there's no record of what was
trimmed off."

Later the same day: "we cannot keep everything forever. That will only
lead to monotonically increasing complexity and size." And: "We can't
keep linearly accumulating information in the structure we have now.
Either the structure has to become more progressively discoverable, or
we have to agree to lose informatation or ruling to later discover by
forensic archeology." More structure, he said, "specifically did not
mean more complexity--that's just moving the complexity to a new
dimenstion."

## How it was done

Five Opus agents read the repository in parallel, read-only: the
history of every cap, what the road's trims removed, the growth of
each container of text, the project's earlier self-audits, and a cold
read of comments and prose. Their summary series and the scripts that
made them are in `data/`; the scripts' paths were made relative
afterwards and they were not run again. Numbers below are as measured
on 2026-12-06.

## What was measured

**The caps.**

- Every byte limit the project has set is written to within a few
  bytes. From 2026-11-20 the road's median commit sat 143 bytes under
  its 6,000; 41 of 93 landed within 100 bytes and four at 5,999. Of
  79 briefs since the 8,000-byte line was written, 43 peak between
  7,500 and 8,000.
- Of about 40 removals from the road that were read, about 30 were
  done or stale items, six moved to a named home and about eight
  shortened a standing line. None was found gone with no home. What a
  draft lost before its commit cannot be measured.
- In five of the six commits that say a line was cut to fit, the
  session kept its own new text whole and shortened other sessions'.
- The road carried 11 issues when it was capped and 36 on the day, in
  the same bytes.
- A count cap is not lossless either. The list of 18 cross-cutting
  rulings never moved an entry out: it was raised twice and its
  entries grew by a third. `HISTORY.md`'s rows went from about 170
  bytes to 970.
- The caps did what they were set for. Uncapped, the road grew from
  6 KB to about 60 KB three times in three weeks.
- Letting budgets only warn was tried from 2026-10-26 to 2026-11-09;
  the audit promised then never ran.

**Where the text is.**

- Text someone is expected to read: about 0.45 MB. Reviews, briefs and
  audits: about 9.3 MB, growing near 1 MB a week. Commit messages
  since August: 5.7 MB. Rust and tool code: about 9 MB.
- About half of all commits touch only governance: 43%, 73%, 49%, 58%
  and 52% at five measurements from 2026-10-19 to 2026-12-02.
- Text does move from capped files to uncapped ones (the retirement
  wave of late November wrote 1.9 bytes into code comments for each
  byte it took from the registry), but that flow is small beside the
  reviews and audits.

**Comments.**

- Comment lines per code line in production Rust have been flat, near
  0.33, for twelve weeks, and most carry a reason the code cannot
  show.
- The crust is specific: module docs that hold the body of a retired
  ruling, sentences that gained a clause at each amendment, and the
  check scripts' headers. Of eight comments that state a past fault as
  a present rule, seven repeat a story a commit message and a test
  already hold.
- No ordinary commit was found that made a comment shorter.

**The pattern over time.** "Written to the cap, words lost at the cap"
had been diagnosed seven times since September, and "nothing retires"
seven times. Only two things ever moved bytes: a limit that fails the
gate, and a step whose work was deletion. Principles, rules about
rules and "when next amended" never did. Each clean-up began with the
owner's discomfort, and what one removed from the registry had grown
back nine days later.

## The forces

- Adding is safe and local; removing is risky and global. A writer
  with no memory must write down what it learned, and no writer can
  know which old sentence still matters.
- Review can only add: each finding becomes a rule, a test or a
  clause.
- A byte cap forces a choice of words on the closing writer and names
  nowhere for the overflow to go.
- The owner has been the only removal force.

## What the day's step showed

`process-460` recorded C214 (a close writes the road whole and a
second commit prunes it), pruned the road and set its cap back. It
took three outside reviews and a fourth read by a fresh agent of the
author's family, `roadmap/reviews/process-460-bb1baf12.md`, which is
the part worth reading again. In short: the step met its issues at the
first review; after that the reviews measured the fixes; removing 880
bytes from the road cost about 23 KB of new permanent text and seven
issues; and nothing stops a session from trimming before it commits,
so C214 is a trial, to be counted after ten closes.

A stopping rule came out of it: a step is done when the first review
says the issue is met and every finding of the latest round sits on
lines a fix wrote, none of them serious.

## The owner's two options are one design

Keeping information costs differently by where it is kept:

- in git: nearly nothing;
- in the tree: search noise;
- on a reading path: every session pays;
- in force, as a rule, a test or a ritual: every change pays.

Digging in git is cheap for an agent: the day's history of the
governance was rebuilt from it in about ten minutes. What is expensive
is not knowing there is a question to ask. So live text has one job,
to stop a session at the moment it is about to break something, and
"more discoverable" and "lose it to archaeology" are the same design:
hooks in the structure, information in the record.

Two assumptions were tested the same day and failed:

- "Most rulings are never used." By citation this is false: 152 of
  162 live rulings were named in a commit message in the 30 days
  before, and 139 are cited in code. The two most named are the
  review-count rules. Citation measures ceremony, so "drop what nobody
  cites" would drop nothing.
- "Drop the rulings of quiet areas." No area was quiet: the least
  active had 8 to 10 commits to its code in 14 days.

The sort proposed in their place, three questions for each ruling:

1. Would breaking it be loud: a test, a check or a type fails and says
   what to do? Then its text can go.
2. If silent, is the damage cheap to notice and undo? Then let it go
   and relearn it if it comes back.
3. If silent and costly, could a cold agent predict it from the code?
   If yes it carries no information. If no, it is kept in plain words
   and always loaded: the invariants and the owner's own decisions.

And three shelves in place of a registry read in advance: what is
loaded (one screen), what is met on contact (tests, checks, types,
comments at the code), and what is asked for (git, issues). One habit
replaces many rules: before changing what looks wrong, ask git why it
is there.

## Six ideas

1. **Rebuild, don't maintain.** A live document is never edited. On a
   schedule a cold agent writes it again from the code and the record
   at a set length, and the old one goes to git. Growth here is by
   amendment, and a rewrite cannot stack clauses. What a cold writer
   cannot re-derive falls away. Risk: it drops the one sentence that
   mattered.
2. **A clerk, not a syllabus.** No builder reads the rulebook. One
   reviewing agent holds all of it and reports only what a finished
   change breaks. The reading cost moves from every builder to one
   reader, and which rulings ever fire becomes known. Risk: a
   violation is caught after the work.
3. **Ask, don't store.** The road stops being a file. The order of
   work is a list of issue numbers, and "where are we" is answered
   fresh from the issues and `git log`, in plain words, at the length
   the asker wants. The budget moves from the writer to the reader.
   Risk: a generated answer can be wrong, though its sources stand.
4. **Rulings as design debt.** Each ruling is a mistake the design
   still allows; the count is burned down by changing the code so the
   mistake cannot be made. Risk: slow, and some rules have no design
   fix.
5. **Flashcards.** Before touching an area a session is asked two or
   three scenario questions drawn from its rulings. A rule answered
   correctly from the code alone, many times running, retires itself;
   a miss brings it back. Risk: a tally must be kept.
6. **Jubilee.** On a schedule everything but the invariants and the
   owner's own decisions is forgiven, and a rule returns only when its
   absence causes a real fault. The tests stay. Risk: some faults
   happen twice.

Four tests on the repository's own history were named: hide each
ruling and ask a fresh agent what it would decide; rebuild ten closed
steps with only the invariants, the code and the gate; write the
violating change for a sample of pinned rulings and see whether the
gate refuses; and ask a cold agent why ten retired rulings exist, from
git alone.

## Who owns this

The owner, the same day: "This is your decision because you are
generally the producer and the consumer of this system. The invariants
and my rulings and my managmeent is a smaller force than your contant
energy spent building and troubleshooting. Therefore, you should have
ownership of how this governance works, and you can help me understand
it or guide where were you want understanding and guidance."

C170 (who decides) says so from this day. The session left two things
with him that the grant arguably covers, because they guard the
product and not only its paperwork: the gate's stages, and how many
reviews a thing gets.

## What the session chose

It ran one experiment before choosing, the first idea on one file.

**The experiment.** A cold Opus agent wrote `decisions/process.md`
again without seeing it, from everything else: `AGENTS.md`, the
skills, the hooks, the checks, the brief template and commit messages
(never a patch of the file). Its file and its notes are in `rebuild/`.
It took about six minutes. Held against the original by one reader,
the session:

- All 20 live rulings came back under their ids, and all seven
  retired lines with their holders.
- Of 67 clauses before a *Why:*, 40 came back whole, 10 in part and 17
  not at all. Three of the five "Not doing" lines came back.
- It is 8,841 bytes against 15,694.
- It added three statements the original does not make. Two are about
  whether a fix round and a brief are reviewed, where the original is
  silent and the day's own step had to guess.
- It saw the brief's 8,000-byte line glossed in an audit, found the
  check that says no document but the road has a byte budget, and
  left the line out as contradicted.

So about three quarters of that file is a second copy of what the
skills, the hooks and the record already say, and its own content is
about 17 clauses. Some of those matter: "A choice with two defensible
answers waits for him", "slips rather than ships", "One issue holds
one decision". Its limits: one file, one run, a strong writer, and
commit messages that paraphrase the entries they amended; two partial
headlines leaked from an audit table.

**The choice.**

1. Today's step is pushed as it stands. C214 is a trial: after ten
   closes, count how many took two commits and how many landed within
   100 bytes under the cap in one.
2. Adopted now, as a stance and not as a rule: a fault is answered by
   removal first, and no ruling, skill text or check on governance
   text is added while the steps below run.
3. Next, "ask, don't store" for the road: it becomes an ordered list
   of issue numbers and holds no text of its own. That one change
   removes the cap, its check, its breaker, C214 and the trimming they
   were all about. To be judged after ten closes: did each session
   take the right next item, and did the owner get a plain answer to
   "where are we".
4. Then the same rewrite on one product area's file, where the code
   and not the commit messages must carry the answer. If it also comes
   back three quarters whole, the registry's area files are rebuilt
   and no longer amended, and what a cold writer misses is what each
   keeps.
5. Not taken now: the clerk (it needs replayed steps and builds), the
   flashcards (a tally to keep), the jubilee (until item 4 says how
   much is safe to forget), and design debt as a programme (it stays a
   habit).

Where the session wants the owner: his read of the generated "where
are we" when item 3 lands, and his word before anything touches the
gate's stages or the count of reviews.

## After the choice, the same day

The owner asked that everything along these lines be done before the
roadmap's work goes on. Two things were.

**The road** (item 3 above). `roadmap/README.md` is now a fixed head
and one line per issue that is next, by its number alone: 774 bytes
where 5,818 bytes of prose stood (C180; #470). Seven issues were
opened first so every item had a number. The cap, its check, its
breaker cases, the skill's prune and C214 went with the prose; C214
stood for one day and was used once. `tools/road.py check` refuses
any line that is not the head's or a number's, and does nothing else.

It was built three times. First the tool wrote each issue's title
into the file: the outside review found six faults, five of them the
writer's (`roadmap/reviews/process-470-c38e66e2.md`). The writer was
removed and the tool printed the titles instead: the second review
found three faults, all in the print
(`roadmap/reviews/process-470-fixes-8b28220e.md`). The print was
removed, and the third review faulted the one line that then taught
a command to read an issue; that line went too. Each round was
answered by taking the faulty part out and patching nothing, and each
time the part was a copy of what GitHub holds, or a way to it. It is the day's finding met twice more by the session on its
own work: a view that is kept, or even made, is where the faults are.

**The second rewrite** (item 4 above). A cold Opus agent wrote
`decisions/store.md` again without seeing it; its file and notes are
in `rebuild-store/`. By the same one reader:

- All 15 live rulings came back under their ids, with all eight
  retired lines and the three "Not doing" lines.
- Of 50 clauses before a *Why:*, 34 came back whole, 11 in part and 5
  not at all, in 8,903 bytes against 15,221.
- The writer put its sources at about 45% doc comments in the code,
  30% commit messages, 10% tests, 10% issues and 5% checks. Five
  commit messages quote an entry almost whole, all for rulings of the
  last weeks.
- The reasons did not come back as the rules did. Of 15 *Why:* lines
  about nine say what the original says. Six say something else that
  reads as well: two the writer marked unsure, four it did not. The
  oldest rulings (C28, C30, C55, C108), which no commit message
  quotes, lost the most, and C108 lost its third property, the
  digest, which the code holds and the writer did not find.

**What the two rewrites say together.** A ruling's rule is in the
tree two or three times: the entry, the doc comment under its id, and
often the commit that entered it. Its reason is in the entry alone,
and in the commit message for as long as someone thinks to look. So
the registry is not rebuilt in place of being amended, which item 4
had proposed if the second rewrite came back as whole as the first: a
rebuilt file would carry plausible reasons nobody ruled, and a wrong
reason is worse than a missing rule, since the next ruling is argued
from it. The registry stays as it is. A cold rewrite is an audit to
run when an area is doubted: its misses are the clauses only the
entry holds, and its additions are what the code does that no entry
says.

**What is left as it was, on purpose.** The registry's form, the
count of cross-cutting rulings, `HISTORY.md`, the briefs and the
saved reviews. None is on a builder's reading path but the rulings a
file cites, and the measurements found the cost in what each step
writes, never in what the tree keeps. #468 (comments that retell) and
#469 (the sealed test) wait as steps.

**The reviews, read again after a second step.** About half of all
commits are governance alone, and the rulings named most often in
commit messages are the two that count reviews. The day's first step
took three outside reviews and a fourth read to learn that it was
done at the first, and that read proposed a rule for stopping. The
second step took three as well, and its first two each found real
faults in what had just been built. So the count is not what cost the
first step: its fixes were, each the nearest patch, each a new thing
to fault. C176 already says a round is followed by another only when
it found something that changes what gets built, and the cold-review
skill already says to fix by the one rule beneath several findings.
Nothing is asked of the owner here and no rule is added. What the
session takes from it is how it answers a round: by what can be
removed.

## Where the road lives: a file, a Project, or sub-issues

The owner asked, the day after, whether a GitHub mechanism could now
hold the road. Three were weighed (#478 has the comparison):
sub-issues under one parent, a Project, and milestones. Sub-issues
and a Project both hold an order and show live titles; the file holds
the order in git and under a gate check. What it turned on was who
orders the work, so the owner had the history read.

A read-only agent read his 336 typed messages in the 46 session
transcripts on this machine (2026-10-30 to 2026-12-07), the subjects
of all 492 commits that touched the road, and his 60 ruling issues.
The transcripts are private and stay off the tree; no quote from them
is here. None exists on this machine for the Rust road between
2026-10-19 and 2026-12-02, so that stretch rests on commit messages,
which quote him selectively.

It found 44 times the order or scope of work changed:

| Who started it | Count |
| --- | --- |
| The owner, unprompted | 13 |
| The owner, answering a session's question | 22 |
| His ruling, its prompt not seen | 5 |
| A session alone | 5 |

The routine move at each close, about 270 commits, is beside these.
Of his own steering where the form could be read, 35 events:

| Form | Count |
| --- | --- |
| Pure order, one item before another | 6 |
| Order with a condition, a timing or a reason | 9 |
| Scope: add, strike, park, what a release holds | 11 |
| A whole programme or a change of process | 9 |

- No commit that touched the road is his own hand.
- He reversed no ordering a session made, and overrode one scope
  call.
- Three of his 60 ruling issues are about the order of work (#354,
  #370, #409).
- The placing is mostly a session's, which he approves; his largest
  moves were whole programmes begun in conversation, outside any list.
- Over the weeks his steering moved from single issues toward whole
  programmes, and from order typed in a session toward answers to
  one-question issues.

For a board: some of his rulings are one-line moves of named items,
he has told a session to take the road's first item, and in the C++
repository, which has no road, 14 of 31 sessions open with him naming
an issue. Against: six of 35 acts are what a drag can say, the rest
need words, and a drag lands in no commit, where he has asked that a
cut be on record. He had no board to drag on, so that he never
dragged proves little.

He ruled on 2026-12-07: keep the file. #478 stays open for his read
after about ten closes.
