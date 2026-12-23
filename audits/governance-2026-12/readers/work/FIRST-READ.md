# First read, before any earlier look was opened

Written 2026-12-22 from git, the tree and the issues file alone, at
22e44c8d4 (5,348 non-merge commits since 2026-08-16).

- Half of all commits (hand-read sample of 323: 55% +-7) change only rules,
  process or records; 23% +-6 add or fix something a user, an agent or GGG
  would meet. The user-facing share has not risen: 26, 20, 31, 17, 15% over
  five periods, each +-9 to 12.
- Seen by step it is the other way round: of 242 closed steps since
  2026-11-09, 133 (55%) gave or fixed something a user or an agent meets.
  The means are inside each user-facing step, not mostly in steps of their
  own: a step that adds a capability has about 13 commits, 5 of them product.
- The command and tool surface stopped growing about 2026-11-08 (56 verbs, 30
  tools, against 57 and 31 now). What came after went into `acq web`'s pages
  and the desktop window, and into fixes.
- Nothing has been released since `v1.0.0-alpha.1`. By the strict meaning of
  "reached a user", everything since 2026-10-22 has reached the owner and
  whoever builds from source.
- The reading before a builder may act was cut hard on 2026-11-09 (128 KB to
  86 KB), again on 11-26 (81 KB), and has grown back to 94 KB. The entry file
  itself never shrank after 2026-10-26: 15 KB to 24 KB.
- Checks are added and seldom removed. The gate lost one stage of its own
  (`fixtures`, one day old); check 13 of arch-check went when a crate edge took
  its place. Whole live drivers did go.
- Test code against product code rose from 0.72 to 1.70 lines a line.

What I expect the earlier looks to hold: a commit split by path, a cut of the
road, a count of rulings. I will compare numbers where they measured the same.
