# Progressive disclosure of testing: the first analysis

The lead's answer, saved whole, to the concept the owner raised on
2026-12-18:

> let's say testing starts with a core of e2e or goldens or scripts or
> something. Then, if a problem is encountered in one of those tests,
> it has much less information than a unit test, but, an agent
> dynamically constructs the tests it needs to troubleshoot. My thought
> is that we can save the agent from having to manage 200k lines of
> code, because we can trust the agents to investigate issues, and we
> can design the first layers of testing to provide robust coverage so
> that we can trust it to flag problems, even if those flags do not
> fully specify the problem.

It was written before any part of the workspace had been read against
the idea. The reading that followed (`../reports/disclosure.md`)
changed its verdict: see the note at the foot.

---

**My view: this is worth pursuing, and it is the strongest idea so far.** It attacks both of your complaints at once, most of the first layer already exists here, and its one load-bearing assumption can be measured with a tool we already have.

### What the idea really is

Tests do four jobs: detect that something broke, locate where, record what was intended, and give fast feedback while building. You are proposing to store only detection, and buy location on demand.

The classic "many unit tests, few end-to-end tests" shape exists because location used to cost human hours. If an agent can do it for minutes of compute, the economics behind that shape change.

### What professional practice already knows about it

Several fields already split detection from diagnosis:

- **Medicine:** a cheap, sensitive screening test first, and an expensive diagnostic test only for positives.
- **Operations:** alert on symptoms, then use traces to ask why.
- **Legacy code:** a "golden master" of whole-system output, diffed on every change.
- **Simulation testing** (FoundationDB, TigerBeetle): a simulator plus always-on checks finds the failure, and a seed replays it exactly.

They report three lessons:

- **Determinism:** the detector must be deterministic and replayable, or diagnosis becomes a hunt.
- **Location from the change:** small commits plus bisection often locate a fault without any test saying where.
- **Generated workloads:** hand-written end-to-end examples miss edge cases, so the first layer needs generated workloads with invariant checks, not just examples.

### How it fits agentic development

It fits well:

- **Less to carry:** a thin stored suite is less for an agent to read, edit and get entangled in.
- **Scratch tests while building:** agents can still write fine-grained tests during a change and discard them at commit.

It has three hazards specific to agents:

- **Blessing a regression:** a failing golden gets regenerated and the bug is approved.
- **Confident misdiagnosis:** a weak signal invites a plausible wrong story.
- **Lost intent:** a named unit test says what was deliberate; a diff in a golden does not.

This project is unusually protected against the third. The rulings registry already stores intent separately from tests, so an agent can ask "is this diff a regression or a ruled change?"

### How it fits this project

- **Already the stated rule:** AGENTS.md says tests pin behaviour at boundaries, never mechanisms. Your idea enforces that and trusts agents for the rest.
- **The first layer mostly exists:** the journal checks over every scenario, the pacing simulation, the goldens, the README tour and the seat runs.
- **Evidence on detection:** in this week's mutation run, the coarse simulation alone caught 76 of 107 limiter faults. The 31 it missed were all but three in functions it never calls, a gap you close by widening the simulation rather than by keeping tables.
- **Evidence on diagnosis:** the wiring broke eleven tests and I diagnosed each from the failure alone. The costly one was a hang with no message, so a first-layer failure must carry a trace or a seed, never just "timed out".

### Where it breaks

- **Silent misses.** The first layer only sees what its workloads reach. This is the real risk.
- **Masked faults.** Retries and fallbacks turn a bug into "slower but correct", which a boundary check passes.
- **High-stakes code.** For the five invariants and the irreplaceable annotations you may still want dense, named, stored tests.
- **Regrowth.** If every diagnosis leaves its tests behind, the suite returns.

### What would make it work

- **Generated first layer:** workloads plus invariant checks, with a few goldens; deterministic and fast.
- **Measured sensitivity:** a periodic mutation run checks that the thin layer has not gone blind.
- **Diagnostic tests are scratch:** if the first layer missed a bug, the fix is one row added to it, not a new unit test.
- **No blind re-blessing:** a re-blessed golden must cite the ruling or commit that explains the change.
- **Two tiers:** dense where a mistake is irreversible, thin everywhere else.

### A cheap trial to decide

Pick one mid-sized crate with a clear boundary and do four things:

1. Define its first layer and mutation-score that layer alone.
2. Close the gaps by widening the layer.
3. Delete what sits beneath it.
4. Run a fire drill: plant ten realistic bugs and time an agent diagnosing each from the coarse failure.

Stop if the layer cannot reach roughly the suite's current mutation score at a fraction of the size, or if diagnoses are slow or wrong.

The types report is still running; the two ideas are complementary, since types remove whole classes before any test runs.

---

## What the reading changed

Ten analysts then read the workspace against this idea. Their finding
(`../reports/disclosure.md`) corrects three things said above:

- **"The strongest idea so far" became "a tool for named parts".**
  About an eighth of the test code could go or fold; about half stays.
- **"Most of the first layer already exists" was truer than meant.**
  Most tests already drive a boundary, so there is little beneath to
  delete. What is on offer is folding one-scenario tests into tables.
- **Location was never the expensive job.** Finding a cause is already
  cheap here. The stored tests hold the right answers and the rare
  paths, and an agent cannot supply either after a failure.

The hazards and the rules under "What would make it work" still stand
for the parts where the idea fits.
