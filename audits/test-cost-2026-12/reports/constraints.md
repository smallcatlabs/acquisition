# Constraint ledger: the rules the project set itself, what each costs and what each has earned

Read-only. Tree at `origin/main` `cc7541aba` (2026-12-16). No cargo was run. Sources: git log and diffs; the
GitHub REST API (issues by label, the 800-run Actions list in `hist/runs.tsv`, and the failing job and step of
every failed run since 12-03, in `constraints/failed_steps.txt`); the project's own audits; and the four earlier arm
reports (`report-history.md`, `report-anatomy-daemon.md`, `report-anatomy-frontends.md`, `report-research.md`),
whose numbers I reuse and cite rather than re-measure. Scratch outputs are in
`/tmp/claude-0/s/785317677639/scratchpad/constraints/`.

**A caveat that applies to every "earned" column.** A check that catches a slip *before a commit* leaves no
trace. The gate's per-stage verdict log (`runs/gate/verdicts.tsv`) is gitignored and is not in this clone. So
"no recorded catch" means none was recorded in a commit, an issue, a CI run or an audit. It does not mean the
check never fired. The owner's machine holds `verdicts.tsv`. It would turn several of my "unknown" entries into
counts, and it is the first thing to read before acting on the gate rows below.

---

## Part 1. What stage the project is at

| Signal | Evidence | Reading |
|---|---|---|
| Version and releases | One release, `v1.0.0-alpha.1` (2026-10-22, prerelease), 41 downloads across all assets (REST). Cargo version is still `1.0.0-alpha.1` eight weeks later. | Pre-beta. |
| Users besides the owner | All 81 `trigger:user` issues are authored by `gerwaric` (the owner). The REST issue list has no issue from anyone other than him and Dependabot. The meta audit found "no report of the Rust tool in use by anyone but the owner" (`audits/meta-2026-11/README.md`). | **One user.** Every "user" signal is the owner or a seat, which is an agent sitting at the tool. |
| Who builds | Agents. 5,098 commits in four months, about 1,100 a week in December. | Agent throughput is the scarce resource the gate spends. |
| How much the design is still moving (last 6 weeks) | The lanes programme replaced four stop mechanisms with one ladder (`4476d7509`, 12-09). A new corpus storage layout came in (C229, "a million items within 1 GB"). The hindsight programme moved to derive-once and ordered, budgeted plans. Three whole-architecture investigations ran and were not built: "simpler daemon", "store as the door" (porting the daemon to Faber) and "no daemon" (`poc/nolimit`). A new frontend (the desktop window) displaced `acq web` as the GUI direction (C191). Concepts grew through review rounds and were cut: the main account, the job with eight endings, the route closed for good, the form's tick boxes. About 61 ruling retirements are mentioned in commit bodies since 11-04. Rulings are added at ~10 a week (C208 → C234 in 18 days). | **The core architecture is still being reconsidered.** That includes the daemon's existence, the storage layout and the GUI. |
| Open questions | 113 open issues. Only 1 open `trigger:ruling` out of 104 ever filed, because the owner answers fast. The road holds 20 items. | Few open *owner* questions. Many open design directions. |
| What is already settled | The five invariants (all about GGG and tokens). The GGG ground-truth claims (N1–N5x). The OAuth registration and UA. On-disk files the owner's real store already holds (facts file, annotations file, closures file, keyring entries). | These are the contracts. |

**Verdict.** This is an **exploratory alpha with one user and one irreplaceable external relationship**. The
product's shape (storage, search answer, GUI, even whether there is a daemon) is still being discovered. The
GGG-facing safety properties and the owner's on-disk intent are the only things that are both settled and
costly to break. The verification apparatus is shaped as if everything were a settled contract: wording, page
markup, the `basis` banner, log sentences, test names, and the governance text itself are all pinned at the
same strength as invariant 3.

### Risk map

Score = cost of a regression × likelihood × how hard it is to notice otherwise. Weights are my judgement,
grounded in the evidence cited.

