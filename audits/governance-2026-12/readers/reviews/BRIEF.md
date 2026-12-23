# Lens: what review bought (a measurer)

Read `../COMMON.md` first. Your folder is `readers/reviews/`.

The project reviews its work with "cold reviews" (an outside model
reads a commit against its brief), briefs' reviews, "seats" (a blind
agent at the tool), audits, and the gate. Saved reviews live under
`roadmap/reviews/` until a step's close deletes them, so most are in
history: `git log --diff-filter=A --name-only -- roadmap/reviews/` and
its ancestors under `spikes/rust-playground/`.

Questions:

1. How many reviews has each step had, over time? Rounds per step by
   week; the distribution; the longest chains and what they were
   about.
2. Draw a sample of at least 40 saved reviews spread across the
   months (say how). For each finding in them, classify what it is
   against: (a) the product's behaviour as a user, an agent or GGG
   would meet it; (b) the code's internal shape with no behaviour at
   stake; (c) a test; (d) the text of a rule, a brief, a comment, a
   document or a commit message; (e) the process. And classify what
   answered it: a code fix, a new test, a new or longer rule or
   comment, a deletion, nothing. Shares over time.
3. Of findings of kind (a), how serious: would it have reached a user
   or GGG, and would the gate or a later loop have caught it anyway?
4. Later rounds against first rounds: what share of a later round's
   findings sit on lines the previous round's fixes wrote?
5. What did a review cost: bytes of review text saved, commits that
   answer it, days added to the step? What did a step with no review
   cost later (faults found after close, by whom)?
6. Faults that escaped: find faults found after a step closed (issues
   labelled `bug`, `trigger:user`, `trigger:seat`, `trigger:live`,
   `trigger:ci`; fix commits naming a closed step). Which loop found
   each, and had a review looked at that code?
7. The rules about reviewing (how many, by whom, when owed): list each
   change with its date and what the change's own text says prompted
   it. After each, did the measured rounds change?
8. The seats (`SEAT-LEDGER.md`, `audits/*/seat*`): what kinds of
   finding did a blind agent at the tool produce that no review of
   code produced, and the reverse?
9. `REVIEW-CHECKLIST.md`: its rows over time, and any sign in saved
   reviews that a row was used.

Then anything else you did not expect.
