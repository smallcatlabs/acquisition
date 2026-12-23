# First read: the lives of the rules

Written 2026-12-22 from git and the issue file alone, before any earlier
look under `audits/` or on another branch was opened. The scripts and
tables are beside this file; `REPORT.md` holds the evidence.

What I believe from the raw record, in the order I would defend it:

1. **Rules have left this project only in reforms, never in the ordinary
   run of work.** 238 rulings were entered (one id twice). 57 ended: 52
   in two days (2026-11-26 and 27), one reversed on its own day, four
   because a new ruling replaced them. No ruling has been retired for
   being held, spent or useless outside those two days, though the way
   to do it has stood since and 149 of the 181 live rulings name a
   holder.
2. **Each reform was regained in about ten days.** The registry files
   fell from 107 KB to 70 KB on 2026-10-20 and passed 107 KB again on
   2026-11-01; they fell from 145 KB to 127 KB on 2026-11-27 and passed
   145 KB on 2026-12-07. They are 175 KB now.
3. **What left the registry did not leave the tree.** The wave took a
   net 20 KB out of the registry and put a net 40 KB into Rust comments
   and 3 KB into tool comments.
4. **The one rule about rules that visibly bound was a byte limit a
   check failed on.** While entries over 800 bytes failed, none was
   over. The week it became a note, 15 were. It is 71 now.
5. **Growth is by amendment as much as by entry.** 280 of 396 ordinary
   amendments made the entry longer.
6. **Most rulings were born in design sessions, not from faults.** The
   owner's word stands behind most of them.
7. **"Not doing" lines leave because the thing was done.** At least
   seven of nine. One stood for six weeks after its thing was built.
8. **The hole in pinning is process.** 17 of the 32 rulings that say
   "nothing yet" are about how the work runs, and those are the ones
   sessions cite most.

What I expect the earlier looks to say and will check: that the census
of 2026-11 measured how many rulings could retire, and that governance
bytes were known to grow back.
