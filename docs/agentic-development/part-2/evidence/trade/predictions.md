# Predictions, written before opening any table, transcript or claims file

Written 2026-12-07 after reading only PREAMBLE, EVIDENCE.md, INVESTIGATOR.md,
sharpening/common.md and sharpening/q6.md. Not to be edited afterwards.

## The re-cut question: does the trade pay?

P0. Splitting a sampled step's time from transcripts: I expect agent
wall-clock time in a step to be dominated by waiting on checks (the
gate, a full build and test run) and waiting on the outside review, then
building; reading rules and briefs a modest share (10-20%); writing
closes and records 10-20%. Confidence: moderate (55%). Surprise: if
building (editing product code and tests) is over half of active agent
time, or if reading rules is over a third.

P0b. Owner attention per step: I expect the owner to send few messages
inside most steps after 9 November (many steps run with no owner message
at all, under delegation), and many before. Confidence 65%. Surprise:
if owner messages per step are similar on both sides.

P0c. C++ app pull requests: I expect each to take much less agent and
owner time from start to merge, with little or no record writing, and to
deliver a player-visible change more often per owner hour. Confidence
60%. Surprise: if C++ PRs take comparable owner hours per
player-visible change. Unfairness I expect: the C++ work is maintenance
of a mature app, the Rust work is building a new one.

P0d. What an owner hour buys: I expect in the Rust repo, in the weeks
after part one, well under one thing a player or agent would meet per
owner hour (perhaps 0.1-0.5), and I expect the C++ side to be higher per
hour but on smaller things. Confidence 50%. Surprise: if the Rust side
is higher.

## 6a. Part one held up; advice largely taken

Prediction: holds in part. Its descriptive claims (structure beats
discipline as a pattern; nothing retires unless someone makes it) will
mostly hold as descriptions; its advice will mostly be classed "already
the project's practice" (part one distilled the project's practice) or
"[words withheld]". I expect few or no traces that the project
got anywhere *from* part one. Confidence 70% that under 5 of 47 advice
items have a trace back to part one. Surprise: if 10+ have a trace.

## 6b. The worry was measured in the wrong unit

Prediction: holds in part. Prose per unit product change fell in
November (the sharpening says so); the governance-only commit share
stayed near half because it counts bookkeeping commits. I expect hours
per step not to have fallen much, so cutting words did not speed
things up. Confidence 55%. Surprise: if hours per step clearly fell
with the prose, which would mean the words were a cost.

## 6c. "The agent is the user" did not survive

Prediction: holds. No agent seats at the CLI/MCP since 4 Nov; work
turned to web pages and the desktop window. Confidence 70%. Surprise:
if MCP/CLI work is a large share of product change after 4 November.

## 6d. Playbook contradicted in at least three places

Prediction: holds in part. Budget-as-note and retire-weekly: likely
contradicted. The human-only door: overruled by the owner, which is
not the same as contradicted by evidence. Review round count: the
playbook's "[words withheld]" vs standing three: weak contradiction.
Confidence 60%.

## 6e. Part one was not used

Prediction: holds. I expect near-zero mentions in owner messages and
briefs; maybe a handful in assistant text. Confidence 75%. Surprise: a
brief or a rule change that cites part one.

## 6f. Part one too kind

Prediction: holds in part. "The core held" will survive (the
invariants still stand and tests pin them); "the pace" and "the system
could take criticism" will be weaker. Confidence 50%.

## 6g. Too few falsifiable claims

Prediction: holds. Confidence 80%.

## Item 6 of the brief: reconstructed April-September claims vs sessions

Prediction: sessions.tsv covers only from 10 August and mostly this
workstation, so many April-July claims cannot be checked; of checkable
ones, I expect most to be broadly right in direction and some dates or
sequences to be wrong. Confidence 50%. Surprise: if a major
reconstructed claim (e.g. who drove a change) is reversed.

## Item 5: model vs method

Prediction: cannot tell, mostly. The builder model is the same; I
expect builder text per step to fall less than designer text per brief,
which weakly suggests part of the prose fall is the designer model, but
the rebuild changed the brief format the same week. Confidence that it
stays "cannot tell": 75%.
