# First read, from the raw record (before any earlier look under audits/)

Written 2026-12-23 after `extract.py`, `rounds.py`, `counts.py`,
`blame.py`, `sample.py`/`classify.py` and `cost.py`, the review prompts,
the process rulings, and the issues. No audit report opened yet (only
the names of files under `audits/`).

- 877 reviews saved since 2026-10-19 (2.78 MB of text), 195 of briefs
  and 682 of builds, over 384 build artifacts. Builds: 1.78 reviews on
  average, flat to rising (2.24 in the last week). Briefs: 2.67 falling
  to exactly 1 the week after the rule of 2026-11-27. The brief rule
  bit; the build rules did not move the build number.
- Findings are nearly always acted on. Of 87 findings in the sampled
  build reviews 6 were not fixed. So a review's true cost is the code,
  tests and sentences its answers add, more than its own bytes.
- About half of build findings are product behaviour, a quarter are
  about the project's own tools, a sixth are sentences. Of the product
  ones a third would meet an ordinary user.
- Two thirds of later rounds' findings, where a line can be blamed,
  are on lines written since the previous review. The loop feeds
  itself, and it is also catching real mistakes in fixes.
- Findings per review doubled from the week of 2026-12-07 (1.6 to 3.7)
  and the share of clean reviews fell from about a quarter to under a
  tenth. Something about the reviewer or the prompt changed.
- Reviews never run anything. The faults that escaped were found by
  the owner at the screen, by blind seats, by CI on another platform
  and under load, and by simulation: all things that run.
- Almost every step that changes behaviour is reviewed, so the record
  holds no real comparison group.
- "Each reviewed build found a real fault" (C175's reason) is not what
  the files say: 115 build reviews have no finding.

To check next: the reviewer model's changes, the seats, the checklist,
the time before 2026-10-19, and whether the earlier audits agree.
