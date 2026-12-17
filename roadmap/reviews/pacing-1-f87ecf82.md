This review was made by a model of the author's family (a Claude model, Opus 5.5); no outside reviewer is installed on this machine (C177).

- **Range 83e529e54^..f87ecf829 against `roadmap/briefs/pacing-1.md`.** The done-when holds as far as I could read and run it. The move changes no behaviour I can find. Not verified: the full gate, `tools/arch-check-breakers.sh` and `tools/mutants-compare-breakers.sh`. The message claims them; I did not run them.

## What I verified, and how

- **The moved code is unchanged.** `git diff -M` of `ratelimit/limiter.rs` against `acquisition-pacing/src/limiter.rs` shows only these hunks:
  - visibility (`pub(crate)`/`pub(super)` to `pub`);
  - the "pub for the daemon's tests alone" doc lines;
  - `#[cfg(test)]` dropped from the `observe` impl;
  - `crate::ladder::{Lane, ASK_AGAIN}` changed to local names;
  - `ASK_AGAIN` (same 1 s) and `Lane` with `alone` moved in from `ladder.rs`, with the same derives and fields.
- **The split of `policy.rs` loses and changes no body.** I diffed the old `policy.rs` against each half, function by function. Every body is byte-identical. Only module and doc text changed, plus `from_headers`, which became the `PolicyFromHeaders` trait with an identical body. Nothing was lost or duplicated.
- **The daemon's tests changed by two `use` lines only.** Checked with the brief's `git diff` command.
- **Visibility is within decision 2:**
  - Production calls need `admit`, `lane_of`, `in_flight`, `hand_off`, `heard`, `end`, `lane`, `SendId`, `Admission` and `Lane`.
  - Tests read `policies` (spec.rs:1613, :1624), `PolicyState.policy`, `.since` and `.raw` (spec.rs:1593–1626), `issue` (spec.rs:816…), `observe` and `Lane::alone`.
  - `Since` must be `pub` because `PolicyState.since` is `pub`; its fields stay private.
  - `policy_state_key` and `policy_name_of` stay `pub(crate)` and have no outside caller.
- **No production path reaches `Limiter::observe`.** Its only caller outside tests' files is `ChokePoint::opened` (choke.rs:829), which is `#[cfg(test)]`. `Lane::alone` is called from test files only.
- **The re-export does not widen what a frontend or the protocol can reach.** `pub use acquisition_pacing::*` sits in the daemon's `pub mod ratelimit`. It reaches no frontend and not the protocol: no `Cargo.toml` but the daemon's names `acquisition-pacing` or `acquisition-daemon`, and the `only_self` rows refuse both. C1, C2 and C12 hold.
- **Ran in a scratch copy (`git archive f87ecf829`):**
  - `cargo tree -p acquisition-pacing -e normal --depth 1` names the protocol crate, serde and serde_json only.
  - `cargo clippy -p acquisition-pacing -- -D warnings` is clean.
  - `RUSTDOCFLAGS=-D warnings cargo doc -p acquisition-pacing` is clean.
  - `tools/arch-check.sh` passes, including check 11 at the new `LIMITER` path and check 16 placing `limiter.rs:592:23`.
  - `python3 -I tools/bothy.py check` passes at both 83e529e54 and f87ecf829.
- **Each new check-5 row is what refuses its case** (scratch copy):
  - I added `acquisition-pacing` to the client's Cargo.toml and removed the `only_self acquisition-pacing` row: the check passed. With the row back, it refused "is linked by acquisition-cli acquisition-client acquisition-desktop acquisition-mcp acquisition-verbs".
  - I added `tokio.workspace = true` to the pacing crate and removed the `forbid acquisition-pacing` row: the check passed. With the row back, it refused "links tokio —".
  - Each breaker case's expected text matches what the row prints.
- **The mutation config still points at the right code.**
  - `.cargo/mutants.toml`'s exclusion now names `limiter.rs:592:23`. That is `if id > state.report` in `fn take` (limiter.rs:533), column 23 is the `>`, and it is the same line as old 580.
  - `examine_globs` covers `crates/acquisition-pacing/src/*.rs`.
  - `test_package` (daemon and transport) is right, because the pacing crate has no tests (`cargo test -p acquisition-pacing` runs 0).
  - serde and serde_json take the same workspace features in the pacing crate as in the daemon (`preserve_order`), so a standalone pacing build serializes the same.
- **The registry drafts in 83e529e54 match the brief's text word for word:** C1's two sentences, C15's text and *Pinned*, the table row, and `decisions/daemon.md`'s Not-doing line.
- **The message's counts are right except one** (finding 7). The crate has 1,392 lines (34+914+444) and the daemon loses 1,356 lines.

## Findings

1. **`tools/arch-check.sh:578-579` — P3, changes what gets built.**
   - What is wrong: the row that refuses the pacing crate "every member but the protocol crate" lists today's eleven other members by name. A member added later is not refused. This could be the model crate pacing-2 may add, or any new crate.
   - Failing reading: a new `crates/acquisition-model` linked by the pacing crate passes check 5.
   - Rule for a fix: the refusal should be structural. For example, `no_member` could take an allow-list (`no_member acquisition-pacing <why> acquisition-protocol`), the way `only_self` takes one.
   - Who meets it: the next step that adds a crate. The window's row (`:558-559`) has the same shape, so this is a precedent, not a regression.
   - Verified by reading `forbid`/`no_member` (`:422-490`). I also confirmed in the scratch copy that the row refuses `acquisition-store` today.

