# Research report: cutting test cost and design lock-in for an agent-built Rust workspace

Date: 2026-12-16. Method: web search (many queries), with primary sources where the search surfaced them. The fetch tool could not reach martinfowler.com (the host was blocked in this session), so claims from that site come from search snippets of the original pages. Each claim carries its URL. **[unverified]** marks a claim I could not check against a source this session; those come from prior knowledge.

The project as described: 13 crates, about 150k lines of code and about 145k lines of tests (about 2165 test functions). nextest runs each test in its own process, and many tests spawn the built binaries. Goldens are regenerated with `ACQ_UPDATE_FIXTURES=1`. proptest is used in places, and cargo-mutants runs weekly. The daemon has a rate limiter, a virtual clock, a mock GGG and a send journal. AI agents do the development under one owner, with a full gate.

---

## 0. The diagnosis in one paragraph

The two complaints, slow tests and tests that freeze the design, mostly share one cause. **The suite's observation points sit at the wrong level, and there are too many of them.** A test that starts processes and asserts on one incident pays twice. It pays process and link cost on every run. It also couples to whatever intermediate shape it happened to touch, such as a function name, a refusal's exact wording, or an internal type. Practitioners who escape this do three things together:

1. **Move the logic that matters into pure, synchronous, deterministic kernels** (sans-IO / functional core). Thousands of scenarios then run in milliseconds in one process.
2. **Observe behaviour through a few wide, readable surfaces** (an expect/snapshot of a trace or timeline, plus properties and invariants checked against a model) instead of many narrow hand-written asserts.
3. **Let the compiler hold structural rules** (capability types, typestate, crate edges), so no test has to restate them.

Everything below is a variation on these.

---

## A. Expect / snapshot testing as a tool for understanding

