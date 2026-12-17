Reviewed by a model of the author's family (Claude Opus), no outside reviewer being installed (C177).

- `roadmap/briefs/pacing-1.md` at `b40ccaa6b`: a builder could start from it, but its first done-when line cannot be met with the drafts as written (finding 1). Fix that and the find-first gap (finding 2) first.

Findings, most severe first:

1. **Inputs, the C1 draft, against Done when line 1.** The drafted C1 has seven clauses. `tools/bothy.py check` allows six (`CLAUSE_LIMIT = 6`), and `decisions/shape-baseline.tsv` has no C1 row, so `bothy.py check` fails on the drafts commit. Reading: I ran bothy's own `clauses()` on the current AGENTS.md line, which gives 6. The same function on the line with the draft substituted gives 7, because the added sentence "The pacing crate links the protocol crate alone, and only the daemon links it." is a clause of its own. A builder has to guess how to rewrite the owner's draft. Smallest change: draft it as one sentence with the transport's, for example "The transport crate alone links an HTTP client and the pacing crate the protocol crate alone, and only the daemon links either." That keeps six clauses, and the brief should say it was checked with `bothy.py check`. — changes what gets built

2. **Inputs, the last draft ("A *Pinned* that names `limiter.rs` follows the file"), against Done when line 1.** No *Pinned* in the registry names `limiter.rs`. The one registry line that does is C19's retired *Held by* (`decisions/network.md`, `crates/acquisition-daemon/src/ratelimit/limiter.rs`). bothy requires each file a retired line names to exist and to cite its id. If that line moves in the drafts commit, `bothy.py check` fails there, because the file does not exist yet. The same goes for a ticked path to the new crate in `network.md`'s intro ("a path the registry names exists"). Reading: `git grep -n limiter -- decisions` at `b40ccaa6b`. Smallest change: say "C19's *Held by* and any intro path under `crates/acquisition-pacing` change in the code's commit, not the drafts'". Also say whether the intro names the crate by a ticked path or by its bare name. — changes what gets built

3. **Find first, the second command (`limiter::|policy::|use super::\*`).** It does not find the callers of what moves. At `b40ccaa6b`:
   - It prints the two `pub use` lines in `ratelimit.rs` and about 25 unrelated `use super::*` globs.
   - It misses every caller that reaches the moved items through `crate::ratelimit::` or `crate::ladder::`. Among them are the `Policy::from_headers` callers that decision 3 turns into a trait method (`choke.rs`, `daemon/tests/harness.rs`).
   - It misses `Lane::alone` (`#[cfg(test)]` in `ladder.rs`, called from `daemon/tests/list.rs`, `daemon/tests/quote.rs` and `src/tests/ladder.rs`), which cannot stay `cfg(test)` across a crate boundary.
   - It misses the `Lane { key, routes }` literals in `daemon/tests/idle.rs` and `daemon/tests/quote.rs`, which need `Lane`'s fields to be `pub`.
   - It misses `#[cfg(test)] impl Limiter` (`observe`).

   Decision 2 opens only "what spec.rs reaches", so the builder has to guess for the items above. Smallest change: replace the command with `git grep -n -E 'from_headers|ladder::(Lane|ASK_AGAIN)|\bLane( \{|::alone)|cfg\(test\)' -- crates/acquisition-daemon/src`. Also widen decision 2 from "what spec.rs reaches" to "what a daemon test reaches". — changes what gets built

4. **Decisions, 2.** The doc line it asks for "names pacing-3". AGENTS.md ("History") says code and its comments point at a ruling, a claim, an issue or a cited text, never at a step. Reading: AGENTS.md, "Where things live", History. Smallest change: the doc line names #594. — changes what gets built

5. **Done when, line 2.** It holds unchanged only `ratelimit/tests` and `daemon/tests`. The daemon's other test homes are left out: `crates/acquisition-daemon/src/tests/` (where `ladder.rs` calls `Lane::alone` and `.observe(`) and `crates/acquisition-daemon/tests/`. So "nothing a test meets changes" can be missed while the line passes. Reading: `git grep -n -E 'Lane::alone|\.observe\(' -- crates/acquisition-daemon/src/tests`. Smallest change: name `crates/acquisition-daemon/src` (every `tests/` under it) and `crates/acquisition-daemon/tests`. — changes what gets built

6. **Done when, as a whole.** Every line can be met while the goal's "that the daemon alone links" goes unenforced. Decision 5 asks for check 5's new edges, but no line checks they exist. The gate and both breaker suites still pass if the builder adds none. It is also possible to leave a copy of `limiter.rs` in the daemon. Smallest change: add a line that check 5 has an `only_self acquisition-pacing … acquisition-daemon` row and a `forbid` row that refuses a runtime, an HTTP crate and every member but the protocol crate. Add another line that `crates/acquisition-daemon/src/ratelimit/limiter.rs` no longer exists. — changes what gets built

7. **Find first, the first command.** It is scoped to `tools .cargo .github decisions AGENTS.md docs`, so it misses three doc comments that name the moved path:
   - `crates/acquisition-daemon/src/daemon/routes.rs:16`
   - `crates/acquisition-protocol/src/status.rs:4`
   - `crates/acquisition-daemon/src/ratelimit/tests/spec.rs:2326`. Done-when line 2 forbids touching this one, so it stays pointing at a file that is gone.

   It also misses the place that must gain the new crate rather than lose a path: `.cargo/mutants.toml`'s `examine_globs`, whose `ratelimit/*.rs` the regex does not match. Smallest change: drop the scope (`-- . ':!audits' ':!roadmap'`), add `examine_globs` by name, and say that spec.rs's comment is let stand under line 2. — wording

8. **Goal and Done when, the measurement.** The goal's reason is the daemon test loop. The one number measured is a build of the new crate alone, which no loop in this step runs and which is compared with nothing. It cannot show the step's benefit or a regression. Smallest change: say it is pacing-3's baseline and not evidence for this step. Or also time the same touch-and-build of `-p acquisition-daemon` at the base, and say whether the build is incremental. — wording

9. **Not in scope.** A builder will be drawn into two things:
   - whether the new rules crate takes C47's `deny(clippy::unwrap_used, clippy::expect_used)`, as the protocol, store and plan crates do (the moved files have no `unwrap` today);
   - the already-stale `bucket_for` comments in `tools/tracer-verify.py`, which the first command will surface.

   Smallest change: one line each saying whether they are in or out. — wording

10. **Intro (branch).** The brief builds on "the session's branch", which departs from C171's "straight to `main`, no branch". The reason, that C1 is a boundary in the owner's class (C170), is implied but not written. Nothing says where the push goes. Smallest change: one sentence saying the step pushes to the branch, never to `main`, until he accepts the drafts. — wording

What I did not check, and why:
- I did not build or run anything, so the gate, `cargo tree`, the breakers and the clause count of the C15 and daemon.md drafts are unverified. The C15 draft has no text to count. The current C15 has 4 clauses.
- I did not read the PoC's patch line by line against the tree. Finding 3's sites came from `git grep` at `b40ccaa6b`.
- I did not check whether `tools/gate.sh`'s `features` and `tree` stages, or `deny.toml`/`about.toml`, need a row for a new member.
- I did not open #594 itself.

Form:
- Decision 2's "no line but a `use` line" and line 2 of the done-when say the same thing twice, and only the done-when names directories. One home would have avoided finding 5.
- The prompt's step 4 asks whether commands find what they are for. A draft that breaks a registry check (finding 1) is not a wrong command, so it fits none of the prompt's steps well.