2. **`.cargo/mutants.toml:37-46` with check 16 (`tools/arch-check.sh`, the `SHAPE`/`files` lines) — P3, changes what gets built.**
   - What is wrong: the examined files now include two `policy.rs` (`acquisition-daemon/src/ratelimit/policy.rs` and `acquisition-pacing/src/policy.rs`) and two `lib.rs` (transport and pacing). Check 16 places an exclusion by base name (`path.endswith("/" + name)`). Its `SHAPE` admits no `/`, so no exclusion can be written for a mutant in any of these four files. Check 16 refuses it as naming a file that "2 of the files … are called". cargo-mutants' own unanchored `policy\.rs:N:M` would also match both files.
   - Today no exclusion names these files, and the refusal is loud, not silent.
   - Rule for a fix: check 16 accepts a path-suffixed file (`pacing/src/policy\.rs`), or the collision is named in the config's comment.
   - Who meets it: the first weekly run that finds a mutant here which must be excluded.
   - Verified by reading check 16.

3. **`.cargo/mutants.toml:60-64` — P3, wording.**
   - What is wrong: the exclusion's reason still says `ChokePoint::observe` is "the one production caller of `Limiter::heard`". `Limiter::observe` is now compiled into every build and calls `heard` (`acquisition-pacing/src/limiter.rs:774-786`).
   - The reason still holds in substance: `observe` issues a fresh id before its `heard`, so the tie is never met.
   - Rule for a fix: name the caller "in the daemon's production code", or say that `Limiter::observe` issues its own id.
   - Verified by reading.

4. **`AGENTS.md:131` — shape 3, P3, wording.**
   - What is wrong: the daemon's workspace row still holds "daemon, limiter, gate and providers", although the limiter's arithmetic is now the row added beneath it.
   - Rule for a fix: "daemon, choke point, gate and providers", or similar.
   - Who meets it: every session, since this file is always loaded.

5. **`AGENTS.md:176` (C47) — shape 3, P3, wording.**
   - What is wrong: C47 names the store, plan and protocol crates in its text, and those plus the search crate in its *Pinned*. The pacing crate takes the same lint (`acquisition-pacing/src/lib.rs:387`), as the brief's Inputs required, but C47 does not name it.
   - A lint that is not listed is not known to be held. Removing it later would break nothing the registry names.
   - Rule for a fix: a draft beside C1 and C15 adds the pacing crate to C47's text and *Pinned*.
   - Verified by reading.

6. **`AGENTS.md:166` (C1 draft, as the brief gives it) — P3, wording.**
   - What is wrong: "The transport crate alone links an HTTP client and the pacing crate the protocol crate alone" is elliptical. The gapped verb is "alone links", so it can read as "the pacing crate alone links the protocol crate", which is false: most members link it.
   - The commit transcribes the brief faithfully. This is for the owner to weigh when he accepts the draft.
   - Rule for a fix: "…and the pacing crate links no workspace crate but the protocol crate; only the daemon links either."

7. **Commit message of f87ecf829 — shape 1, P3, wording.**
   - What is wrong: it says "the daemon's sources lose 1,356 lines and gain 33". `git diff --numstat` over `crates/acquisition-daemon/src` gives +30. The 33 counts the daemon's `Cargo.toml` (+3), which is not a source file.
   - Nitpick.

8. **`crates/acquisition-pacing/src/lib.rs:1-4` and `AGENTS.md:132` — shape 1, P3, changes what gets built if taken.**
   - What is wrong: "every instant is the caller's" is true today (`git grep 'Instant::now|SystemTime' -- crates/acquisition-pacing` is empty), but nothing pins it. The window's identical property has a clock grep in check 5 (`tools/arch-check.sh:674`).
   - Rule for a fix: extend that grep to `crates/acquisition-pacing/src`, or accept the claim as unpinned.

## Cases the brief accepts

- **`Limiter::observe`, `Limiter::issue` and `Lane::alone` are `pub` and compiled into production** (decision 2, C84). `observe` records a send with no start the spacing reads, so a future production call would bypass invariant 1's 200 ms spacing. The brief does not state that cost. It is not new, though: `issue` was already callable from the choke point's module before. The narrowing is pacing-3's. Not a finding.
- **`tools/tracer-verify.py:27,90` still names `ratelimit/limiter.rs`'s `bucket_for`.** The brief's Not in scope names this exactly.
- **`ratelimit/tests/spec.rs:2327`'s comment naming the old path** is let stand by the brief.
- **`.github/workflows/weekly.yml:9-11`'s counts (427, 752) were not retaken.** `observe`'s mutants now join the scope. The message says this was not measured.
- **The pacing crate has no tests of its own** (decision 6). The daemon's and transport's tests judge its mutants.

## What I did not check, and why

- I did not run the gate, the daemon's build or tests, `tools/arch-check-breakers.sh`, `tools/mutants-compare-breakers.sh`, `tools/docs-check.sh` or cargo-mutants. A daemon build in a copy is a whole-workspace cost, and the scratch copy has no git history, which docs-check needs.
- I did not check the timing baseline.
- I did not check the first-gate flake the message reports (the CLI's `a_status_with_closures_says_each_and_that_nothing_opens_it` read `connections: 2`). It is unrelated to this diff, but a flaky gate test deserves an issue, and the message names none.
- I did not check that `forbid` matches a renamed dependency by its package name and not its alias. This would only matter if someone wrote a runtime under an alias. The window's row shares the shape.

## Nitpicks for unlikely cases

Findings 2, 6, 7 and 8.

## On the brief and this prompt

- Decision 2 should state what opening `observe` costs (a production-compiled path that sends without a spacing start), so that pacing-3's narrowing has a reason on record.
- `tools/mutants-compare.py:154` keys each mutant by its full file path. The first weekly comparison across this commit will therefore pair none of the moved mutants: they will show as removals and additions, and a survivor in moved code will show as "added" rather than a baseline survivor. A line in the brief or the message, saying who reads that comparison, would save a misreading.
