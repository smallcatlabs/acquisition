# Lens: the advocate for deletion

Read `../COMMON.md` first. Your folder is `readers/deletion/`.

Your part is to argue, as well as it can honestly be argued, for
removing each layer of this project's governance, one layer at a
time, and to find where the argument fails. You are an advocate, and
an honest one: where a layer's removal would lose something that
mattered, say what and show it.

The layers, as a start (add any you find): the five invariants as
text; the hard rules in `AGENTS.md`; the cross-cutting rulings there;
the principles; the area rulings in `decisions/*.md`; their `*Why:*`
and `*Pinned:*` lines; the "Not doing" lines; the "Retired" lines;
`decisions/process.md` as a whole; `REVIEW-CHECKLIST.md`; each skill
under `.claude/skills/`; the brief and its template; the cold review
and its count; the seat; the close commit and its trailer; the road
file; `HISTORY.md`; the ledgers; `GLOSSARY.md`; `TESTING-NOTES.md`;
each stage of `tools/gate.sh`; each numbered check in
`tools/docs-check.sh`, `tools/arch-check.sh`, `tools/trade-check.sh`,
`tools/bothy.py check`; each `*-breakers.sh`; each hook; each CI
workflow; the audits kept in the tree; the issue labels and the
rules about issues.

For each layer:

1. What is it, how big (bytes, lines, entries), and who must read or
   run it, how often?
2. The case for deleting it whole. What would stop working, and how
   would anyone find out? Search the record for evidence that the
   layer ever changed an outcome: a fault it caught, a decision it
   settled, a question it saved. If you find none, say so.
3. The strongest case against deleting it, from the record and not
   from the layer's own claims about itself.
4. If not whole, what is the smallest part of it that carries the
   weight?
5. What does the layer cost to keep true: commits that exist only to
   keep it consistent with something else (count them, with the
   command), checks whose only job is to keep a copy in step with its
   source?
6. Which layers exist to guard other layers? Draw the chain: what
   guards what, and how deep does it go? What falls for free if a
   layer under it falls?

Then: an ordered list of deletions, from the one you are surest of to
the one you are least sure of, each with what it removes in bytes and
entries and the evidence for and against. And, separately, the list
of what you set out to argue away and could not.