| Area | Cost if it regresses | Likelihood now | Noticed otherwise? | Weight | Paradigm that fits |
|---|---|---|---|---|---|
| GGG traffic: choke point, pacing, ladder, CF block, 401/refresh (inv. 1–3) | **Severe**: the registration is the project's main asset (AGENTS.md). | Medium-high: lanes rewrote it in December, and simpler-daemon and no-daemon are still on the table. | **No**: silent until GGG reacts. | **Maximum** | Sans-IO kernel; reference model plus model-based property tests and seeded DST over the existing door; mutation testing; replay of recorded live journals; live runs under rails. Hand-written mechanism tests are **not** this list. |
| UA continuity (inv. 4), tokens never in plaintext (inv. 5) | Severe | Low: small, stable code. | No | High, but small | Types (`Secret` without Serialize; a `Prepared` built only one way), the dependency edge, and one test each. Already pinned 4× (UA); trim to 2. |
| The owner's intent file and facts history (C35, migrations) | High: irreplaceable local state. | Low-medium: C229 and facts v11 show the schema still moving. | Partly: a load fails loudly, a silent drop does not. | High | Migration tests over **committed old files**, round-trip properties, backups. Keep. |
| Daemon↔frontend wire protocol | Medium | Medium | **Yes, loudly**: every frontend in the repo fails to talk. | Medium | The 40 JSON wire goldens (already good) and the exhaustive match. The contract-revision digest is more than this needs. |
| Search semantics (three-valued counts, what is matched or undecided) | Medium: a wrong count misleads a buyer or seller. | High: most active code. | **No**: a plausible wrong number. | High | Metamorphic and property tests (they found 4 real bugs in CI, §3), the trade oracle, and corpus tables. Hand-written JSON-path walls should become snapshots. |
| Plans are binding, and the request budget (C38) | High: it protects GGG volume. | Low-medium | Partly | Medium-high | Envelope tests (keep), plus a property "apply ⊆ plan". |
| Answer wording, help text, refusal sentences | Low | Very high: wording is the session's to change at will (C170). | **Yes**: a person reads it. | **Low** | One golden per surface, regenerated freely, with `# holds` facts only for facts. No literals anywhere else. |
| `acq web` pages (C191: bootstrap surface) | Low | High: 154 commits in a month. | Yes | **Low** | A few smoke tests and a text-projection snapshot. Not 11k test lines and 860 KB of HTML. |
| Desktop window | Low-medium: the GUI direction, but exploratory. | High | Yes: the owner sits at it. | Low-medium | Snapshots of the window crate's documents, ~8 browser interaction smokes, seats. |
| Pricing numbers | Medium | Medium | Partly | Medium | Snapshots plus a few properties. |
| Windows and macOS builds | Medium: released targets. | Medium (#136, #260) | No, on a Linux machine | Medium | CI-only platform gates (as now) and weekly keyring. |
| Governance text (registry, road, briefs) | **None to the product** | n/a | n/a | **Minimal** | Gate checks only where a broken reference misleads a session. No breaker runs per product push. |
| Agent-process slips (blind regeneration, tests that cannot fail, unattributed commits) | Medium: they erode the above. | Medium | Sometimes | Medium | A few structural guards and mutation testing on the kernels. Cheaper than rule text (§4). |

---

## Part 2. The ledger

Each row gives: **What** (and who imposes it) · **Assumption / origin** · **Cost** · **Earned** (product bug /
own rot / agent slip) · **Still holds?** · **Cheapest alternative** · **Verdict (confidence)**.

### A. Architectural edges as they bear on testing

**A1. C1: no package links the daemon; frontends are bin-only, so tests spawn `acqd`, `acq` and `acq-mcp`.**
- *Assumption:* invariant 1 becomes structural when only one artifact can send (C1, C2). The frontends being
  bin-only is not ruled anywhere I could find. It is a default the crates were born with (`acquisition-cli` has
  no `lib.rs`).
- *Cost:* ~950 `acq` launches per CLI run, ~85 `acq-mcp` spawns, 49 real `acqd` spawns plus logins in
  `verbs/tests/daemon.rs`, and 19 in `client/contract.rs` (frontends report §1.1). A build-order rule ("build
  before anything that starts a daemon"), two gate stages to police it (`artifacts`, `features`) and the
  contract digest all follow from tests needing *the* built binaries. The ~3.2k-line shared harness is compiled
  into four crates by `#[path]`, because a test-support crate "would be a new dependency edge, none ruled"
  (frontends §6).
- *Earned:* the production edge earns a great deal. Invariant 1 holds by construction, and arch-check 5/15 keep
  reqwest in one crate. Process tests have found real process-level faults: #136 (Windows stop left the
  endpoint) and #6 (a job verb spawns a daemon that refuses). But those come from a handful of process tests.
  The other ~900 launches buy nothing a library call would not.
- *Still holds?* For production, yes. For **tests**, no. A `[dev-dependencies]` edge to the daemon's library
  surface, or a protocol server over an in-memory stream, keeps the production graph the same. arch-check 5 can
  allow a dev-only edge to name it.
- *Alternative:* (1) a `lib.rs` for `acq` and `acq-mcp` with injected IO; (2) a `Client<S: AsyncRead+AsyncWrite>`
  and an in-memory daemon reached through the protocol (a dev-dependency); (3) a ruled dev-only
  `acquisition-testkit`; (4) keep ≤20 process smoke tests per frontend.
- *Verdict:* **keep the production edge; relax it for tests** (dev-dependency allowed, frontends get a lib).
  High confidence: it is the largest runtime lever, and it removes the reason for A2's build-order apparatus.

**A2. C84 and its guards: the test build's feature graph equals the plain build's; the `features`, `artifacts`
and `tree` stages; the build-order rule; the contract-revision digest (a build script hashes the source of
store, search, plan and protocol).**
- *Origin:* #88 (proptest unified a different feature set, so a test run rewrote `acq-mcp` and never wrote
  `acqd`, and a daemon was then spawned from a stale artifact) and #116 (a respawned daemon judged another
  contract was left running for the hour). `artifacts` was retired, then reinstated the same day after a review
  (`7177329c2` → `45cb29464`, 10-29). Both are incidents of **the test estate's dependence on built binaries**,
  not user incidents.
- *Cost:* the gate stages are cheap at run time (seconds). The digest is not. Every comment edit in store, plan
  or protocol recompiles every crate above them. It is why store and plan tests had to move to `unit/` (t4), and
  search's 24 inline test modules still move the search build name (frontends §2). Feature pins sit in two
  crates' manifests. 32 gate-breaker cases exist. The rule is stated in AGENTS.md, two skills and the brief
  template.
- *Earned:* `features` and `artifacts` catches: no recorded catch found after creation (`verdicts.tsv`
  unavailable). The digest prevents a frontend from talking to a daemon of another contract. For one user
  building from the tree, that is a real but loud failure.
- *Still holds?* Partly. If A1 is done, tests no longer need the built `acqd`, and the stale-artifact class
  shrinks to the few smoke tests. A source hash is stronger than the need. An explicit `PROTOCOL_VERSION`
  integer that the protocol goldens force to be bumped would do.
- *Alternative:* after A1, retire `artifacts` (held by `features` plus the smoke tests building first). Replace
  the source digest with a protocol version plus the wire goldens. Keep `tree` (cheap, catches stray writes).
- *Verdict:* **replace the digest; move `features` to CI-only; retire `artifacts` after A1; keep `tree`.**
  Medium confidence, because `verdicts.tsv` may show catches I cannot see.

