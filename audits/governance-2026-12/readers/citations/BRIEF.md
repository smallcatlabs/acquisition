# Lens: what uses a rule after it is born (a measurer)

Read `../COMMON.md` first. Your folder is `readers/citations/`.

For every ruling id (C-ids, principles P1.., the five invariants), find
what has named it since its birth, and try to tell a rule that is
working from one that is only carried.

Questions:

1. For each ruling: how many tests cite it, how many code comments,
   how many check or tool lines, how many commit messages by month,
   how many saved reviews (`roadmap/reviews/` through history), how
   many issues, how many briefs. Keep the table as a TSV beside its
   script.
2. Kinds of citation differ. Separate, as well as you can: a citation
   that records a rule *deciding* something (a review finding against
   it, a refusal by a check or test that names it, a commit that
   changed course because of it, a question put to the owner because
   of it) from one that only *mentions* it (a label on a commit, a
   cross-reference, a routine line a procedure requires). Say how you
   told them apart and how sure you are. Which rulings have ever
   decided anything, on the record?
3. Which rulings has nothing named for four weeks, eight weeks, ever?
   For a rule nothing names, how would one tell "dead" from "working
   silently"? Propose a test that could be run on the record alone,
   run it on at least ten rulings, and report what it said and where
   it failed.
4. For each ruling, what actually holds the property today: a type, a
   dependency edge, a check, a test, a hook, a refusal in the product,
   a person's habit, nothing? Read the `*Pinned:*` lines and then
   check a sample against the tree: does the named holder exist and
   does it hold what the ruling says? How many rulings are held only
   by being read?
5. For rulings held by a machine: has the machine ever fired? Look for
   the record of a check, a test or a hook refusing real work (commit
   messages, CI runs via `gh run list`, review texts). Which holders
   have never been seen to fire?
6. Violations: find cases where a ruling was broken and it was found
   later. How was each found, and how long after? Which rulings have
   been broken more than once?
7. The same questions for the rows of `REVIEW-CHECKLIST.md` and the
   steps of the skills under `.claude/skills/`, more briefly.
8. Which few rulings account for most of the deciding citations, and
   which large group for almost none?

Then anything else the tables show that you did not expect.
