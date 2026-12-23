# Lens: the lives of the rules (a measurer)

Read `../COMMON.md` first. Your folder is `readers/rules/`.

Build one table of every rule this project has had and what became of
it, from `git log -p` on `decisions/*.md`, `AGENTS.md` (and their
paths before the root swap), `REVIEW-CHECKLIST.md` and the skills. A
rule here is: a ruling with a C-id, a principle, an invariant, a hard
rule, a "Not doing" line, a checklist row. Keep the table as a TSV
beside the script that makes it.

Questions:

1. For each rule: when was it born and in which commit; how many times
   was it amended; how many bytes was it at birth and at its largest;
   is it live, retired, deleted, merged into another, and when.
2. Births and departures a week at a time, for each kind of rule. How
   long does a rule live? What does the population look like over
   time?
3. What kind of event bore each ruling: a review's finding, a fault
   found in a build or a test, a live incident, the owner's word, a
   session's own choice, an audit, something else? Say how you
   classified, classify all or a stated random sample, and check your
   own error on a second sample.
4. What kind of event ended each one that ended, and who started that
   (the owner's word, or a session)? Did departures come singly or in
   waves? After each wave, what did the population and the bytes do in
   the following weeks?
5. When a ruling is "retired", where does its text go? Measure bytes
   leaving the registry beside bytes arriving elsewhere in the same
   commits.
6. How many rulings say "*Pinned:* nothing yet" at each week's end?
   For each ruling that ever said it: what became of it?
7. The "Not doing" lines: how many were born, how many left, and how:
   was the declined thing later done, did its named trigger fire, was
   it simply removed?
8. What did an addition cost and what did a departure cost: commits,
   bytes of patch, words of commit message, reviews spent? Use all
   cases or a stated sample.
9. The rules about rules (how a rule is added, shaped, capped,
   retired): list each with its date. After each one, did the measured
   behaviour change?

Then anything else the table shows that you did not expect.