**A3. The daemon's tests live inside `src/` (`#[cfg(test)] #[path]`), and the door is the boundary by census,
not by visibility.**
- *Origin:* t5 (#141) put the scenarios through a "five-call door" but kept them in-crate. The census
  (`tools/daemon-tests-census.py`, 326 lines) reports which tests cross which boundary.
- *Cost:* 35.8k test lines compile inside the daemon's test target, so any test edit rebuilds ~56k lines. There
  are 66 `#[cfg(test)]` items in production modules, a parallel test-only choke-point API (89 call sites), and
  `assert_paced` judges production by production (daemon §6). The deletion hotspot (10 of the top 15
  rewritten files) is this estate. It was already rewritten once (t5: 18,460 test lines for 310 src) and again
  in lanes-1 (6.5k).
- *Earned:* the door's teardown oracles are the best idea in the suite (journal == wire, never over the limit).
  128 tests the census itself calls "component tests that die with a rewrite" earn little against a redesign.
- *Alternative:* a sans-IO kernel crate (limiter, ladder state with effects, `Life`, rails verdict); a reference
  model; scenarios as an integration test over a small `pub` surface; then retire the census.
- *Verdict:* **replace** (the census and the in-crate placement). High confidence.

### B. Test organisation rules

**B1. C122: one integration-test binary per crate; nextest, a process per test, never retried; a behaviour
pinned once at the lowest crate; one harness and one isolation list.**
- *Origin:* "one wording was three edits in three crates, and 72 binaries linked the same crates" (C122 Why).
- *Cost:* search's test crate is ~45k lines and CLI's ~29k code lines, so editing one test rebuilds all of it
  (frontends §2: "the trade-off has swung from link-bound to rebuild-bound"). `retries = 0` turns every flake
  into a red push, a `trigger:ci` issue and often a step. About 15 of the 37 `trigger:ci` issues are flakes or
  harness races (#573, #558, #446, #417, #363, #359, #332, #328, #312, #308, #262, #175, #149, #144, #131).
- *Earned:* consolidation cut link time (real; t4 measured 247 s → 61 s for a store touch, partly from this).
  "Never retried" exposed real harness races (#363), and once a real product gap: #558, a desktop page dead and
  silent when a script fails. "Pinned once at the lowest crate" is right, and it is broken in practice: one
  search answer is pinned five times (frontends §3.4).
- *Alternative:* split each giant test crate into 3–5 area binaries. Set nextest `retries = 1` locally, with
  flaky passes reported, and file an issue on the *report*, not on a red push. Keep `retries = 0` in a nightly
  job.
- *Verdict:* **keep the principle; relax the one-binary rule for search and cli and the zero-retry rule in the
  inner loop.** Medium-high confidence.

**B2. Random-seed property tests in the gate (`ACQ_CASES=full` in CI, a fresh seed every run).**
- *Cost:* the gate is nondeterministic. #179 went red "on a commit that touched only roadmap text", and #158
  was red on a commit that touched no trade code.
- *Earned:* **the best-earning tests in the repository.** Four of the six real product faults among CI issues
  came from them: #292 (invariant 7, a rewrite inside `line(...)`), #273 (a field compared by its spelling),
  #179 (a sum term moved), and #158/#150 (an inverted site range). Example tests rarely fail in CI, because
  agents run them before pushing.
- *Alternative:* keep them, but split the two jobs. A **fixed seed** in the push gate (deterministic). **Fresh
  seeds** in a nightly or continuous "explore" job that files an issue with the seed and never blocks a push.
- *Verdict:* **keep, move the exploration out of the blocking path.** High confidence.

**B3. C153: a finding joins an existing surface (row, golden, test) before it becomes a file; one golden per
wording.** C182: a fault becomes structure (type, edge, check, refusal) before a rule.
- *Origin:* "findings pinned as files of their own grew a ledger of incidents" (TEST-SHAPE §2.1). This was the
  stopping rule TEST-SHAPE asked for.
- *Cost:* it stopped new *files* but not growth. +80–170 tests a week since mid-November against −5–60, and a
  marginal test:src ratio of 2.18 over the last three weeks (history §1). In practice it means **every finding
  must leave a test, a row or a check behind**: no finding is allowed to leave *nothing*. C182 explicitly
  sends faults to "a check", which feeds the breaker chain (Part 5).
- *Earned:* it does consolidate. The 758 retirement lines mostly move tests into tables. "One golden per
  wording" is right, but it is not held: a one-sentence change still touches 8–10 test files (frontends §3.2).
- *Still holds?* The "join a surface" half, yes. The implied "every finding gets a pin" does not fit an
  exploratory alpha. A wording finding, a page-layout finding or a finding in a concept later deleted needs no
  durable pin (9 of 30 sampled review findings were in the method's own tools or rigs, and 6 more in concepts
  later cut; meta step-anatomy).
- *Alternative:* add the missing exit. A finding may be fixed with **no pin** when it is in a low-weight area of
  the risk map, or when a snapshot regeneration already shows it. Pins are required only in high-weight areas.
  Pair this with a per-area test budget (a cap on test lines per crate in docs-check), which forces
  consolidation.
- *Verdict:* **relax** (pins by risk weight; add a budget). Medium-high confidence.

**B4. C154: a test or check is retired only by a commit naming its holder (`retired X; held by Y`); "a worker
that cannot name Y keeps X".**
- *Origin:* "P6 (retire what is proven) had no procedure, so nothing was retired." Its second purpose, never
  stated but evident, is **agent control**: an agent may not delete a test to make the gate pass.
- *Cost:* the procedure is asymmetric. Adding needs nothing, and removing needs a successor, a commit line and
  edits to any ruling or doc that names the test. 842 commit-body lines carry it. Since C154: 67 test files
  added, 3 deleted; goldens 47 added, 5 deleted (history §5). The whole-review's verdict: "deletion alone will
  never shrink this."
- *Earned:* it blocks silent deletion of a guarding test. No recorded case of an agent deleting a test to pass
  was found *before* C154 either, so the counterfactual is unknown. It did make retirement possible where none
  happened before.
- *Alternative:* keep the rule for the **high-weight areas** (the invariants, on-disk formats, the search's
  properties). Elsewhere allow `retired X; accepted: <reason>` on the session's judgement, reviewed by the
  existing cold review. Add an evidence path: `cargo mutants --in-diff`, or a kill matrix, as "held by the
  mutants run".
- *Verdict:* **relax outside the high-weight areas.** Medium confidence: this is the main agent-control lever,
  so the relaxation should be watched.

**B5. Test names carry ruling ids; *Pinned:* clauses and AGENTS.md name test functions; bothy rule 7 and
docs-check's stale-identifier scan enforce the names.**
- *Origin:* "structure over discipline". A ruling whose test is gone should fail loudly.
- *Cost:* 695 of 2,117 test names start with a C-id. 149 of 182 entries name a holder. 1,070 test names are
  cited outside their code, 168 of them in live checked documents (history §5). Renaming, merging or moving a
  test to another file (bothy rule 7 limits a pin to three files) is therefore a registry edit, and a registry
  edit is a governance change. Two of invariant 3's named pins are not even functions; they are wire-table row
  names (daemon §6.6).
- *Earned:* it catches an orphaned pin, which is an *own-rot* class. No recorded case found where the name check
  surfaced a lost *product* property.
- *Alternative:* pin to a **surface**, not a function. For example, "the limiter's property suite
  `ratelimit/model`", "the wire-table rows", "the timeline goldens under `scenarios/`". Then let rule 7 check
  only that the surface path exists. The five invariants keep named tests, because those are few and stable.
- *Verdict:* **replace** (surface-level pins everywhere but the invariants). High confidence.

### C. The gate and CI

**C1. "The gate decides": the full 14-stage gate is green on the step's tree before its last commit, and CI is
the same again, on every push (C171; AGENTS.md "Quality gate").**
- *Origin:* C171 pushes straight to `main` on a local green, so the local gate is the only pre-merge check.
  Every CI-only check is then a hole after the fact. That is exactly why `doc` came **back** into the local
  gate (C196, 11-23) after t2 had moved it to CI (10-29).
- *Cost:* the local gate's median is 65 s and p90 110 s (late Nov, 228 runs). After one store touch it was
  247 s before t4 and ~61 s after. Agents spent 36.6 h of wall time in `cargo nextest` over six weeks (meta
  audit). CI is 20–22 min, and half of all pushes are cancelled before a verdict (133 of 285 Linux runs).
- *Earned:* the gate as a whole is the backstop the agents depend on. "The gate" is on the meta audit's list of
  what earns its keep. Pre-push catches are invisible, as noted at the top.
- *Still holds?* "Push on local green straight to main" is the assumption that makes every check pay *locally*.
  It is a choice, not a necessity.
- *Alternative:* a **tiered gate**. Inner loop: `cargo check` plus the changed crates' tests (`nextest
  rdeps(changed)`), seconds to a minute. Pre-push: tests, clippy, fmt and the governance checks (no `doc`, no
  `winclippy` unless `cfg(windows)` code changed). Post-push or merge queue: `doc`, `features`, platform gates,
  breakers (path-filtered), fresh-seed properties. Fixing forward on a red `main` is acceptable at alpha with
  one user. A merge queue or a `next` branch would restore "nothing reaches main red" without the local cost.
- *Verdict:* **keep the gate, move its outer stages out of the inner loop.** High confidence on direction; the
  owner rules on gate stages (C170).

**C2. The breaker suites (tests of the checks) run on every push in CI: arch 206 cases, docs 63, gate 32,
hooks 14, trade 9, plus bothy, preflight and mutants-compare.**
- *Origin:* a check that silently passes is worse than none, so each check change adds a breaker case (the
  owner's rule of 10-29). t3 (#139), "the breakers as positive controls", was **closed undone** on 10-30
  because the breakers job "adds no wall time": it ran beside the gate and ended first (5 min 55 s vs 7 min
  50 s).
- *Cost:* **that premise has reversed.** The breakers job is now the CI critical path: 1,147–1,552 s, with
  arch-check-breakers alone at 914–1,134 s, against 276–657 s for the gate job (history §6). arch-check changed
  in 23 of 1,860 commits in the last month (1.2%), yet its 206 cases run on every push. Breaker cases are
  anchored on product lines (e.g. `choke.rs:21`), so **product changes break the breakers**.
- *Earned (all recorded breaker-job failures):* every one is **own rot**. 48369784076 / `8feb12780` was three
  arch cases anchored on lines the ladder moved. 49012862937 and 49026391136 / `170845039` was the
  mutants-compare suite dying on an empty exclusion list. #403 was a choke-point breaker's anchor (`5fe10558a`).
  `fb85d749c` and `c5efd6fee` were dependency-guard breakers that predated an edge. TEST-SHAPE: "never red
  except for its own rot". One genuine positive: during *development* of a check, its breakers catch a check
  that passes vacuously (`91d6a017d`, 09-11, "which the first code scheme read as absence and the breakers
  caught"). That earning comes when the check's author runs them, not on unrelated pushes.
- *Alternative:* (1) **path-filter** the breakers job to pushes that touch `tools/`, `.githooks/`,
  `.cargo/mutants.toml` or `.github/`, plus a weekly run to catch anchor rot. That cuts ~93% of runs (7% of commits touch those paths) with no
  loss of the development-time earning. (2) TEST-SHAPE's positive control inside each check (each check must
  find one known instance), which runs in the gate in milliseconds. (3) Anchor breaker edits on patterns, not
  line numbers.
- *Verdict:* **move out of the per-push path (path filter plus weekly) now.** Very high confidence: cost is
  15–19 min CI wall on every push, and earnings on unrelated pushes are zero across the record.

**C3. The `doc` stage in the full local gate (C196, retired into gate.sh).**
- *Cost:* 0–48 s (gate-four-rulings), 79 s after a store edit (TEST-SHAPE), serial.
- *Earned:* broken intra-doc links. One recorded ("The doc stage refused a public method's doc linking the
  crate-private"). The docs are not published (no crates.io), so the product earning is nil and the reader
  earning is small.
- *Alternative:* CI's `doc` job (it already exists), plus `--only doc` when a session touched doc comments of
  `pub` items. It came back to the local gate only because of C1's push-on-local-green.
- *Verdict:* **move to CI-only** once C1's tiering lands. Medium confidence: the owner ruled it in, on 204 runs
  of record.

**C4. `winclippy` (local), the Windows gate (CI), the weekly keyring-macos run.**
- *Cost:* winclippy is 2 s warm and 42 s cold, in its own target dir. The Windows gate takes 17–18 min of CI,
  runs in parallel, and has been flaky (#573, #558, #446, #332, #328, #149).
- *Earned:* the Windows gate found real Windows-only faults: #136 (stop returned with the endpoint present) and
  #260 (PowerShell quoting of minted ids, partly a test-placeholder fault). The keyring test caught nothing
  recorded, but it is the only exercise of a real OS keyring (invariant 5). winclippy: no recorded catch found.
- *Verdict:* **keep the Windows gate and keyring-macos; winclippy is cheap, so keep it but only when
  `cfg(windows)` code changed.** Medium confidence.

**C5. cargo-deny in CI.**
- *Earned:* TEST-SHAPE calls it "the only CI check that has caught a real fault". It turned Linux red 10 times
  in this window: advisories and yanked crates (#510 serde, #306 url). That is real supply-chain signal, but it
  is triggered by the world, not by the commit. #383: half of Linux's failures on `main` were advisories.
- *Alternative:* keep `bans/licenses/sources` blocking; run `advisories` as a scheduled job that files an
  issue.
- *Verdict:* **keep, split advisories out of the push gate.** High confidence.

**C6. Mutation testing (weekly, 8 files of the invariant kernels), line-anchored exclusions, arch-check 16
(C200), mutants-compare and its breakers.**
- *Origin:* "tests that cannot fail" (TESTING-NOTES). Line anchors drift, so check 16 exists (`5218a364c`).
- *Cost:* hours a week (6 shards). Check 16 trips on any edit above an excluded line in the limiter. A breaker
  suite and a comparison tool (307 lines) come with it. 27% of viable mutants time out and count as caught
  (#391).
- *Earned:* **real.** It found weak spots in the invariant tests repeatedly: 46 missed on the first run;
  7 (#320); 22 after lanes-1 (#571); 48 moved to timeout after t5 (#151). Each was closed by strengthening
  tests. Recorded product bugs found: none (it finds test gaps, by design).
- *Alternative:* keep the run. Replace line anchors with function-level `exclude_re` and drop check 16 and its
  breaker. Read the output as a **kill matrix**, which the whole-review proposed and nobody did, so daemon
  tests that no mutant needs can be retired with evidence. Treat a timeout as its own class.
- *Verdict:* **keep the run; replace the anchoring apparatus.** High confidence.

### D. Goldens and wording

**D1. Whole-HTML page goldens for `acq web`, and ~11k test lines for a surface ruled secondary (C191).**
- *Cost:* 860 KB of the 1.16 MB of goldens. `search_pages.txt` alone is 313 KB, with 73 commits since the swap.
  There are 464 raw-markup `# holds` facts and 27 browser tests. A `web/` change touches a median of 10 files.
  154 commits touched `acq web` src or tests in the last month.
- *Earned:* the escaping test is real (hostile row). The whole-review sample found 14 of 20 web tests
  load-bearing but 16 of 20 failing on a harmless rewording.
- *Still holds?* C191 says it is a bootstrap surface that "stays the surface it is". The owner's GUI direction
  is the desktop window. Pinning markup on a dev surface is premature.
- *Alternative:* a text-projection snapshot (visible text plus control names and values), a handful of browser
  smokes, and a `Markup` type for escaping. Or ask the owner whether `acq web` should stop being developed and
  be frozen, at which point the tests can be cut to a smoke.
- *Verdict:* **drop to smoke plus projection** (C191 plus the owner's call on `acq web`'s future). High
  confidence on the cost; the decision is his.

**D2. The `basis` version banner (~14 version numbers) in every answer golden.**
- *Cost:* 120 occurrences in 37 golden files. A table version bump rewrites ~30 goldens (`886ab35be`: 36 src
  lines → ~500 test lines; same shape in `e58407893`, `520bfd1c6`, `81864b140`). 28 commits touched ≥10
  goldens at once.
- *Earned:* it shows a reader which derivation produced an answer. That is a product feature, but pinning its
  numbers in every golden is not.
- *Alternative:* redact the banner to `basis <…>` in the golden normaliser, with one golden that shows it
  whole.
- *Verdict:* **replace** (redact). Very high confidence; this is the cheapest single change in the list.

**D3. Wording held by literals beside goldens; `# holds` facts that are themselves `.rs` literals.**
- *Origin:* C122's guard against blind regeneration (agent control).
- *Cost:* ~600 sentence literals in TEST-SHAPE. A one-sentence change touches 8–10 test files and 4–8 goldens.
  `"the class: base not in the table"` appears in 14 places in 9 test files. 157 literal wording asserts sit in
  the daemon's tests.
- *Earned:* no recorded case where `# holds` refused a blind regeneration. It is preventive, so absence proves
  little.
- *Alternative:* stable reason **kinds** on the wire, asserted everywhere; wording in one golden per surface,
  reviewed by diff in the commit; `# holds` only for facts (numbers, ids, routes), not sentences.
- *Verdict:* **replace.** High confidence.

### E. Rules about text and identity

**E1. C116: no ids in user-facing text, by a sweep (`no_ids.rs`).** Cheap (one test). Origin: every seat met
ids it could not look up. It **missed** #521 ("a blocked job's message names 'invariant 3'"), which the owner
found. **Keep**, and extend the regex to `invariant \d`. High confidence.

**E2. C110: licence separation from the C++ tree.** A stance, with no lint. Imposed by law and relicensing
intent, not self-chosen in effect. **Keep.**

**E3. History-free comments, names and rulings (bothy rule 5 and docs-check markers).** Cheap to check. The cost
is agent rewording effort, which I did not measure. Test names still carry history (35 `step_`, `oq`,
`first_seat` names), so the rule is unevenly held. **Keep, low priority.**

**E4. docs-check's stale-identifier scan, document paths and unknown ids (~6 s).** TEST-SHAPE: "earn them". It
catches drift in the reading path, which is a real cost to agents. **Keep.**

**E5. The registry's shape rules (bothy: 160-byte headlines, ≤6 clauses, a baseline that only shrinks, the
18-entry cap on cross-cutting rulings).** These are governance of governance. The caps were "written to within
a few bytes" (governance audit). The cross-cutting cap was "raised twice and its entries grew by a third". The
registry went 145k → 125k → 165k. Earned: they kept AGENTS.md loadable. **Relax to a warning, or leave as is;
low leverage either way** (the cost is in what steps *write*, not what the tree keeps, per the governance
audit). Low confidence that changing them matters.

### F. Process

**F1. Cold reviews: C175 (every round that changes behaviour, a tool, the gate, a workflow or the harness);
C176 (≤3 per build, plus a brief's); C177 (another model family; the answer saved whole and committed).**
- *Cost:* 867 review files, 4.6 MB. 26% of commits only save a review. Reviews are 2–3 per step, flat since
  week 46.
- *Earned:* **the strongest evidence in the record that something earns.** Of 30 sampled P1/P2 findings, 17
  were caught *only* by a cold read; just 3 would have been caught anyway by compiler, test, gate or CI (meta
  step-anatomy). First build reviews hold 71% of P1/P2. Fix rounds found 4 standing product P1s.
- *Costs that do not earn:* brief round 2+ (37 items in 15 reviews, "a check that always finds something");
  the separate commit per review; reviews of tool, gate and governance changes (9 of 30 findings were in the
  method's own surfaces, so the review is partly reviewing apparatus that other constraints created).
- *Verdict:* **keep the first build review; drop brief round 2+; fold the saved review into the answering
  commit; stop requiring review for governance and tool-only rounds.** High confidence. **This is where the
  owner's instinct may be wrong:** reviews are a better product verifier than most of the test estate.

**F2. Rulings first, at ~10 a week; steps, briefs, closes; records 64% of line churn; 60–70% of commits touch no
code.**
- *Cost:* the largest single volume in the repo (records 63.9% of churn). Governance audit: removing 880 bytes
  from the road cost ~23 KB of new permanent text and seven issues.
- *Earned:* owner steering works (one open ruling issue; decisions answered within days). The cold rewrite
  experiments showed rulings' *reasons* exist only in the registry.
- *Verdict:* **outside my brief's core, but it is a multiplier:** each verification constraint above is also a
  ruling, a *Pinned:* and a review. Relaxing verification without relaxing "every change to a check, gate or
  tool is a reviewed step" will not stick (Part 5).

**F3. bothy pack (read the rulings a file cites before changing it), per-session worlds, seats,
session-close.** Seats earn: 21 rows, and they are the only stand-in for users (C116 came from them; the
desktop seat fixed 7 items). Reading cost is ~6% of tokens (meta). Per-session worlds are required by the shared
`target/` world. **Keep seats; leave the rest.** Medium confidence.

**F4. "Tests pin behaviour so the daemon can be rewritten by a fresh build judged by the same suite"
(TESTING-NOTES Purpose).**
- *Exercised?* **Never as a fresh build.** The nearest exercises: the simpler-daemon P1 run (cap to one send:
  17 failures, all in the daemon crate, 9 of them tests that *assert* two-in-flight); lanes-1 (a rewrite
  *in place* that rewrote 13 test files and wrote the pacing oracle "again from C216's words"); t5 (rewrote the
  tests, not the daemon). "Store as the door" investigated a port to Faber and stopped short.
- *Still an aim?* Yes, more than ever: three whole-daemon alternatives were investigated in December. But the
  suite is not shaped for it. Half of `daemon/tests` is mechanism by the project's own census, and the oracle
  judges production with production.
- *Alternative:* make the aim real. An independent reference model; a scenario corpus in data (timeline
  expects); the five-call door as the only entry; mechanism tests allowed to die.
- *Verdict:* **keep the aim, replace the means.** High confidence.

### G. Smaller items checked and found sound (fair witness)

- **Profiles** (`opt-level = 1`, deps optimised, `debug = 1`, incremental on, split-debuginfo packed): each is
  measured in a comment (e.g. `cargo test` 247 s → 110 s with deps optimised). **Keep.**
- **The mock on real loopback, real temp files and SQLite in scenario tests.** The door's scenarios already use
  an in-process transport (C161). Real I/O remains for journal, log, jobs DB and closures file. That costs
  determinism (daemon §2), not much time. Fold it into the sans-IO move, not a separate change.
- **`ACQ_CASES` local 64 / CI 256.** Sensible. Only the seed policy needs changing (B2).
- **Invariant pins for 1–5** (the five named tests per invariant, the counting mock, the UA in the mock).
  **Keep.** They are the core of the risk map.
- **`tree` stage, `ACQ_UPDATE_FIXTURES` unset, commit hooks.** Seconds each; they guard against a whole class
  of silent agent slips (#87). **Keep.**

---

## Part 3. What the CI record says the suite catches (product vs rot vs slip)

All 37 `trigger:ci` issues, read by title and, for the ambiguous ones, by body:

| Class | Issues | Count |
|---|---|---|
| Real product fault found by a **random-seed property test** | #292, #273, #179, #158/#150 | 4 (5 issues) |
| Real product fault found by a **platform gate** | #136 (Windows stop), #260 (PowerShell quoting, part harness) | 2 |
| Real **dependency** behaviour change found by tests | #566 (rmcp 3.13 null arguments) | 1 |
| Supply chain (cargo-deny) | #510, #306, #383 | 3 |
| **Test gaps** found by mutation testing | #571, #320, #151, #391 | 4 |
| Flake or harness race | #573, #558 (also exposed a silent-page gap), #446, #417, #363, #359, #332, #328, #322, #312, #308, #262, #192, #175, #149, #148, #144, #131 | 18 |
| Breaker or tool **own rot** | #403 (plus the two unfiled breaker failures in §C2) | 1 (+2) |
| Process (test-shape group) | #137–#140 | 4 |

The failing steps of every failed CI run since 12-03: 10 cargo-deny, 7 test steps (keyring / Credential Manager
on Windows plus dependency bumps), 3 breakers (all rot), 4 build/clippy on a Dependabot bump, 4 weekly mutants,
1 spike.

**Reading.** Hand-written example tests almost never fail in CI on a product regression. Either they are run
before push (invisible), or they rarely catch anything. The record cannot tell which, and `verdicts.tsv` plus
nextest's local failure history would. The things that demonstrably find faults the agents did not know about
are: **random-seed properties, platform diversity, mutation testing, cold reviews, seats and live runs.** None
of these is the bulk of the estate.

---

## Part 4. Constraints adopted to control agents rather than to verify the product

| Constraint | Agent failure it targets | Evidence it works | Cheaper control |
|---|---|---|---|
| C154 retirement needs a named holder | deleting a test to go green | no recorded incident either side; it works as a ratchet (67 added / 3 deleted files) | mutation-on-diff as the holder; a free hand in low-weight areas; a cold review reads retirements |
| `# holds` facts in goldens, literals beside them | blind regeneration | no recorded refusal | redact noise so diffs are small, require the commit body to explain each golden diff (a hook can check that a golden change is mentioned), stable kinds |
| Unset `ACQ_UPDATE_FIXTURES`, `tree` stage | regenerating every golden through an exported variable; stray writes | origin incident #87; seconds of cost | already cheap: keep |
| Commit hooks (`Assisted-by`, no Claude committer on main) | unattributed agent commits | held by hooks, 14 breaker cases | keep the hooks; the breakers are path-filterable |
| C175–C177 cold reviews by another model family | shared blind spots, self-grading | **works**: 17 of 30 P1/P2 caught only by cold read | keep round 1, cut the rest (F1) |
| Mutation testing | tests that cannot fail | **works**: repeated real test gaps found | keep; a kill matrix to prune |
| C153 "a finding becomes a row" | incident files | partly: files stopped, counts did not | a budget per area |
| Daemon test census, C158 sentences | tests reaching internals | reports only; 128 mechanism tests remain | visibility: scenarios outside the crate |
| bothy pack, "rulings first", *Pinned:* names | an agent breaking a rule it did not know | governance audit: 152 of 162 rulings cited in 30 days ("citation measures ceremony") | the governance audit's own three-shelf proposal: invariants loaded, rules met on contact by checks and types, the rest asked of git |
| `retries = 0` | flaky tests hidden by retries | surfaced real harness races (#363) and #558 | `retries = 1` with flaky passes reported |

**Pattern.** The controls that demonstrably work are **independent observers**: another model family, mutation,
random seeds, seats, live runs. The ones without evidence are **rules about artifacts**: names, holders, facts in
goldens, census. The latter are also the ones that multiply cost.

---

## Part 5. The generating chains

```
(1) Check → breakers → CI time → rot → fix → review
    a fault (C182: "becomes structure") → a new gate check
      → "each fixed check gains a breaker case" (10-29 rule) → breaker anchored on product lines
      → a product change moves the line → breakers red on main (#403, 48369784076, 49012862937)
      → fix commit to a tool → C175 cold review of the tool change → findings in the tool (9 of 30 sampled)
      → more fixes; breaker job grows to 206 cases, ~1,000 s, the CI critical path

(2) Mutants → anchors → check → breaker → rot
    mutation run → excluded mutants (line-anchored) → C200 / arch-check 16 → breaker cases for check 16
      → mutants-compare.py + its breaker suite → config emptied → breaker suite dies (170845039)

(3) Ruling → pin → name check → test rename = governance
    ruling (rulings first, ~10/week) → *Pinned:* names a test fn → bothy rule 7 checks the name and file
      → test names carry the C-id (695) → renaming, merging or moving a test edits decisions/ → review rule
      → retiring it needs C154's holder line → the estate cannot shrink

(4) Finding → test → literal → wording fan-out
    review or seat finding → C153 row or test → asserted by sentence literal
      → a rewording touches 8–10 test files + goldens → more review surface → more findings

(5) Binary-dependent tests → build order → stages → breakers
    C1 + bin-only frontends → tests spawn built acqd/acq → stale-artifact incident (#88)
      → C84 build-order rule (5 places) → `features` + `artifacts` stages → gate breaker cases
      → contract-revision digest → tests moved out of src/ to stop recompiles (t4)

(6) Flake → issue → step → harness machinery
    retries = 0 → flake = red push → trigger:ci issue → step with brief/review
      → harness fix → harness self-tests (c160_*, door.rs 2,174 lines for 4 tests)

(7) Push-on-local-green → every check local
    C171 (straight to main on local green) → a CI-only check is a hole → doc stage returns to local gate (C196)
      → local gate grows → agent time in gate grows
```

Chains 1, 2 and 5 are self-referential: they produce cost with no product contact. Chain 7 is the reason
relaxations do not stick.

---

## Part 6. Past relaxations that did not stick, and why

| Recommended | What happened | Why it did not hold |
|---|---|---|
| TEST-SHAPE t3: breakers → positive controls (10-29) | Closed undone 10-30 ("no wall time"). | The premise was measured once and never re-measured. The breaker job grew 3–4× and became the critical path, and no trigger reopened it. |
| TEST-SHAPE t2: `doc` stage to CI (10-29, done) | Back in the local gate on 11-23 (C196). | C171's push-on-local-green makes any CI-only check a post-hoc hole, so the owner moved it back on the gate's record. |
| `artifacts` retired (10-29 `7177329c2`) | Reinstated the same day (`45cb29464`). | The review found `features` held less. Reviews tend to add (meta: "review rounds grow what they review"). |
| Registry cut 145k → 125k (retire census, late Nov) | Back to 165k by 12-16. | The governance audit: "only two things ever moved bytes: a limit that fails the gate, and a step whose work was deletion". Principles never did. |
| Whole-review: read mutants as a kill matrix; page goldens to structure; one corpus through three doors | Not done (no commit). | No step was opened. The road is ordered by product work, and test-shape items never entered it. |
| Meta: drop brief round 2; fold review commits | Not done (reviews per step flat at 2–3). | It needs a C176 amendment, which is the owner's class. The dissent weakened the evidence. |
| TEST-SHAPE: "a stopping rule" (C153) | Done; growth continued. | It stops *files*, not *pins*. No budget. |

**What a durable fix needs (inferred from the pattern):**
1. **It must fail the gate or be a deletion step.** Principles and "when next amended" never moved anything.
   Encode budgets (test lines per area, breaker runs per path) as checks, or do the work as a deletion step with
   a measurable done-when.
2. **It needs a re-measurement trigger.** t3 died on a number that later inverted. Each relaxation or keep
   should say "re-measured when X".
3. **It must address push-on-local-green**, or every CI-only move will be pulled back.
4. **Removal must be explicitly allowed in low-weight areas.** Otherwise C154 and C153 conserve everything.
5. **It must not be reviewed into regrowth.** A deletion step's review should judge "what could go", not "what
   is now unguarded".

---

## Part 7. Ranked: the top constraints by (cost − earnings)

1. **Breakers on every push** (C2): 15–19 min of CI critical path per push; zero non-rot catches on unrelated
   pushes. → Path filter plus weekly. Very high confidence.
2. **Bin-only frontends and daemon-only process tests** (A1): ~950 `acq` + ~85 `acq-mcp` + ~68 `acqd`
   launches per run; it drives the C84/digest/artifacts chain. → A lib with injected IO; a dev-only daemon or
   protocol fake. High.
3. **Pins by test-function name plus C154's asymmetric retirement** (B4, B5): 1,070 test names cited
   outside code; 67 files added vs 3 deleted; every rename is governance. → Surface pins, free retirement in
   low-weight areas. High.
4. **In-crate mechanism tests of the daemon, judged by its own kernel** (A3): 128 declared mechanism tests,
   the deletion hotspot (t5 18k and lanes-1 6.5k test lines), a circular pacing oracle. → Reference model,
   sans-IO crate, DST over the door. High.
5. **`acq web` whole-page goldens and browser tests** (D1): 860 KB of goldens, ~11k test lines, 154 commits a
   month, on a surface ruled secondary. → Projection plus smoke, or freeze it. High on cost; the decision is
   the owner's.
6. **The `basis` banner in every golden** (D2): ~30 goldens per version bump. → Redact. Very high.
7. **Wording literals beside goldens** (D3): 8–10 test files per sentence. → Reason kinds plus one golden.
   High.
8. **Review of tool and governance rounds, brief round 2+, a commit per review** (F1, partial): 26% of
   commits; 9 of 30 findings in the method's own surfaces. → Keep round 1 on product builds only. Medium-high.

Runners-up: the contract digest (A2), random seeds blocking pushes (B2), the full gate's outer stages in the
inner loop (C1, C3), the mutation anchoring apparatus (C6).

## Part 8. The constraints that clearly earn their keep

1. **The five invariant pins and the door's teardown oracles** (journal == wire, never over the limit against
   the counting mock). They are the only defence of the one irreplaceable asset.
2. **Random-seed property and metamorphic tests in search** (B2). They found 4 of 6 real product faults in CI.
3. **The first cold review of a build by another model family** (F1). 17 of 30 serious findings were caught by
   nothing else.
4. **Weekly mutation testing of the invariant kernels** (C6). It repeatedly found real test gaps where the
   stakes are highest.
5. **The C1 production edge and the transport choke point** (A1/arch-check 5, 15). Invariant 1 holds by
   construction. Also the Windows/macOS CI gates (C4: #136, #260) and seats (C116 came from them).

Also sound: the dev profile choices, the protocol wire goldens, docs-check's working-memory scans, the `tree`
stage and fixture-unset guard, C35 migration tests.

**Where the owner's instinct may be wrong.**
- The product tests' *run time* is not the problem. nextest is 25–40 s locally and the CI test step 3–4 min. The
  cost is compile-on-edit in giant test crates, process spawns, and above all the apparatus around tests.
- The design lock is concentrated (the daemon's mechanism tests, markup goldens, the banner, wording literals),
  not general. Internal refactors of frontends are nearly free (`f3e847930`: 8,070 src lines, 2 test lines).
- Some heavy-looking things earn: cold reviews, the property tests and mutation runs are the project's best
  verifiers. Cutting "process" indiscriminately would cut them first, because they are the most visible.

## Estimates and gaps

- The risk-map weights are judgement.
- "Earned" counts rely on recorded events. Pre-push catches are invisible without `verdicts.tsv`.
- The breaker earning on unrelated pushes is "zero recorded". Its earning during check development is
  attested once, and is plausibly larger.
- The CI issue classification reads titles plus a few bodies. #260 and #558 straddle product and harness.
- I did not measure how often bothy rule 7 or the stale-identifier scan forced an edit on a rename. The
  *Pinned:* diff count was not separable from ordinary ruling edits.
- I did not measure agent effort spent on the history-free rules.
- The "~93% of breaker runs cut" figure comes from 136 of 1,860 commits in the last month touching `tools/`, `.githooks` or `.github` (7%); `arch-check.sh` alone is 1.2%. It is
  a commit share, not a push share.
