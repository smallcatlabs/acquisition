# The big picture, as it stood before the interlock was wired

The lead's answer, saved whole, to the owner's question of 2026-12-17:

> can you give your clear, objective assessment of what this
> investigation has found from a bigger-picture perspective. I'd like
> to understand what we are adding and what we are removing, what we
> are gaining, and what we are losing, and what was left untouched that
> might be worth visiting in another session.

It was written before the interlock was wired into the daemon; what
happened to its recommendation is `interlock-outcome.md`. Its line
counts follow the first audit's method and differ from the later
per-crate table (`../reports/disclosure/numbers.md`); neither was
recounted here.

---

**Bottom line:** the investigation's diagnosis is solid and the quick wins are real, but the main bet has so far added more than it removed. The removal it promises has not started, and the largest sources of cost were not touched.

### What the investigation found

- **Building tests is the cost, not running them.** One 56,000-line daemon test unit, a build profile tuned for the full run, and CI spending 15 to 19 of its 20-odd minutes testing its own checks.
- **The design lock has two causes.** In the daemon, tests hold the mechanism (about 55% reach inside). In the frontends, tests hold wording and layout (one refusal sentence is pinned in 9 files).
- **The suite only grows.** There are about 215,000 lines of tests against 125,000 of source, and the retirement rule makes deletion expensive.
- **The mass is not where the risk is.** The five invariants are held by a few thousand lines; the rest holds usefulness, wording and mechanism at the same strength.

### Added and removed so far

| | Added | Removed |
| --- | --- | --- |
| Product code | Interlock, 442 lines, not yet called by the daemon | Nothing; the limiter moved to its own crate unchanged |
| Test code | About 5,100 lines: a model of GGG's limits, a simulation, the exhaustive search, the interlock's tests | About 535 lines: 15 rows of the limiter's tables |
| Process | About 2,000 lines of briefs and reviews, and the 12,000-line audit record | Nothing |
| Build and CI | A faster dev build profile; the checks' self-tests run only when a tool changes, and weekly | The self-tests on every push |

### What we gained

- **A faster loop.** The audit measured the build-profile change at two to five times faster per edit. I have not re-measured since.
- **An independent judge for the limiter.** Before, the limiter's tests replayed through the limiter itself. Now a model written without seeing it judges it.
- **Two real pacing faults surfaced** (#593 and #601), neither fixed yet.
- **A written list of what the interlock does not guarantee** (eight cases), which did not exist for the limiter.

### What we lost or put at risk

- **Net size went up, not down.** The test estate is about 2% larger.
- **A half-way state is the worst state.** Until the daemon calls the interlock and its scenario tests retire, you maintain both the old tests and the new machinery.
- **The new judges rest on the model.** If a ground-truth claim about GGG is wrong, the model and everything judged by it are wrong together. Nothing has replayed real run journals against it.
- **The judges excuse things.** Both reviews found excuses wider than intended. I tightened them, but this is where a fault would hide.
- **The process itself was heavy.** Most of the 40 commits are briefs, reviews and answers. I followed the rules that the audit named as a cause of growth; I did not relieve them.

### Untouched, worth another session

1. **The daemon's 202 usefulness scenarios (about 12,600 lines).** This is the deletion the whole approach exists to allow, and no brief for it exists yet.
2. **The daemon's single 56,000-line test unit** (about 40 s per test edit) and search's test binary. This is the largest remaining edit-loop cost.
3. **The frontends (#596, #597, #598).** The audit called this "mostly deletion", and it is where the wording lock lives.
4. **The rules that make tests only grow (#599, #600, and the retirement rule).** This is arguably the root cause, and it is all your rulings.
5. **Replaying past live-run journals against the model.** It is the cheapest check that the model matches the real GGG.
6. **Search's capture replays and the browser tests**, about 490 of 821 test-seconds.
7. **A re-measurement** of the loop and CI times, to see what the changes actually bought.

My recommendation is to make item 1 the test of the bet: wire the interlock, then try to retire a real block of daemon scenarios. If that deletes thousands of lines, the approach is proven and worth carrying into the frontends; if it does not, stop adding to it.
