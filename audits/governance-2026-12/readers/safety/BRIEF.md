# Lens: what truly protects the project

Read `../COMMON.md` first. Your folder is `readers/safety/`.

The project says its most valuable asset is its standing with GGG
(Grinding Gear Games, whose API it uses under one OAuth
registration): the registration and the rate-limit standing. Other
things could also hurt a user badly: lost local notes (annotations),
a leaked token, a wrong plan applied. Read as a safety engineer would.

Questions:

1. List the ways this project could actually lose GGG's goodwill or
   harm a user irreversibly. Use `docs/design/network-ground-truth.md`,
   `RUN-LEDGER.md`, the invariants, `SURFACES.md`, `SECURITY.md` and
   the record of real incidents and near misses (live runs, halts,
   blocks). For each hazard: how likely, how bad, how reversible.
2. For each hazard, what stands between it and happening today? Trace
   each barrier to what really holds it: a dependency edge, a type, a
   check, a test, a refusal in the product, a procedure a session
   must remember, the owner's hand. Check a sample against the tree:
   does the holder exist and hold what is claimed?
3. Now the reverse: go through every ruling
   (`python3 -I tools/bothy.py list`), every hard rule, every gate
   stage and check, and sort each: stands directly on a hazard of
   question 1; stands on one at a remove; protects the product's
   correctness for a user; protects the work's tidiness or the
   record; protects nothing you can name. Counts and bytes by class.
4. For the rules in the first class: which have ever been tested by
   reality (an incident, a near miss, a live run that would have gone
   wrong, a check that fired)? Which are untested beliefs?
5. Were there incidents or near misses that no rule foresaw? What
   caught them? And rules written after an incident: did the same
   kind of thing happen again?
6. Is safety text placed where the unsafe act happens? Take each
   dangerous act a session could commit (start a daemon against the
   real provider, send off the choke point, write a token, post to a
   surface, push to main) and say what the session meets at that
   moment: a refusal by the machine, a sentence it should have read
   earlier, or nothing.
7. If every word of rule text were deleted tonight and only code,
   tests, checks and hooks stayed, which hazards would become more
   likely, and by how much? Which sentences are the ones that matter?
8. Does the mass of non-safety rules help or hurt the safety rules?
   Look for evidence either way: a safety rule missed or diluted, or
   one that was kept sharp.

Then anything else.
