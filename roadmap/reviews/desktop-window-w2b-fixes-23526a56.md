60ce6503^..23526a56 — the fix-round done-when does not fully hold.

- **P2 — tools/window-bar.py:901, shape 1:** The new scroll attribution reaches a split that permits negative request durations and labels already-completed responses “in flight.” In the committed browser-input measurements, `run-2.jsonl:4`, act 267 reports −1.4 ms asking and 43.2 ms afterward for a 41.8 ms total; seven run-2 acts and one run-3 act have this fault. Keep document attribution distinct from network overlap, partition the act’s interval into nonnegative durations, and pin the response-before-input case before regenerating the affected evidence.

- **P2 — tools/window-bar.py:1250, shape 2:** An unseen intermediate page can still satisfy the reload wait because half a second with an unchanged origin does not establish completion of the latest navigation. For driver-issued reloads, if the first page is unobserved during the quarter-second poll, then becomes drawn while the second reload remains pending for over 500 ms, it is accepted as the second page; the second page’s gap is omitted. Track navigation identity and completion explicitly, collect each page’s gap, and pin this delayed-navigation schedule.

- **Not checked:** Gate, judge and launch execution, machine isolation, and private pristine-store hashes were not verified; this was a read-only review.
- **Nitpicks:** None. The reload schedule is less common, but it undermines the specific evidence this fix must establish.
- **Brief:** Incorporate the subsequent rulings so the measurement contract has one authoritative reading.
- **Plan:** No separate obstacle.
- **Prompt:** No obstacle.
