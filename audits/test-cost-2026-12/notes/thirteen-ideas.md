# Thirteen ideas, mild to wild

The lead's answer, saved whole, to the owner's request of 2026-12-18:

> I think we may need a radical paradigm shift if we are going to
> lighten the burden of test on this project. [...] can you help me
> brainstorm maybe a dozen ideas that might upend the situation
> radically--from mild to wild.

Which of these have since been explored, and what was found, is the
table in `../ideas.md`, section 3. The numbers here are the ones the
ideas are known by there.

---

Here are thirteen, mild to wild. First the pattern I think they have to attack, because the interlock taught it: adding verification never removes verification. This suite grows from three sources that no test-level technique touches:

- **The process manufactures tests.** Every ruling needs a pin, every finding becomes a named test, and every review adds some.
- **Tests cost an agent nothing to write.** The cost shows up later, in your edit loop.
- **Everything is held to the standard of the GGG invariants.** Help wording is pinned as hard as the rate limiter.

### Mild

1. **Run what a change can reach; run the rest overnight.** A wording change in the CLI should not wait on 400 daemon tests. The full gate becomes a nightly job, and an agent bisects any red. This drops the assumption that the whole gate decides every push. It fixes the loop but not the design lock.

2. **Tests earn their place by measurement.** Plant faults across the whole workspace and delete every test that catches nothing another test misses. A new test is admitted only if it catches something new. This week's run did this for the limiter in an afternoon. The catch: a planted fault is only a proxy for a real one.

3. **A budget.** Each crate gets a cap in lines or seconds, the way cross-cutting rulings are capped at 18. A new test displaces an old one, so growth becomes a trade and not a default.

4. **Scenarios as data, journals re-blessed.** The 202 daemon scenarios are 12,590 lines of hand-written Rust. Each becomes a short script of mock answers plus a recorded send journal. A design change is then one re-record and a diff to read, not 200 edits.

### Medium

5. **Tier by blast radius.** Write the short argument for each of the five invariants and for the irreplaceable annotations: which pieces of code carry the claim. Tests that are evidence in an argument stay strict. Everything else drops to a "fix forward" tier with no permanent pins. This cashes in the guard you already have instead of adding to it.

6. **Stop the factory.** Let a ruling's pin be a type, an assertion in the code, a deletion, or "accepted, unpinned". Let rulings expire unless renewed. Ask reviews what can go, and forbid them adding a test without removing one. The registry holds 179 rulings, each demanding a pin; this week its check blocked a retirement because a ruling named the test.

7. **Boundary-only, enforced by visibility.** AGENTS.md already says tests pin boundaries, never mechanisms, but the tree does not hold to it: eight tests broke on the wiring because they reached through the limiter's lock. Move tests to where they can only see the journal, the protocol and the store API, and delete the rest. Internals become free to change.

8. **Assertions in the code, one whole-daemon simulation.** The daemon already has a clock seam, a transport seam, an in-process mock and journal oracles. Random workloads and faults driven through always-on assertions replace hand-written scenarios. The same oracles can run in production as monitors. The catch: the simulation is itself code to trust.

9. **Type it or prove it once.** Routes are strings split on `@`, which is a class of bugs and tests. Typed routes, a typed job lifecycle, and verbs declared once as a table that generates both CLI and MCP each remove a class. For the small state machines, a model-checking library does what my hand-built 1,200-line search did.

### Wild

10. **Freeze the GGG-facing kernel.** The choke point, transport, ladder and rails become a separately released artifact under a change moratorium. Its tests leave the daily loop entirely, and frontends build against the installed release. Possibly it is its own repository.

11. **Slow and obviously correct.** Lanes, discovery, opening HEADs and estimates exist to go fast near the limit. One send at a time, globally, with a generous margin needs almost none of that, nor the thousands of test lines behind it. Nobody has measured what the cleverness buys on a real refresh.

12. **Keep the rulings, throw away the tests.** An agent verifying a change writes the tests it needs from the rulings and the diff, runs them, and discards them. The permanent suite is a small core, and a weekly sweep regenerates from the whole registry to catch drift. For frontends, a blind agent running the README tour is the acceptance test. This drops the assumption that evidence must be stored.

13. **Cut surface.** Test burden tracks surface area, and this is an alpha with three frontends, a query language, pricing, plans and a window. Ship one frontend to 1.0 and park the others.

### Where I would look first

- **6 and 5 together** are the real shift, because they change what gets verified and why. Everything else works downstream of that.
- **4 or 8** is the direct answer to design lock.
- **12** is the bet most native to how this project is actually built, and cheap to try on one crate.
- **11** deserves one measurement before anyone dismisses it.

None of these is tested; only 2, 6 and 7 have any evidence from this session.
