This review was made by a model of the author's family (a Claude model, Opus 5.5). No outside reviewer is installed on this machine (C177).

- **5387cc033, the fix round answering `roadmap/reviews/pacing-1-f87ecf82.md`.** Its done-when holds in substance.
  - Findings 1, 3, 4 and 5 are taken. Each one's text is true of the code.
  - The four reasons for not taking findings 2, 6, 7 and 8 are sound. Finding 8's reason is the weakest of them.
  - The new allow-list in `no_member` is correct. Every case I staged showed it refusing everything the old row refused, and more.
  - The fix opens no fault in the code. One fault is in its pin: the new breaker case is green for a reason other than the fix (finding 1).
  - Not verified: the gate.

## What I verified, and how

I worked in a scratch copy (`git archive 5387cc033`). In it I ran `tools/arch-check.sh`, staged edits in fresh copies, and ran `tools/arch-check-breakers.sh` and `python3 -I tools/bothy.py check`. I built nothing.

- **The clean tree passes check 5**, with exit 0. Its summary reads "pacing ∌ runtime/HTTP/members but the protocol".
- **The allow-list reads ids, as `only_self`'s does.** Each allowed name is passed to `named`, then turned into an id by `member_id` (`tools/arch-check.sh:482-483`). It is then compared against the dep id `$di` of the closure rows. This mirrors `only_self`, which compares `$mi` (`:463-477`).
- **A misspelt allowed name is refused, and so is a name that is not a member.** `named` exits 1 before any rule runs:
  - `acquisition-protocl` gave "EDGE the dependency table has no row for acquisition-protocl — the graph was not read".
  - `serde` gave the same message for serde.
- **"At any depth" still means what it says when an allowed member itself links another member.** The allow-list exempts only the named member's id, not what that member reaches.
  - I staged the protocol crate linking a new member (`acquisition-helper`).
  - The pacing row refused it: "links acquisition-helper", path `acquisition-pacing → acquisition-protocol → acquisition-helper`.
  - The protocol crate's `allow` row refused it separately.
- **The existing callers behave as before.** These are `no_member acquisition-loopback` (`:553`) and `no_member acquisition-transport` (`:572`), both called with no allowed names.
  - With no names, `allowed` is `' '`, so `$allowed != *" $di "*` holds for every non-empty id.
  - `shift 2` on exactly two arguments is safe.
  - Both rows pass the clean tree.
- **Dev edges are treated the same by `forbid` and `no_member`.** The closure reader (`:226-243`) seeds each member's walk with all of its direct edges, dev included, and expands further only by normal and build edges. `forbid`'s direct check reads `direct_rows`, which carries every kind. So both helpers see a member's own dev edge.
  - `acquisition-store` as a pacing `[dependencies]`, `[dev-dependencies]` and `[build-dependencies]` entry: each refused, "acquisition-pacing links acquisition-store — the pacing crate links the protocol crate alone, and no other workspace crate (C1)".
  - A new member as a pacing dev-dependency: refused by the new row. With the old row restored it passed, as did the same member as a normal dependency. The new row is strictly wider than the old one.
- **Runtimes and HTTP crates are still refused** by the separate `forbid` row (`:581`), which is unchanged in kind. Its names are `reqwest tokio axum hyper`, the same four as the old row. `http_only_through` covers other HTTP clients for every member.
- **The old row named twelve members.** I counted them from the diff. The message's "twelve" is right; the first review's "eleven" was not.
- **The breaker case would fail if the allow-list code were removed, or the row deleted.**
  - Allow-list condition removed: the clean tree is refused ("links acquisition-protocol"), so the suite's `clean tree` case fails. The store edge then prints "links acquisition-protocol acquisition-store", which does not contain the case's pattern.
  - `no_member acquisition-pacing` row deleted: the store edge passes check 5, so the case fails.
  - It would *not* fail against the old enumerated row (finding 1).
- **`.cargo/mutants.toml:62-66` is true of the code.**
  - `Limiter::heard`'s callers outside test files are two:
    - `ChokePoint::observe` (`choke.rs:779`), which every answered send reaches;
    - `Limiter::observe` (`acquisition-pacing/src/limiter.rs:783`).
  - `Limiter::observe`'s only caller outside test files is `ChokePoint::opened` (`choke.rs:829-838`), which is `#[cfg(test)]`.
  - So "the one caller of `Limiter::heard` a production path reaches" is exact. `Limiter::observe` issues its own id before `heard`, so the tie is not met there either.
