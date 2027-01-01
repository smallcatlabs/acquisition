# Part one: the rewrite, in nine reports

A series of reports on how Acquisition, a Path of Exile inventory
tool with a twelve-year history, was rewritten from C++ to Rust by one
owner working with AI agents, and what that taught about agentic
software development. Written for an experienced engineer coming from
large organisations, with a frontend focus, who has not worked this
way before.

Read the reader's guide first. The rest can be read in any order.
For one page with a section for each kind of reader, see
[`SUMMARY.md`](SUMMARY.md) for part one and
[`../part-2/SUMMARY.md`](../part-2/SUMMARY.md) for part two.

The case study has two parts. The nine reports below are **part
one**, written on 27 October 2026 and frozen since. Two changes were
made to them on 7 December 2026. A reader's name was replaced by a
description throughout, and this branch's history was rewritten to
match. And the files were moved into this folder, `part-1/`, so that
the two parts sit side by side; no sentence of a report changed in
the move. **Part two**, in [`../part-2/`](../part-2/README.md), covers
the six weeks that followed. It asks seven questions about them, tests
part one's claims and advice against what happened, and says where
part one was too kind.

| # | Report | Question it answers | Status |
| --- | --- | --- | --- |
| 1 | `01-readers-guide.md` | What is this series, what is its thesis, what do the words mean? | first pass |
| 2 | `02-the-project.md` | What is Acquisition, what constraint governs it, how is it built? | first pass |
| 3 | `03-history.md` | What happened, in what order, with what evidence? | first pass |
| 4 | `04-turning-points.md` | Which decisions changed the course, and why? | first pass |
| 5 | `05-operating-model.md` | How do the owner and the agents actually work together, and how did that evolve? | first pass |
| 6 | `06-concepts.md` | Which ideas are new here, and which old ideas changed shape? | first pass |
| 7 | `07-retrospective.md` | What worked, what it cost, what the owner would do differently? | first pass, with the owner's first-generation interview answers |
| 8 | `08-playbook.md` | What would an engineer do on Monday to work this way? | first pass |
| 9 | `09-primary-sources.md` | What do the real documents look like, annotated? | first pass |

`METHOD.md` says how this series was produced, which is itself part
of the subject. `INTERVIEW.md` holds the questions only the owner can
answer; his answers feed the retrospective.
