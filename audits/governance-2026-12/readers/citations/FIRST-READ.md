# First read: citations, from the raw record alone

Written 2026-12-22 before any earlier look under `audits/` or on another branch was opened. Numbers come from the scripts beside this file.

1. There are 237 ids, C1 to C237: 181 live, 56 retired. No id has been dropped without a line.
2. Citation is plentiful and says little. 5,304 (commit, ruling) pairs, 2,635 (brief, ruling), 1,878 (test, ruling). Everything is cited, partly because `docs-check` prints a note naming uncited rulings, sweeps fix it, and the entry rule wants a gloss with each.
3. By hand coding, 96 of 237 have on record made something else move (a finding, a refusal, dropped work); 70 were weighed as a reason or gave way themselves; 71 were only named.
4. The deciding citations pool in process rulings: how many reviews, what a brief holds, what is reviewed, who decides. One product ruling, C53 (output levels), is with them.
5. The rulings decide mostly at the brief, by an outside reviewer, before code. A reviewer cites 87 rulings; 39 of 186 such citations are one rule, that a brief carries commands and not their output (C174).
6. 31 live rulings say `nothing yet`; 21 are process ones. Yet the ones whose occasions leave a trace mostly changed behaviour (C154 0 to 85%, C174 39 to 89%). Unpinned is not the same as dead.
7. In CI, 190 failed gate runs show tests, dependencies and lints failing. Not one shows the docs, architecture, trade or registry check failing as a first cause. The committer check has never failed in 765 runs. Those checks fire locally if anywhere, and I find few commits that say so.
8. The sharpest failure of a rule that is read: on 2026-12-22 fifteen sessions given the same issue all changed the protocol unasked, following C170 as written (#616).

Guess to test: a rule is alive where an occasion for it recurs and someone who did not write the change reads it then.