- **The two `AGENTS.md` edits are true.**
  - `:131`: the daemon's crate doc (`acquisition-daemon/src/lib.rs:1-4`) says it holds "the choke point in front of the header-driven rate limiter … the limiter itself is the pacing crate's".
  - `:176`: all five crates named in C47's *Pinned* carry `#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]`. Pacing's is `lib.rs:20`.
  - `python3 -I tools/bothy.py check` runs in the copy without git and passes: "178 decisions … every Pinned names at most three files …". It prints one note, that no module doc names `decisions/ci.md` or `decisions/process.md`, which this commit does not touch.
- **The not-taken reason for finding 2 is true.** Check 16 refuses a bare name shared by two examined files (`tools/arch-check.sh:1311-1313`). The three exclusions place, since check 16 is ok in the clean run.
- **`tools/arch-check-breakers.sh`, run whole in a separate copy:** "208 ok, 0 failed", exit 0. This matches the message, and the new case is among them.

## Findings

1. **`tools/arch-check-breakers.sh:255` — shape 2, P3, changes what gets built.**
   - What is wrong: the new case stages the pacing crate linking `acquisition-store`, which the old enumerated row refused with the same words. The case is green whether the row is an allow-list or the list of twelve names it replaced. The fault the fix names, a member added later and not refused, is not staged.
   - Failing reading: I restored the old `forbid acquisition-pacing … acquisition-store …` row in a copy and staged the store edge. Check 5 printed "EDGE acquisition-pacing links acquisition-store — …", which contains the case's pattern, so the case passes against the code the round replaced.
   - Staged instead with a new member (`helper ''` then `adddep crates/acquisition-pacing/Cargo.toml 'acquisition-helper = { path = "../acquisition-helper" }'`): the old row passed (exit 0) and the new one refused "acquisition-pacing links acquisition-helper".
   - Rule for a fix: the case stages a member no row names. The suite already has the helper for this: `member_links_helper acquisition-pacing ''`, pattern `'acquisition-pacing     links acquisition-helper'`. It replaces the store case or joins it.
   - Who meets it: only the next edit that narrows the row back to names. That is exactly the edit the case exists to catch.

2. **`tools/arch-check.sh:5-32` (check 5's header) and `tools/arch-check-breakers.sh:27-30` (the breakers' header) — shape 3, P3, wording.**
   - What is wrong in `arch-check.sh`: the header lists every edge family check 5 holds. It names the transport crate's, the listener's and the window's, but not the pacing crate's three rows: links the protocol crate alone, no runtime or HTTP crate, linked by the daemon alone.
   - This gap predates the round; the step added the rows without the header, and the first review did not name it. The fix round reworked these rows and left the header that should describe them.
   - What is wrong in the breakers' header: it lists "a member but the daemon linking the pacing crate, and a runtime in it" but not the new case of the pacing crate linking another member.
   - Rule for a fix: one clause in each header, beside the transport crate's.
   - Who meets it: a session reading the check to learn its rows.

