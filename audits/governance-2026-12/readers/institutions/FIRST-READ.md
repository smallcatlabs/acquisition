# First read: institutions

Written 2026-12-22 from git, the tree and the issues, before opening
any earlier look under `audits/` or on another branch. Some of what
those looks found I already know at second hand, because commit
messages and issue bodies quote them. The scripts named are beside this file.

1. **No ruling has ever been repealed.** Ids run C1 to C237 with no gap
   (`lifecycle.py`): 181 live, 56 "retired", none gone. Retired means
   moved: every retired line names a file that now carries the rule.
2. **Until 2026-11-26 a ruling could not leave at all.** `7db970149`
   says so: "No entry could be removed: docs-check refuses an id cited
   outside the registry that the registry lacks, and a ruling's own
   holder cites it." For 85 days the statute book had an entrance only,
   and nobody had needed the exit enough to notice.
3. **Exits come in one wave.** 52 of 56 left on two days, 26 and 27
   November. The 158 born after the founding came on 55 different days.
4. **The size is a sawtooth, and the teeth rise.** Entry file and
   registry: 98 KB on 2 September cut to a 17 KB core with area files;
   134 KB on 19 October cut to 84 KB the next day; 165 KB on 24
   November cut to 149 KB on the 27th; 200 KB on 22 December.
   Each cut was smaller than the one before.
5. **What leaves the statute book lands in the machine.** Checks and
   breaker scripts: 18 KB on 30 August, 451 KB on 22 December
   (`bulk.tsv`), with no fall in any week.
6. **The reasons changed kind.** Of today's rulings, a harm that
   happened is the stated reason of 5 of 75 born in September and 11 of
   27 born in December; a preferred shape falls from 35 of 75 to 1 of 27
   (`why_class.py`, my own classing). A constitution became case law.
7. **The rules about the work are the ones nothing holds.** 17 of 20
   live process rulings are pinned by "nothing yet", against 15 of the
   161 others. The law of exit wants a holder, so these have no lawful
   way out but amendment.
8. **Practice has a repeal that the law does not.** Retirement lines
   for tests sometimes read "held by nothing: C190 as amended withdraws
   the property". C154 (the retirement rule) says a worker that cannot
   name a holder keeps the thing.
9. **Trials end in confirmation.** The dated reads I found (one question
   at a time, one review of a brief, the road as numbers, the reading
   rule) all ended "keep". The one cut that came of a trial came of a
   sealed test, where the output was withheld and nobody missed it.

My guess at the root, to be tested: an event writes a rule and no event
unwrites one; and the exit asks for a successor, so obligation is
conserved and only changes its form.
