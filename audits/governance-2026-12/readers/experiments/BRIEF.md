# Lens: the project's experiments on itself

Read `../COMMON.md` first. Your folder is `readers/experiments/`.

This project has studied itself many times: audits, ablations, cold
rewrites, a "hindsight" branch that rebuilt part of the design, seats,
a test-cost investigation, a whole review. You read those as an
auditor of evidence. For this lens the `FIRST-READ.md` step is: list
every self-study you can find from `git log` and directory names, with
its date and the question it says it asked, before reading their
conclusions.

Sources: everything under `audits/`; `audits/prose-2026-12/build-2/`
on branch `ablation-track`; `audits/test-cost-2026-12/` on branch
`test-cost`; the tag `hindsight-end` and `audits/hindsight-2026-12/`,
`audits/simpler-daemon-2026-12/`; `roadmap/STATE-*.md`,
`roadmap/LANGUAGE-RETROSPECTIVE-2026-11-09.md`,
`roadmap/TEST-SHAPE.md`; the commits and issues each led to.

Questions:

1. For each self-study: its date, who asked for it (the owner's
   quoted word, or a session), its question, its method, its size
   (bytes written, agents run where recorded), what it measured, and
   what it concluded.
2. For each: was the method able to answer its question? Which
   results are solid, which rest on one run or one reader, and which
   could not have come out otherwise?
3. For each: what was decided from it, what was actually done (the
   commits), and what stands today? Which recommendations were never
   acted on, and is there a record of why?
4. Diagnoses that recur: which findings appear in more than one
   study? For each recurring diagnosis, list every date it was made
   and what was done each time. Why did the earlier remedies not end
   it, on the evidence?
5. What grew back: for each clean-up, measure the thing it cleaned
   (bytes, entries, counts) just before, just after, and 2, 4 and 8
   weeks later.
6. The experiments that tested whether rule text changes what a
   session does (the ablations, the cold rewrites, the reading seats,
   any other): put their results side by side. What do they jointly
   show and not show about what a session needs to be told? What is
   the strongest experiment not yet run?
7. What have these studies never asked? List the questions about the
   project's health that no self-study has put, especially any that
   concern people outside the loop of sessions: players, GGG, a
   contributor.
8. What did the studies themselves cost, beside what they removed or
   improved? Is there a study whose main product was more text?
9. Which single result in all of this would you most want a person
   redesigning the governance to know, and which widely repeated
   belief in these documents is least supported by their own data?

Then anything else.
