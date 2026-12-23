# Lens: what was learned late, and from where

Read `../COMMON.md` first. Your folder is `readers/late/`.

A project has several ways of finding out that something is wrong.
This one has: the compiler and tests; the gate and its checks; cold
reviews of commits; reviews of briefs; "seats" (a blind agent at the
tool); live runs against the real GGG API; audits; reports from
users; and the owner using the tool himself. Read the record for what
each of these found, and above all for what was found late.

One case to start from, and to treat as a case, not as the answer: on
2026-12-22 the owner sat at the desktop window for the first time as
a user would. His words are in the last comments on issues #582 and
#302: the window "seems to work structurally", its text "is probably
only comprehensible to you and me", and on an empty computer, after
signing in, he "wasn't able to figure out if I needed to run a command
line".

Questions:

1. The desktop window: build its whole timeline from the record. When
   was a GUI first ruled on, designed, built; how many steps, commits,
   briefs, reviews, seats and checks touched it before 2026-12-22;
   what each of those loops looked at and said; when a person first
   used it. Was what the owner saw visible to any earlier loop? Had
   any loop said it, and what became of that?
2. Find the other late discoveries: things that mattered, found long
   after they were built, by a loop other than the ones that ran at
   the time. Search fix commits, issues labelled `trigger:user`,
   `trigger:seat`, `trigger:live`, `bug`, the run ledger, audits, the
   owner's quoted words. For each: what it was, when it was built,
   when found, by which loop, and which loops had passed over it.
3. Make the table: for each loop, the kinds of fault it has found, on
   the record, with counts where you can. Which kinds of fault are
   found by only one loop? Which loops overlap almost wholly?
4. How often does each loop run? Count runs per week of each (gate
   runs cannot be counted; reviews, seats, live runs, audits and the
   owner's own sittings can, roughly). Which loops run on every
   change, which on a schedule, which only when someone thinks of it?
5. What is the delay between a capability being called done (its
   step's close) and a human first using it, where the record lets
   you tell? Give every case you can date.
6. Who or what stands in for the user inside the loops that run
   often? What does that stand-in know that a real player does not,
   and the reverse?
7. What in the way the work is ordered, reviewed and closed made the
   late discoveries late? Be specific to cases: point at the rule,
   the done-when, the review prompt or the order of the road that
   let each one wait. And where a late discovery was nobody's fault
   and no process would have found it sooner, say so.
8. What is there, today, that nobody outside the sessions has looked
   at since it was built? List candidates for the next late
   discovery, with why you think so.

Then anything else.