3. **`tools/arch-check.sh:558-560` (the window's row) — shape 3, P3, changes what gets built if taken.**
   - What is wrong: the first review named the window's row as the same shape as finding 1, "a precedent, not a regression". The fix round gave `no_member` an allow-list and used it for the pacing crate alone. The message neither takes the window's row nor names it as not taken.
   - The window's row still lists eight names. Its words "link the search and the store alone" are not held: a new member linked by the window crate passes check 5.
   - Note for whoever takes it: with "at any depth" semantics, the window's allow-list must name `acquisition-search acquisition-store acquisition-plan acquisition-protocol`. The search crate links the planner, which links the protocol crate (`acquisition-search/Cargo.toml:15-16`), so naming only search and store would refuse the clean tree.
   - Rule for a fix: take the row onto `no_member` with that list, or add a "not taken" line with its reason.
   - Who meets it: the next step that adds a crate.

4. **`tools/arch-check.sh:1313` (check 16's refusal), behind the not-taken reason for the first review's finding 2 — shape 4, P3, wording.**
   - What is wrong: the reason leans on "the check refuses an ambiguous name aloud". The refusal says what is wrong ("names policy.rs, which 2 of the files `examine_globs` examines are called: the check places an exclusion in one file (C200)") but not what to do.
   - `SHAPE` (`:1267`) admits no `/`, so the only remedy is to change check 16. The worker who meets this, after a weekly run's survivor in `acquisition-pacing/src/policy.rs` or `lib.rs`, is told nothing about that.
   - Rule for a fix: the refusal names the remedy (a path-suffixed file in the pattern, which check 16 must learn), or the config's comment above `exclude_re` names the four colliding files.
   - Who meets it: the first equivalent mutant in one of the four files.

5. **`AGENTS.md:176` (C47) — P3, wording.**
   - What is wrong: the first review's rule was the pacing crate in C47's text *and* *Pinned*. The round added it to *Pinned* only, so the text still says "the store, plan and protocol crates deny `unwrap` and `expect`".
   - The search crate already stood in *Pinned* without the text, so this follows a precedent and is not false: a narrower text is not a wrong one.
   - Rule for a fix: the text names the crates its *Pinned* names, or the owner leaves it when he accepts the drafts.
   - Nitpick.

6. **The not-taken reason for the first review's finding 8 (commit message) — shape 1, P3, wording.**
   - What is wrong: "pacing-3's simulation reruns a seed to the same trace, which a clock would break" is wider than its evidence.
   - A clock read that does not move a decision the trace records, for example in a view (`statuses`, `project`) or a debug path, leaves every seed's trace equal.
   - Until pacing-3 lands, nothing holds the claim in `acquisition-pacing/src/lib.rs:1-4` and `AGENTS.md:132`.
   - The cheaper pin exists beside it: the window's clock grep (`tools/arch-check.sh:675`) with a second directory.
   - The reason is defensible as "accepted as unpinned until pacing-3". It should say that rather than claim the simulation holds it.
   - Nitpick.

7. **`tools/arch-check.sh:461-462` — P3, wording.**
   - What is wrong: "The transport edges' helpers (`only_self`'s allow-list, `no_member`, `linked_only_by`)" still names one allow-list. `no_member` now has one too, and it serves the listener and the pacing crate besides the transport crate.
   - What it says is still true: every one of them identifies a package by its id.
   - Nitpick.

8. **`tools/arch-check-breakers.sh:255` — P3, wording.**
   - What is wrong: the case's name is padded two columns wider than its neighbours, so its `refuse` column does not line up.
   - Cosmetic.

## Cases the brief accepts

- **C1's elliptical draft (the first review's finding 6).** It is the brief's draft, and it is the owner's to reword under C170, since the step stays on its branch. The reason is sound.
- **The 33-versus-30 line count (the first review's finding 7).** It is corrected in the message, which is the only place it could be.
- **The C47 and workspace-table edits are drafts for the owner** to accept with pacing-1's, on the branch, per the brief's opening paragraph. They land after the code rather than "in a commit before the code", as the brief's first done-when line asks of its drafts. Neither is a ruling's property, so I count no finding.

## What I did not check, and why

- **The gate, `tools/docs-check.sh` and `tools/mutants-compare-breakers.sh`:** not run. The copy has no git history and builds nothing. docs-check needs git, per the first review, so the AGENTS.md table's and the 18-entry cap's checks are not verified here. `bothy.py check` did run.
- **cargo-mutants:** not run, so whether the reworded exclusion still names a surviving mutant is not verified. Check 16 placing it is verified.
- **Whether any test in `spec.rs` calls `Limiter::heard` twice with one id**, which would make the tie reachable under test: not checked. It predates this round, and the reason's claim is scoped to production paths.

## Nitpicks for cases unlikely in practice

Findings 5, 6, 7 and 8.

## On the prompt

- The prompt's question "the old `forbid` row named members and the new `no_member` row may treat a dev edge differently" is answered by the closure reader's first hop, which takes dev edges. It might be worth one line in `no_member`'s comment ("its own dev edges included"), since `forbid`'s says "in any section" and `no_member`'s says nothing.
