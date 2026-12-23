# Lens: where the work went (a measurer)

Read `../COMMON.md` first. Your folder is `readers/work/`.

Measure what the project's effort has been spent on, week by week,
since the Rust tree began (2026-08-16), and what a session is made to
read.

Questions:

1. Classify every commit by the paths it touches: product code that
   ships (non-test Rust under the crates), tests and fixtures, tools,
   checks, hooks and CI, the rules and process text (`AGENTS.md`,
   `decisions/`, `roadmap/`, skills, checklist, ledgers, `HISTORY.md`,
   `audits/`), what a user reads (`README.md`, the references). Give
   weekly shares by commits and by lines added and removed. Scripts of
   an earlier look are in `audits/governance-2026-12/data/`; you may
   reuse them after checking them, and say where you differ.
2. Paths cannot say whether a commit changed what a player or an agent
   *can do* with the tool. Draw a random sample of at least 300
   commits, stratified by week, read each, and classify it: changes
   what a user or an agent can do; fixes something a user or GGG would
   meet; changes only tests; changes only tools, checks or CI; changes
   only rules, process or records. Report shares over time with the
   uncertainty of the sample.
3. Do the same for every closed step (`git log --grep='^Step: '`): by
   its close message, what did the step give a player or an agent,
   and what else was it about? Steps per week by class. How long did
   a step take from its first commit to its close, and how many
   commits, over time?
4. What must a session read before it may act, in bytes, at the end of
   each week? Take `AGENTS.md` (and its ancestors) at each date and
   what it then told a session to read first. Give it for three
   sessions: a builder handed a brief to change one file in the
   daemon; a session that orders and closes a step; a session that
   answers a user's question about the tool. Say what you assumed.
5. Sizes over time, weekly or at stated snapshots: lines of production
   Rust, lines of test Rust, number of tests, lines of tools and
   checks, numbered checks inside each `tools/*-check.sh`, breaker
   scripts, gate stages, CI workflows, skills and their bytes, bytes
   of rules text on a reading path, bytes of records (reviews, briefs,
   audits).
6. What each gate stage and each check was added for (its commit's
   message), and whether any was ever removed.
7. The ratio that seems to you the most honest single measure of
   "effort that reached a user" against "effort spent on the means",
   over time, with its weaknesses said.
8. Throughput: capabilities shipped per week (verbs, flags, MCP tools,
   pages; the histories of `CLI-REFERENCE.md` and `MCP-REFERENCE.md`
   give dates) beside commits per week.

Then anything else the series show that you did not expect.
