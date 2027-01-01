# Predictions, written before opening any table, transcript or review file

Written 2026-12-07 after reading only INVESTIGATOR.md, PREAMBLE.md,
EVIDENCE.md, sharpening/common.md and sharpening/q4.md. Not edited
afterwards.

## Definitions fixed now

**A review round**: one saved answer of an outside reviewer on one
commit (a build) or one brief. Round 1 is the first answer on that
build or brief; round n is the n-th.

**A finding**: one item in the answer the reviewer marked with a
priority (P1, P2, P3) or, for brief reviews, its own severity word.

**Churn.** I fix two definitions and keep to them.

- *Churn by audience* (a round): a fix round (the commit(s) that answer
  one review answer) is churn when no finding it answered describes a
  fault that a player, an agent reading the tool's output, the game
  company, or a later builder of this code would ever meet. Faults met
  only by "the record" (a document, a ruling's wording, a close note, a
  review file, a brief) count as churn. A finding that a later builder
  would meet (a misleading test, a check that does not check, a doc
  comment that lies about the code) is NOT churn.
- *Churn by survival* (lines): lines added by a fix round that are
  deleted again within 30 days by a later commit. Measured on files,
  by line content, as far as git can follow them.

A round can be churn by one rule and not the other; I report both.

## Predictions by hypothesis

**4a (first review finds real faults nearly every time; later rounds
find the fix's faults; one brief review suffices).**
Expect: >85% of first build reviews carry at least one P1 or P2.
Later rounds: >60% of their findings near the fix (the table says 168
of 210 already). Expect the brief-second-review claim (18 of 21 met)
to recount about right, give or take a few, because it is the
project's own small sample. Confidence: moderate. Surprise: if fewer
than 70% of first reviews carry a P1/P2.

**4b (later rounds near the fix is built into the method; review does
not converge).**
Expect: in a seeded sample of later-round findings, at least a third
describe behaviour that was already present before the fix the round
reviewed (i.e. the first round could have found it). Expect natural
repeats (second independent first reviews) to overlap the first
review on well under half their findings. I lean to "does not
converge": the reviewer samples from a large pool. Confidence:
moderate. Surprise: if >70% of later-round findings are faults the
fix itself introduced, or if repeat reviews mostly find the same
things.

**4c (much protects the record, not a user).**
Expect in ~100 P1/P2 findings: game company <5%; player data/money
10-20%; player convenience 20-30%; agent reading output 10-20%; later
builder 20-30%; record only 10-20%; nobody <10%. So roughly half a
user or agent would meet. Confidence: low. Surprise: if record-only +
nobody exceeds 40%, or game company exceeds 10%.

**4d (review is where the mass comes from; direction follows the
prompt).**
Expect fix rounds to be net additions in the large majority (>75%)
before 2026-11-25, and a modest rise in net-deletion share after the
prompt change, but not a reversal. Expect tests to dominate what fix
rounds add. Confidence: moderate on the first, low on the second.
Surprise: if fix rounds are net deletions in more than a third of
cases after the change.

**4e (main product is permission not to look; reviewed vs unreviewed
outcomes).**
Expect: no detectable difference in later issues/fixes between
reviewed and unreviewed steps, because the unreviewed are mostly
test/doc-only rounds and the numbers are small. Verdict likely
"cannot tell" on the outcome part. On "[words withheld]": expect
the transcripts to show the owner rarely reads review answers himself
and that sessions answer findings without him. Confidence: low.
Surprise: if reviewed steps show clearly fewer later fixes, or if the
owner regularly reads and acts on findings.

**4f (a different task matters more than outside position).**
Expect the reads that changed direction (stops, reversals, removals)
to be mostly reads given a different charge (attack the design, the
skeptic), split between both families. Confidence: moderate.
Surprise: if most reversals came from ordinary diff reviews.

**4g (severity marks drift).**
Expect: reading every P1 since 11-09 against one fixed definition
(invariant broken, data lost, or wrong answer a user would take as
true), about half hold as P1. Expect the 7 December cluster to be
mostly from one or two big reviews of a new kind of work. Confidence:
low-moderate. Surprise: if more than 80% hold, or fewer than 25%.

**Cost.** Expect a Codex review session to take 5 to 15 minutes, and
a full round (review, fix, re-run gate, save, commit) 30 to 90
minutes of agent time, with the owner rarely present. Surprise: if a
review round regularly takes more than an hour of wall time.

**What would surprise me most overall:** finding that the
reviewer's later rounds converge (repeats find the same things), or
that review findings mostly concern the record.