### A1. Jane Street expect tests (ppx_expect)
- **What:** A test prints whatever it likes. The tool captures the output and writes it back into the source file beside the code. The expected value is never typed by hand: it starts empty and fails on the first run. When behaviour changes, the test becomes a diff you accept or reject. Sources: "What if writing tests was a joyful experience?" https://blog.janestreet.com/the-joy-of-expect-tests/ ; "Testing with expectations" https://blog.janestreet.com/testing-with-expectations/ ; "Repeatable exploratory programming" https://blog.janestreet.com/repeatable-exploratory-programming
- **The "oscilloscope" precedent:** Hardcaml tests hardware by printing ASCII waveforms into expect blocks. https://blog.janestreet.com/using-ascii-waveforms-to-test-hardware-designs/ — this is the closest published precedent for what the owner described as text graphics that show system behaviour.
- **Ian Henry** uses the same workflow for all his tests ("my kind of REPL", https://ianthehenry.com/posts/my-kind-of-repl/ ; "judging janet", https://ianthehenry.com/posts/janet-game/judging-janet/). He also states the key limit: an expect test shows that output *changed*, not that the new output is *correct*.
- **Why it cuts design coupling:** One expect block replaces many asserts. When the design changes, you review a diff and accept it, and you do not rewrite 30 `assert_eq!`s. The test couples to *what is observable*, at whatever granularity you chose to print.
- **Failure modes:** Blind acceptance turns a bug into the new expected value (see G). Output can be noisy: timestamps, ids and ordering. Snapshots grow so large that nobody reads them. The OCaml community discusses this as "brittleness of snapshot tests": https://discuss.ocaml.org/t/brittleness-of-snapshot-tests/16724/13
- **Mitigations:** Design the printer: print only what a reader needs, normalise ids and times, and sort. Keep each snapshot small enough to read in a review. Regenerate deliberately and read the diff. Pair snapshots with properties or invariants, so the snapshot shows *how* and the property guarantees *that*.

### A2. Rust tools
| Tool | What | Status (checked) | Fit |
|---|---|---|---|
| `expect-test` (matklad) | Minimal inline `expect![[...]]`, updated with `UPDATE_EXPECT=1`; rust-analyzer is its main user | Stable 1.x; the docs say no major versions are planned past 1.0. https://docs.rs/expect-test ; rust-analyzer testing guide https://rust-analyzer.github.io/book/contributing/testing.html | Ideal for library-level timeline/trace tests: zero dependencies, inline |
| `insta` (mitsuhiko) | Inline or file snapshots, `cargo insta review` (interactive accept/reject), redactions, glob over input files | Active: 1.46.0 in Jan 2026, and docs.rs shows 1.47.2. https://docs.rs/insta ; changelog https://github.com/mitsuhiko/insta/blob/master/CHANGELOG.md | Best for review ergonomics; redactions solve ids and times; `glob!` turns a directory of inputs into cases |
| `snapbox` / `trycmd` (assert-rs) | CLI snapshot harness: a `.toml` or `.md` file lists a command with its expected stdout and stderr; `TRYCMD=overwrite` | trycmd 1.2.0 (Mar 2026) https://docs.rs/trycmd | Can replace many hand-written CLI process tests with data files; treats tests "like cattle" |
| `datadriven` (port of CockroachDB's) / `goldenscript` | Text files of directives with expected output; the harness rewrites the output | datadriven 0.9.0 https://docs.rs/crate/datadriven/latest ; goldenscript https://github.com/erikgrinaker/goldenscript ; Go original https://pkg.go.dev/github.com/cockroachdb/datadriven | **Strong fit** for the rate limiter, the query language and the planner: scenarios become text files that agents can add without new Rust code, so no recompile |
| `goldenfile` | Plain file goldens | not checked this session | You already have this pattern |

### A3. Data-driven tests (matklad's "How to Test")
matklad argues for testing *features, not code*, through one `check(input, expect)` function per feature. Test inputs are data, so refactoring the internals touches one `check` function, not N tests. https://matklad.github.io/2021/05/31/how-to-test.html (he also suggests the alternative titles "Test Features, Not Code" and "Data Driven Integrated Tests"). Related: "Unit and Integration Tests" https://matklad.github.io/2022/07/04/unit-and-integration-tests.html [URL from memory].

**Fit to this codebase:** This is the single most direct remedy for "tests lock down the design". Every behaviour of the rate limiter, search, planner and protocol should go through one `check` function per surface, with cases as data (inline expect or datadriven files). A design change then edits the `check` adapter and regenerates the snapshots, which you review. It does not rewrite hundreds of functions. Adding a data case also recompiles nothing when the cases are external files (datadriven/goldenscript/trycmd), which helps build times directly.

### A4. "Oscilloscope" rendering for the daemon
Concrete proposal: render the send journal plus the virtual clock as a fixed-width timeline, one row per lane or rate-limit bucket and one column per 100 ms tick:
```
t(ms)     0    200  400  600  800  1000
api-get   S....R S....R
oauth     .....S.R
bucket    3/10 4/10 5/10 ...
cf-close  ............########### (trial at 1000)
```
Assert on it with expect-test or insta. Precedents: Hardcaml waveforms (above); TigerBeetle's simulator prints per-replica state lines [general knowledge; see https://docs.tigerbeetle.com/about/vopr]. The picture *is* the spec a human (the owner) reads. A rule change (say, a 200 ms gap becoming 250 ms) shows up as a visible diff, and no assertion needs rewriting.

---

## B. Deterministic simulation testing (DST) and sans-IO

### B1. The canon
- **FoundationDB:** They built the simulator before the database. A whole cluster runs in one thread with simulated network, disk and time. `BUGGIFY` injects faults only in simulation. https://apple.github.io/foundationdb/testing.html ; Will Wilson's talk notes https://alex-ii.github.io/notes/2018/04/29/distributed_systems_with_deterministic_simulation.html ; slides https://www.slideshare.net/slideshow/deterministic-simulation-testing/39333008 . Wilson's claim: the simulator gave a tiny team "the productivity of a team 50x its size".
- **TigerBeetle VOPR:** Each run is reproducible from a seed plus a git commit. "One minute of VOPR time is equivalent to days of real-world testing." https://docs.tigerbeetle.com/about/vopr ; liveness mode https://tigerbeetle.com/blog/2023-07-06-simulation-testing-for-liveness/ ; protocol-aware DST (Aug 2026) https://tigerbeetle.com/blog/2026-08-20-protocol-aware-dst ; they also added a deliberately non-deterministic counterpart, "Vörtex": https://tigerbeetle.com/blog/2025-02-13-a-descent-into-the-vortex/
- **Dropbox Nucleus:** "All randomized testing frameworks must be fully deterministic and easily reproducible." They used CanopyCheck (QuickCheck-style tests of the planner) and Trinity (a custom executor mocking filesystem, network and time). https://dropbox.tech/infrastructure/-testing-our-new-sync-engine
- **Antithesis:** Commercial DST for whole systems. Its "always" and "sometimes" assertions are the useful idea to borrow: a *sometimes* assertion fails if the condition is never true in a run, which proves the simulation actually *reaches* the interesting states. https://antithesis.com/docs/best_practices/sometimes_assertions/ ; Rust SDK `antithesis_sdk` on docs.rs.
- **S2 (async Rust):** They control execution (single thread), entropy (seeded RNG) and time (a paused clock that advances only when tasks sleep). https://s2.dev/blog/dst ; linearizability checking under DST https://s2.dev/blog/linearizability . A critique from r/rust: the state space explodes, and freezing time means you no longer test the real system.
- **Polar Signals:** "Random seeds and state machines" (FOSDEM 2026). Components are modelled as state machines driven by a seeded scheduler on a single-threaded tokio executor, *not* on a deterministic async runtime. https://fosdem.org/schedule/event/GNTZDT-rust-deterministic-simulation-testing ; blog tag page https://www.polarsignals.com/blog/tags/testing ; Go precedent https://polarsignals.com/blog/posts/2024/05/28/mostly-dst-in-go
- **Phil Eaton's overview:** https://notes.eatonphil.com/2024-08-20-deterministic-simulation-testing.html
- **Not checked this session:** WarpStream's and Resonate's DST posts, and RisingWave's use of madsim. I know them only in general terms.

### B2. Rust tools
| Tool | What | Status | Cost / caveat |
|---|---|---|---|
| `tokio::time::pause` / `#[tokio::test(start_paused = true)]` | Virtual time; auto-advances to the next timer when idle | Long-standing in tokio; docs show `pause`/`advance`, current_thread only. https://docs.rs/tokio/latest/src/tokio/time/clock.rs.html | Nearly free. It does not virtualise I/O readiness or make scheduling deterministic across threads |
| `turmoil` (tokio-rs) | Many simulated hosts in one thread; partition, hold and release messages | 0.7.2; the family now splits into `turmoil-net` (drop-in shim types for `tokio::net`) and `turmoil-fs` (unstable). https://docs.rs/turmoil ; https://github.com/tokio-rs/turmoil | Medium: needs a socket seam. Good fit for daemon + mock GGG + client |
| `madsim` | Deterministic runtime that replaces tokio | 0.2.34. https://docs.rs/crate/madsim/latest | High: swaps the runtime and patches dependencies; built for distributed databases. Overkill here |
| `shuttle` (AWS) | Randomized scheduler for concurrent code; failures replay deterministically | 0.9.x. https://github.com/awslabs/shuttle | For lock or channel kernels; scales better than loom but proves nothing |
| `loom` | Exhaustive interleavings for small concurrent primitives | (tokio-rs) | Only if you write custom sync primitives |

### B3. Sans-IO: the enabler
- **What:** The protocol or policy core is a pure state machine. It takes `handle_input(now, event)` calls, returns actions such as `poll_transmit` or `poll_timeout`, and never touches sockets, clocks or tasks itself. An event loop (tokio) drives it in production, and a test loop drives it in simulation. Sources: Firezone, "sans-IO: The secret to effective Rust for network services" https://www.firezone.dev/blog/sans-io (it cites quinn-proto, quiche and str0m as Rust examples); Firezone's connlib tests use a reference state machine plus simulated I/O, https://www.github.com/firezone/firezone/pull/4728 ; the FOSDEM 2019 talk https://archive.fosdem.org/2019/schedule/event/rust_sans_io/ . Critique: hand-written state machines are awkward for sequential workflows (HN and Reddit threads linked from the search results).
- **Fit:** **The rate limiter, the Cloudflare closure ladder, the job queue and the OAuth refresh policy are a natural sans-IO kernel**:
  `fn step(&mut self, now: Instant, ev: Event) -> Vec<Action>`. Events are submit, response-with-headers, timeout and restart-load. Actions are send(job), schedule-wake(t), persist(closure) and reply(client). The kernel has no tokio and no reqwest. Invariant 1 (one choke point; no concurrent unanswered request on the same limit; 200 ms spacing), invariant 2 (headers are truth) and invariant 3 (no retry through a block; a doubling closure up to an hour; one trial alone) are then **properties of `step` traces**. One process can check them over millions of random event sequences in seconds, with no binaries, sockets or real time. Today's spec tests under `ratelimit/tests/spec.rs` become a handful of properties plus a few readable timeline snapshots.
- **Retrofit recipe** (FoundationDB, S2, Polar Signals and TigerBeetle agree on it):
  1. Seams: `Clock` (now/sleep), `Transport` (you already have one at C161), `Fs`/`Store` and `Rng`, each injected as a value, with no globals.
  2. Pull the decision logic behind the seam into a synchronous core first. Leave the async shell thin and boring.
  3. A simulator loop: seeded RNG → event generator (with BUGGIFY-style knobs: slow responses, 429 with odd headers, 403 CF signature, daemon restart) → `step` → invariant checker after every step → trace recorder.
  4. Seed management: print the seed on failure; `SEED=… cargo test sim` replays it. Keep a small corpus of "interesting seeds" as regression cases.
  5. Shrinking: run under proptest (or bolero) so a failing event sequence shrinks to a minimal one.
  6. Swarm testing: randomise *which* fault kinds are enabled per run, not only their parameters. This finds more bugs than turning every fault on at once (Groen et al., "Swarm testing", ISSTA 2012) [paper known, not fetched].
  7. Always/sometimes assertions: each invariant is checked always, and coverage goals (e.g. "a CF closure reached its hour cap", "a header lowered the count") are *sometimes* assertions. A run that never reaches them fails, which guards against a simulator that quietly tests nothing.
- **What a small project realistically adopts:** It does not adopt a deterministic runtime (madsim) or a full-system hypervisor (Antithesis). It adopts **library-level simulation of the sans-IO kernel** (Polar Signals and TigerBeetle style) plus `start_paused` tokio for the thin shell. turmoil is optional, for one or two end-to-end daemon↔mock tests.

---

## C. Property-based, model-based and differential testing

- **proptest + proptest-state-machine:** `ReferenceStateMachine` (a simple model) plus `StateMachineTest` (the real system under test). Random transition sequences run against both, with shrinking. Book chapter https://proptest-rs.github.io/proptest/proptest/state-machine.html ; crate https://docs.rs/proptest-state-machine (0.8.x seen). Caveat: preconditions use global rejection, which can starve generation.
- **bolero** (Cameron Bytheway / AWS): one harness that runs as a property test, under libFuzzer/AFL/honggfuzz, or under Kani. https://github.com/camshaft/bolero (0.13.4, Jul 2025: maintained, but slower releases).
- **arbitrary + cargo-fuzz:** For parsers. **The search query language is a prime target:** parse/print round-trip, never panics (C47 already demands structured errors), and parse(print(ast)) == ast.
- **Stateful PBT against a model** (John Hughes, QuickCheck): the model is far smaller than the implementation, so tests couple to *the spec*, not the structure. Hughes, "Experiences with QuickCheck: Testing the Hard Stuff and Staying Sane" [known paper, URL not fetched]. Dropbox applied this to sync: "Mysteries of Dropbox" https://www.cis.upenn.edu/~bcpierce/papers/mysteriesofdropbox.pdf
- **Metamorphic testing:** relations across several runs, e.g. "adding a filter never grows the result set", "reordering independent jobs doesn't change the send count", "a lower reported count never delays admission" (that last one is already invariant 2 as a relation). Hillel Wayne https://hillelwayne.com/post/metamorphic-testing/
- **Oracles / differential testing:** an oracle is only useful if it is more likely to be correct than the code, which usually means simpler. Hillel Wayne https://buttondown.com/hillelwayne/archive/oracle-testing/ ; https://hillelwayne.com/post/hypothesis-oracles/ . **Fit:** a 100-line naive rate-limit model is a valid oracle for the optimised limiter. The C++/Qt app as a *side-by-side* oracle is constrained by C110 (behaviour may be read and distilled, never transcribed). Differential runs against the old app's *observable outputs* (e.g. the same stash JSON leading to the same pricing or search result) are allowed in principle, but they need the C++ binary running and a shared input corpus, which is high cost. Defer it unless a specific port is under way.
- **Record/replay ("golden master", VCR):** `rvcr` (reqwest-middleware) https://github.com/lededje/rvcr ; `reqwest-vcr` 0.3.0 (Mar 2025) https://lib.rs/crates/reqwest-vcr . Maintenance is thin (the upstream ChorusOne repo was last pushed in mid-2024). Pitfalls: cassettes go stale silently, couple to request ordering, can leak secrets, and freeze incidental fields. **Fit:** you already have a better shape, the *send journal* plus the mock GGG. The useful idea is **historical replay**: feed real recorded GGG *response header sequences* (from the gitignored `runs/` evidence) as event streams into the sans-IO limiter kernel and check the invariants. That needs no network, and real-world pacing data becomes regression input without new test functions.

---

## D. Type-driven design to delete tests

- **Parse, don't validate** (Alexis King): https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/ [URL from memory] — turn checks into types at the boundary, so internal code cannot hold unchecked data.
- **Make illegal states unrepresentable** (Yaron Minsky, "Effective ML"): https://blog.janestreet.com/effective-ml-revisited/ [URL from memory]
- **Functional core, imperative shell / Boundaries** (Gary Bernhardt): https://www.destroyallsoftware.com/talks/boundaries ; https://www.destroyallsoftware.com/screencasts/catalog/functional-core-imperative-shell [URLs from memory]. This is the same idea as sans-IO, applied to application code.
- **Capability tokens / unforgeable permits (the key fit):** Make the choke point a *type*. In the transport crate, `send(permit: AdmissionPermit, req: PreparedRequest)`. `AdmissionPermit` has a private field, so only the limiter module can construct it. It is `!Clone`, consumed by value, and `#[must_use]`. `PreparedRequest` can only be built by a constructor that sets the registered user-agent. Then:
  - "every request goes through the choke point" is held by **the compiler**, which retires grep-based arch checks and some tests (C154 lets you retire a test when a *type* holds its property);
  - "user-agent is the registration's" is held by the constructor;
  - "refresh token never on disk" is held by a `Secret` type with no `Serialize`/`Display` (you already do this; extend it).
  Rust API Guidelines (C-NEWTYPE etc.): https://rust-lang.github.io/api-guidelines/type-safety.html [URL from memory]. Sealed-trait pattern: https://rust-lang.github.io/api-guidelines/future-proofing.html [from memory].
- **Typestate:** `Job<Queued>` → `Job<InFlight>` → `Job<Answered|Blocked>`. A blocked job has no method to resend it, so invariant 3's "never resent" becomes unrepresentable. Only adopt it where states are few and linear: typestate in a persisted queue fights serde.
- **Compile-fail tests (`trybuild`)** to pin "this must not compile". They are slow (each spawns rustc), so keep at most a handful, for the permit and secret types only.
- **Formal tools for a small kernel (status, late 2026):**
  - **Kani** (bounded model checker, AWS): used at scale on the Rust std verification effort (16k+ harnesses per change, ASE 2026 listing https://conf.researchr.org/details/ase-2026/ase-2026-industry-showcase/37/Kani-A-Model-Checker-for-Rust ; contracts/unbounded proofs paper https://arxiv.org/abs/2607.01504). `cargo kani` installs with its own pinned nightly toolchain, but *your code* stays on stable [toolchain detail from memory]. **Practical** for: "for every reachable state of `step` within N events, no two in-flight on one lane; spacing ≥ 200 ms; closure ≤ 1 h". It can reuse bolero harnesses. Cost: harnesses must avoid heap-heavy and async code, so it only works if the kernel is sans-IO.
  - **Verus** (SMT, Microsoft): full functional proofs written in Rust syntax; production-oriented. https://www.microsoft.com/en-us/research/publication/verus-a-practical-foundation-for-systems-verification/ . It uses its own toolchain and dialect, and the proof effort is high. Not recommended unless a kernel becomes truly safety-critical.
  - **Creusot, Prusti, Flux:** research tools, nightly-pinned [status from memory, not re-verified]. Skip.
  - **Stateright:** a Rust embedded model checker with linearizability checks. 0.31.0 https://docs.rs/crate/stateright/latest . It exhaustively explores a *model* in Rust. A good fit for checking the limiter's *protocol* (multiple clients × lanes × restart) with no new language.
  - **Quint (TLA+-family) + quint-connect:** write the rate-limit protocol spec, generate traces, and replay them against the Rust implementation with state diffs. https://quint-lang.org/docs/model-based-testing ; https://docs.rs/quint-connect ; https://github.com/informalsystems/quint . Gives a spec separate from the code, so the *spec*, not the tests, pins the design. Cost: a new language, and the Rust bridge crate is young (0.1.x).

---

## E. Test-suite economics and design coupling

- **Kent Beck, Test Desiderata:** "Tests should be coupled to the behavior of code and decoupled from the structure of code" (structure-insensitive, behaviour-sensitive), plus fast, deterministic, composable, readable and other properties traded off against each other. https://medium.com/@kentbeck_7670/test-desiderata-94150638a4b3
- **Software Engineering at Google, ch. 12 (Unit Testing):** strive for unchanging tests; test via public APIs; test state, not interactions; DAMP over DRY. https://abseil.io/resources/swe-book/html/ch12.html . Ch. 11 covers test sizes (small = single process, no I/O or sleep; medium = single machine; large = anything else): https://abseil.io/resources/swe-book/html/ch11.html ; ch. 14 covers larger testing: https://abseil.io/resources/swe-book/html/ch14.html . TotT, "Prefer testing public APIs": https://testing.googleblog.com/2015/01/testing-on-toilet-prefer-testing-public.html
- **Ian Cooper, "TDD, Where Did It All Go Wrong"** (2013 talk): the unit under test is the *behaviour/module*, not the class; test through the public port, not every class [talk known; URL not fetched].
- **Coplien, "Why Most Unit Testing is Waste"**: https://rbcs-us.com/documents/Why-Most-Unit-Testing-is-Waste.pdf [URL from memory] — delete tests that never fail and tests that duplicate a system-level property; turn tests into assertions in the code.
- **Hyrum's law applied to tests:** every observable detail a test pins becomes a contract. **A specific hazard here:** AGENTS.md's "*Pinned:*" lines name individual test *functions*. Renaming or merging a test then becomes a governance change. Pin invariants to a *surface* (e.g. "the limiter property suite" or "the timeline goldens under `ratelimit/scenarios/`"), not to function names.
- **Mutation testing to prune, not only to grow:** cargo-mutants 26.x (Jan 2026) https://docs.rs/crate/cargo-mutants/latest/source/NEWS.md ; PR-incremental runs with `--in-diff` https://mutants.rs/pr-diff.html . Two uses:
  1. *Acceptance:* a new behaviour's mutants must be caught, instead of a rule that a new test must be added.
  2. *Pruning:* combine per-test coverage with mutant-kill attribution. A test that kills no mutant that another test fails to kill is a deletion candidate. Record that in the C154 "retired X; held by Y" line, with Y being the tests that kill the same mutants. (cargo-mutants does not report "which test killed it" directly [from memory]. You approximate it by running the mutant set against suite subsets, which is expensive, so do it per area, rarely.)
- **Per-test coverage / test impact analysis:** `cargo-difftests` (LLVM coverage + diff → which tests are dirty) https://github.com/dnbln/cargo-difftests ; `cargo-affected` (similar; it warns that env, filesystem and network inputs escape the analysis) https://docs.rs/crate/cargo-affected/0.3.0 ; `cargo-impact` builds nextest filter expressions https://docs.rs/crate/cargo-impact/0.4.0 . Meta and Launchable do ML predictive test selection [not fetched]. **Cheaper first step:** nextest filtersets with `rdeps(<changed crate>)` https://nexte.st/docs/filtersets/reference/
- **Tiered gates:** per edit, seconds (`cargo check` + the changed crate's in-process tests); per commit, a minute or two (nextest `rdeps(changed)` + clippy on changed crates); pre-push or merge queue, the full gate; nightly or weekly, full mutants, long simulation seeds and fuzzing. nextest archives let you build once and run partitions: https://nexte.st/book/reusing-builds ; https://nexte.st/book/partitioning
- **Testing trophy / honeycomb:** the shape matters less than the *sizes*. Push behaviour into "small" (one process, no I/O) tests through the public API of a kernel, and keep a thin layer of "medium" process tests for the adapters (C122 already says this; the step it is missing is the sans-IO kernel that makes it possible).

---

## F. Rust build-time specifics (late 2026)

| Item | Status (verified where marked) | Action |
|---|---|---|
| One integration-test binary per crate | Long-standing advice: matklad https://matklad.github.io/2021/02/27/delete-cargo-integration-tests.html ; Cargo docs https://doc.rust-lang.org/cargo/reference/cargo-targets.html | You already do this (C122). The next step: move `#[cfg(test)] mod tests` blocks out of large lib crates into the `tests/` binary where they only use the public API. Editing such a test then relinks one test binary and does not recompile the lib |
| `rust-lld` default linker on x86_64 Linux | **Stable since 1.90 (Sep 2025)**, verified: https://blog.rust-lang.org/2025/09/18/Rust-1.90.0/ ; https://blog.rust-lang.org/2025/09/01/rust-lld-on-1.90.0-stable | Already in effect on 1.99. mold 3.0 (rewritten in Rust, Oct 2026) and **wild** 0.11 (Oct 2026) are faster still; wild's own README warns against production use: https://phoronix.com/news/Wild-0.11-Released ; https://github.com/wild-linker/wild . Wild for *test/dev* builds only is a reasonable experiment |
| Parallel frontend | **Nightly default since nightly-2026-11-14 (2 threads); not stable** https://rust-lang.github.io/rust-project-goals/2026/parallel-front-end.html | Not available on stable. Do not count on it |
| Cranelift backend | **Nightly only**; 2026 goal for performance https://rust-lang.github.io/goals/2026/improve-cg_clif-performance.html ; fast-builds roadmap https://rust-lang.github.io/rust-project-goals/2026/roadmap-fast-builds.html | Not on stable |
| `-Zshare-generics` | Nightly flag (it is on by default for debug builds anyway [from memory]) | n/a |
| `debug = "line-tables-only"` / `debug = 0` for deps | Stable profile keys | Set `[profile.dev] debug = "line-tables-only"` and `[profile.dev.package."*"] debug = false`; this often gives large link-time and disk wins |
| `opt-level` for deps | Stable | `[profile.dev.package."*"] opt-level = 1..2` speeds up *test runs* of compute-heavy code (search tables) at a one-time cost. Measure |
| cargo-hakari workspace-hack | Maintained (0.9.3x); claims 20–25%+ cumulative build savings by unifying features https://docs.rs/cargo-hakari/latest/cargo_hakari/about/index.html | Worth measuring: 13 crates × test/non-test feature splits is the case it targets |
| sccache / cargo-chef | Mature | For CI; little local gain once incremental compilation works |
| `cargo build --timings`, `cargo-llvm-lines` | Stable / maintained | First diagnostic step: find which crates sit on the critical path and which generics bloat |
| Big data tables | — | Prefer `include_bytes!`/`include_str!` plus parsing at startup (`LazyLock`), or a build-script-generated **compact** form, over giant `const` arrays of structs. rustc type-checks and const-evaluates every element of a huge array literal, so it is slow to compile [general knowledge, not re-verified] |
| Split large crates | — | Crates on the critical path that change often (daemon, search) should be split so tests depend on a small kernel crate. A sans-IO `acquisition-ratelimit-core` crate with no tokio or reqwest compiles in seconds and its tests run in milliseconds |

---

## G. What is specific to agent-driven development

- **Agents game or erode suites:** Practitioner and preprint reports describe coverage-hunting, "test theater" (tests that confirm code does what it already does), and suites that grow while their signal shrinks. Examples: TechRadar on SlopCodeBench https://www.techradar.com/pro/what-ai-coding-benchmarks-still-miss-about-software-quality ; "high coverage, zero signal" https://origo.prose.sh/high-coverage-zero-signal . (These are preprints and blogs; treat them as directional.)
- **Blind snapshot regeneration:** A book sample on agent engineering warns that running the update flag after introducing a bug turns today's wrong output into tomorrow's expected output. It recommends denying agents write access to snapshot directories, or reviewing them separately. https://s3.amazonaws.com/samples.leanpub.com/secondtimeisabug-sample.pdf ; "Lock the test tree, then read the diff" https://dev.to/gitpy_4124/lock-the-test-tree-then-read-the-diff-4bjc . Your C122 rule ("a golden names the facts a reader must find, so a blind regeneration fails") is a good local answer. Extend it: **a snapshot diff must be explained in the commit message**, and a hook can refuse commits whose snapshot changes do not appear in the message. With insta, `cargo insta review` or `--check` in the gate makes pending snapshots fail rather than auto-accept.
- **Birgitta Böckeler (Thoughtworks), "Maintainability sensors for coding agents"** (27 May 2026): the sensors were linters, the type checker, tests with coverage, and **incremental mutation testing**. Mutation testing found weak spots, but "tells us where assertions are missing, but not whether the existing tests encode the right specification". She suggests property-based testing or specification by example for that. https://martinfowler.com/articles/sensors-for-coding-agents.html ; also "Harness engineering" https://www.martinfowler.com/articles/harness-engineering.html (fetch blocked; claims from search snippets.)
- **"TDD inside the agent loop: theater or actual value?"** (martinfowler.com, Exploring Gen AI): in an informal experiment, agent-run TDD did *not* beat plain agent coding. Mutation scores were the same, and TDD cost 3–8.5× the tokens. The recommendation is to monitor outcomes (mutation testing, static analysis) rather than prescribe the test workflow. https://martinfowler.com/articles/exploring-gen-ai/tdd-in-the-agent-loop.html
- **Simon Willison, Agentic Engineering Patterns:** "first run the tests"; red/green TDD as a short prompt; agentic manual testing. https://simonwillison.net/guides/agentic-engineering-patterns/red-green-tdd/ ; https://simonwillison.net/guides/agentic-engineering-patterns/first-run-the-tests/ ; https://simonwillison.net/guides/agentic-engineering-patterns
- **Anthropic, Claude Code best practices:** give the agent a fast, checkable target (tests or expected I/O); context is the scarce resource. https://code.claude.com/docs/en/best-practices ; https://www.anthropic.com/engineering/claude-code-best-practices
- **Implications for this project:**
  1. **Feedback latency is agent throughput.** Every minute of gate time costs agent turns and context. A ms-level kernel simulation run after every edit gives far more signal per token than a full nextest run.
  2. **Replace "add a test" with "show the property holds"** as the acceptance rule. Good forms: a new data case in an existing table (C153 already leans this way), a new invariant in the simulator, or mutants caught on the diff (`cargo mutants --in-diff`). **Test count should not be a success metric.**
  3. **A test budget per area** (e.g. a cap on test functions or lines per crate, enforced by docs-check). It forces consolidation into data-driven tables and stops accretion. Agents respond well to hard, checkable limits.
  4. **Snapshots are for humans:** each rendered timeline must be legible to the owner, who reviews diffs of pictures and not diffs of assert code.
  5. **Agents are good at writing models and generators.** Property and state-machine tests suit agents, because the spec stays small and reviewable while the coverage is large.

---

## H. Ranked recommendations for this codebase

1. **Extract a sans-IO rate-limit/dispatch kernel** (its own crate: no tokio, no reqwest, no rusqlite): `step(now, event) -> actions`. This enables 2, 3, 4 and 7. Cost: medium (refactor behind the existing C161 transport seam and virtual clock). Risk: hand-written state-machine awkwardness (Firezone critique).
2. **Library-level deterministic simulation of that kernel**: seeded event generator, BUGGIFY-style faults, swarm toggles, always/sometimes invariant checks after every step, seed replay, proptest shrinking. Most invariant 1–3 process tests become properties. Feedback in milliseconds.
3. **Oscilloscope timelines as expect/insta snapshots** of the kernel's trace (lanes × time, buckets, closure). They replace many narrow spec tests with a few readable pictures the owner reviews.
4. **Data-driven `check` per surface** (matklad; datadriven/goldenscript/trycmd): scenario files for the limiter, the query language, the planner and the CLI. Design changes touch one adapter, and adding a case needs no recompile.
5. **Capability types for the choke point and the UA** (`AdmissionPermit` mintable only by the limiter; `PreparedRequest` only via the UA constructor; `Secret` without Serialize). Retire the matching arch-check greps and tests under C154 with "held by type X".
6. **Tiered gate plus test impact:** nextest `rdeps()` filtersets on the changed crates per commit; the full gate pre-push or in a merge queue; nightly long simulations, fuzzing and full mutants; `cargo mutants --in-diff` per change.
7. **Mutation-score-on-diff as the acceptance criterion instead of test count; prune by mutant redundancy.** Record each retirement as C154 "retired X; held by Y".
8. **Re-anchor "Pinned:" to surfaces, not test function names**, so tests can be merged and renamed without governance churn.
9. **Build hygiene:** `--timings` first; `debug = "line-tables-only"`; deps at opt-level 1; measure cargo-hakari; try wild or mold for dev/test links; move large data tables out of const literals; split hot crates.
10. **Fuzz/PBT the query language** (round-trip, no panics) with bolero or cargo-fuzz. Many example-based parser tests can be retired.
11. **Model-check the protocol once** with Stateright (Rust, no new language) or Kani on the kernel. Optional, after 1.
12. **Historical replay:** feed recorded live header sequences from `runs/` into the kernel simulation as regression seeds, instead of writing new incident tests (C153-compatible).

## I. Could not verify / caveats
- martinfowler.com could not be fetched; the Böckeler and TDD-in-agent-loop claims rest on search snippets and secondary summaries.
- Polar Signals' Rust blog post URL: only the tag page and the FOSDEM 2026 talk were found.
- WarpStream, Resonate and RisingWave/madsim DST posts were not checked.
- The Alexis King, Minsky, Bernhardt, Coplien, Ian Cooper, matklad "Unit and Integration Tests", Rust API Guidelines and Swarm Testing URLs are from memory.
- Kani's and Verus's toolchain requirements, and the nightly-only status of Creusot, Prusti and Flux, are from memory.
- Exact latest releases of snapbox, cargo-hakari, goldenfile and bolero (0.13.4 in Jul 2025 is the newest seen) were not confirmed for late 2026.
- The arXiv and other preprint claims about agent-written tests are unreviewed and directional only.
- `cargo-mutants` reporting which test killed a mutant is from memory (not offered, as far as I know).
