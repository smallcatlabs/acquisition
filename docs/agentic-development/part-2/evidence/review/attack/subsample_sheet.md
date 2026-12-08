## Item 002

*The work under review (its commit's subject line):* roadmap: the C135 round's ledger row, Do 2 to 4 built, review pending

*Round:* first review of this piece of work

*The finding:*

- **[P?] [start.rs:759]: Restore resurrects access tokens already rejected with 401.** Rejection clears only the live session (`daemon.rs:639`), leaving the newly persisted access token untouched. Concrete sequence: save `at-kept` with an hour remaining, receive a 401 carrying it, stop before another lookup refreshes, then restart; restore installs `at-kept`, and the next job sends the rejected bearer again, violating the dead-bearer rule. Persist token-specific invalidation, ordered against saves already in flight, and have restore discard that access token while retaining the refresh token; extend the existing rejection tests across restart.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 004

*The work under review (its commit's subject line):* answer facts: a count of none says which none and what to do (seat fix round 3, run 2 cli fault 14)

*Round:* first review of this piece of work

*The finding:*

- **[P?] [plan_cmd.rs:798], shape 3:** The audit renderer still prints frozen listing ages without naming their clock. For a saved plan made two hours ago over a listing 53 seconds older, `refresh --plan=FILE --expand` still says `stash listing 53s old`, with no plan age. This meets a persisted plan envelope. Apply the same “before the plan; plan made … ago” rule to the audit basis and pin that rendering. Removing the default header suffix itself loses nothing: its age remains in the facts line.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 011

*The work under review (its commit's subject line):* mcp: the instructions' daemon line names the tools that need one (#84, rule 5)

*Round:* first review of this piece of work

*The finding:*

- **[P?] crates/acquisition-mcp/src/main.rs:928 — shape 3:** The command table omits flags emitted by the shared command producer, leaving some recovery instructions untranslated. Calling `show` with a removed tab’s id produces a `not_an_item` refusal whose reading includes `--membership all`, without its MCP spelling; `Request::command` can also emit `--trade`. Add mappings to `scope.membership` and `query.trade`, and extend the sweep to those refusal shapes.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 014

*The work under review (its commit's subject line):* daemon: a probe's line and GGG's policy and rule names reach the log as labels (daemon-safety review 3)

*Round:* a later review, after a fix

*The finding:*

1. **[P?] crates/acquisition-daemon/src/ratelimit/policy.rs:311 — shapes 1, 3:** The shared renderer still prints an over-cap `Retry-After` verbatim, including values that never parsed as numbers. Concrete upstream input: a successful HEAD with valid policy headers and `Retry-After: 18446744073709551616000123456789` writes that entire string through the newly changed HEAD logger; an echoed numeric credential therefore escapes the stated rule against upstream text accepted merely by shape. Smallest fix: make `RetryAfter::OverCap` display fixed words without `raw`, retain the original in diagnostic evidence, and pin the overflow-length header case against the whole log.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 017

*The work under review (its commit's subject line):* store: a store error no verb words reaches a user as the file they know, and what to do next (#234)

*Round:* first review of this piece of work

*The finding:*

- **P? — `crates/acquisition-store/src/annotations.rs:675`, shape 4.** The `Db`, `Io`, and `Json` fallbacks still provide no next action. A valid price or policy write against a persisted file containing non-SQLite bytes ends with “could not be read or written: file is not a database”; no frontend adds recovery advice. Give these fallbacks a shared, actionable recovery sentence and pin a non-busy refusal.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 019

*The work under review (its commit's subject line):* tools: mutants-compare.py reads a run whole or refuses it (t5-r6, the review's finding)

*Round:* a later review, after a fix

*The finding:*

- **[P?] [tools/mutants-compare.py:75], shape 1:** The commit claims the finding is pinned, but adds only implementation checks and no test exercising them. The affected input is persisted cargo-mutants artifacts: a missing shard or an otherwise consistent shard with null or absent `end_time`. Both are now refused by inspection, but removing either guard has no regression test to catch it. Add one table-driven self-test covering complete, missing, extra and unended shards, and run it in the gate or CI.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 020

*The work under review (its commit's subject line):* roadmap: the drafted ruling for acq store prune, ahead of 3.30 (#43)

*Round:* first review of this piece of work

*The finding:*

- **[P?] roadmap/briefs/43-prune-ruling.md:55 — Shape 1: stable upstream item ids alone do not imply migration produces moves instead of removals.** Refreshing an emptied old-league location before fetching Standard produces `removed` and subsequently `moved`; omitting Standard coverage provides no destination observation. Character items can also change league through their listing-owned character coordinate without `ingest_item` producing a move. Consequently, the first post-launch refresh need not answer both questions or justify delaying prune. Qualify the recommendation by coverage and observation order, and name the observations needed; keep both upstream questions open.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 026

*The work under review (its commit's subject line):* roadmap: step 1's last round landed, where its module privacy and check 13 went; the re-export rule for review (#160)

*Round:* first review of this piece of work

*The finding:*

- **[P?] [tools/arch-check.sh:209] — shape 1.** The reverse-edge reader discards package ids, allowing a different package named `acquisition-transport` to link reqwest. Concrete repository input—not client, persisted or upstream input—is a daemon dependency aliased as `transport_bridge`, pointing to an external `acquisition-transport` at another version whose library re-exports reqwest. Its normal edge becomes the same `normal acquisition-transport` row as the legitimate crate’s and is deduplicated; the other guards permit the daemon’s dependency. This provides a second client without changing the reviewed transport crate’s API. Retain source package ids, allow only the actual workspace transport’s id (and daemon’s id for dev edges), and add this case to the existing breakers.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 027

*The work under review (its commit's subject line):* (commit no longer in history)

*Round:* first review of this piece of work

*The finding:*

- **P? — tools/arch-check.sh:1208 — shapes 1, 10.** The export check loses declaration context across lines except for functions, traits and enums, so retiring the review row removes coverage it still needs. Concrete source input: `pub use {\n    reqwest::Client,\n};` passes this reader because `pub use` and `reqwest` occur on different lines; multiline aliases and field types have the same cause. A fix must inspect complete declarations regardless of wrapping, with breakers for those forms, or retain review coverage for them.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 030

*The work under review (its commit's subject line):* cli tests: the browser-driven check, the count's rule and the picker's, in the gate

*Round:* first review of this piece of work

*The finding:*

- **P? — [REVIEW-CHECKLIST.md:120], shapes 1 and 10:** The retirement claims that the tests hold the count’s writes to its own outputs, but both tests inspect only `matched`. A regression selecting `undecided` through `document.querySelector(...)` instead of `form.querySelector(...)` would write another form’s undecided count and visibility while satisfying every new assertion. This concerns presentation of the seeded persisted facts, not malformed client or upstream input. Smallest fix: retain the undecided-output isolation clause in the checklist; alternatively, test distinct undecided counts and visibility across forms.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 031

*The work under review (its commit's subject line):* audits: desktop-spike's rig and its bar, before any judged run

*Round:* first review of this piece of work

*The finding:*

- **[mark removed]** The content policy blocks the inline styles used to indent the tree. Opening a folder from the persisted listing produces nested rows whose `style="padding-left:…"` attributes are refused by `style-src 'self'`, leaving the hierarchy visually flat. Apply indentation through permitted styling while preserving the policy.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 033

*The work under review (its commit's subject line):* roadmap 2a build fix 2: a parent's failed children, gathered once

*Round:* first review of this piece of work

*The finding:*

1. **P? — [jobs.rs:294], shape 1:** child-read failures become the unsupported claim “no result retained for this job.” **Failing input:** parent 4 and failed child 7 are retained, but the daemon stops after returning the parent and before answering the child request; the document reports missing retention instead of the connection failure. The disk reader shares this cause at [jobs.rs:390], swallowing decode and database errors. **Smallest fix:** reserve that sentence for confirmed absence; otherwise retain the child’s handle and report that its result could not be read, with the underlying cause.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 034

*The work under review (its commit's subject line):* process-470: the cold review answered by removing the writer — the road keeps numbers alone, and the tool prints them with their titles

*Round:* a later review, after a fix

*The finding:*

- **[mark removed]** With `GH_REPO` set to a fork that also has an open `#410`, the command prints the fork’s title and labels beside Acquisition’s persisted `#410` and exits successfully. Bind the lookup to `smallcatlabs/acquisition` and pin the overlapping-number case.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 036

*The work under review (its commit's subject line):* values-1: the gate's two faults: the tree's re-export on one line each, and sum's definition ends where a pattern finds it

*Round:* first review of this piece of work

*The finding:*

5. **P? — [counts.rs:429](crates/acquisition-search/src/counts.rs#L429).** The new range of per-item values reaches an unchecked addition in `--sum`. For example, with a stored price amount of `10⁹`, the term `1000000000*sum(1000000000*price.amount)` contributes `10²⁷`. Ten such terms per item over 20,000 matching items give a bucket of `2 × 10³⁸` units. Every item fits, but the bucket panics with overflow checks or wraps without them. Check accumulation for both complete values and readable subtotals, and report a bucket that exceeds the supported range.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 038

*The work under review (its commit's subject line):* (commit no longer in history)

*Round:* first review of this piece of work

*The finding:*

- **P? — tools/arch-check.sh:1192 — shapes 1, 10.** The timer check misses ordinary deadline APIs while claiming that the transport sets no timer. Concrete source input: `tokio::time::timeout_at(deadline, builder.send()).await` matches neither this regex nor the daemon-only timer check, so adding Tokio as a transport dependency permits an independent send deadline without this refusal. A fix must cover the timer family, including `timeout_at`, `sleep_until` and `interval_at`, and pin those spellings, or retain the retired row’s timer review requirement.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 039

*The work under review (its commit's subject line):* saved search: user.db, the verbs, `acq saved` and `acq search --saved`

*Round:* first review of this piece of work

*The finding:*

4. **[P?] crates/acquisition-cli/src/saved_cmd.rs:207 — shape 6: printed run commands discard the selected account.** With Alice and Bob known and `ACQ_ACCOUNT` unset, `acq --account Alice saved show ID` prints `acq search --saved ID`, which fails as `ambiguous_account`; write receipts repeat the omission at line 265. Pass the caller’s account into both text renderers and replay their printed commands with two accounts known.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 040

*The work under review (its commit's subject line):* README: three sentences narrowed to what the tool does (league seat fault 10)

*Round:* first review of this piece of work

*The finding:*

- **P? — [plan_cmd.rs:540], shape 6:** Plan-derived commands prefer a historical account name over its stable UUID. **Input:** a saved plan for `Old#1`, followed by an account rename where the index retains only `New#1` with the same UUID. Rendering that valid plan prints `--account 'Old#1'`, which cannot resolve; applying it explicitly by UUID can succeed but print the same broken continuation. **Smallest fix:** use `account_uuid` for plan-derived commands and pin a saved-plan rename case.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 041

*The work under review (its commit's subject line):* protocol, daemon, verbs: a failed job says its kind and offers the way on

*Round:* first review of this piece of work

*The finding:*

- **P? — [daemon.rs:1740]:** The new account-index read runs synchronously inside submit, quote, and auth-check request tasks, outside the blocking credentials path required by C148. Concurrent client requests with unmatched selectors can occupy runtime workers in stalled filesystem reads, preventing unrelated requests and dispatch from progressing. Move this lookup through the existing counted blocking path under the credentials lock, with the session decision checked there.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 042

*The work under review (its commit's subject line):* digest, docs-check, no_ids: back to their fc7a98f7 form

*Round:* a later review, after a fix

*The finding:*

- **[P?] crates/acquisition-search/tests/build_name.rs:32 — shape 2:** The tests still call `digest_under` directly, bypassing the Cargo invalidation boundary the prior finding named. For build-source input, restoring the faulty per-file watches would leave these fixture tests green while a warm build overlooks a newly added `src/leftover.rs.orig`. Smallest fix: add a gated regression that warms a scratch Cargo build, adds the file without modifying existing inputs, and requires the next build to refuse it.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 043

*The work under review (its commit's subject line):* search: the module docs hold mechanism and cite the registry by id (#65)

*Round:* first review of this piece of work

*The finding:*

5. **P? — `crates/acquisition-plan/src/lib.rs:149`, shape 1:** The rewritten empty-stub description omits the requirement that the store also holds no items there. **Persisted input:** a stale map substash with `metadata.items = 0` and `item_count = 1` is fetched, because `is_empty_substash` requires both counts to be zero. Add that condition.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 049

*The work under review (its commit's subject line):* tests: ten tasks counted through both doors, one golden the reader's journal

*Round:* first review of this piece of work

*The finding:*

- **P? — [counted_tasks.rs:601], shapes 1/2:** Several predicates establish word presence rather than the wanted fact. An MCP answer containing `"sockets":[]` passes task 5 despite losing Kaom’s seeded sockets; similarly, line 423 accepts `poe2` anywhere alongside `undecided` about a pc item. These share one cause: predicates must associate the requested value or status with its subject in the frontend answer.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 052

*The work under review (its commit's subject line):* mcp: `refresh_plan` takes a `selection` in place of the policy

*Round:* first review of this piece of work

*The finding:*

- **[P?] `crates/acquisition-search/src/describe.rs:674`** — Narrowed answers now remove the previously unconditional `totals` string, violating the rule that JSON changes are additive. Input: `describe({"names":["fields"]})`, or `acq search --describe fields --json`; consumers expecting that string now receive no field. Smallest fix: retain `totals` in existing answers while adding support for requesting it explicitly.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 056

*The work under review (its commit's subject line):* values-1: the gate's two faults: the tree's re-export on one line each, and sum's definition ends where a pattern finds it

*Round:* first review of this piece of work

*The finding:*

1. **P? — [eval.rs:888](crates/acquisition-search/src/eval.rs#L888).** Weighted comparisons convert the exact result to `f64` before testing it. On an item with `ilvl=1`, the client query `sum(100000000*sum(100000000*ilvl), ilvl)=10000000000000000` matches even though the sum is `10000000000000001`. The sort retains the distinction. Compare the bound and the result without losing a unit, and preserve that distinction in the reported value.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 061

*The work under review (its commit's subject line):* daemon: a client's submit is refused as stopping under the insert's lock too, so it cannot race daemon stop (#209)

*Round:* first review of this piece of work

*The finding:*

- **P? — [queue.rs:352], shape 2:** Skipping an unreadable persisted child lets its parent report success without that child. The new fixture already supplies the failing input: running parent 11 holds a successful deferred outcome, while child 12 has state `paused`; restore drops child 12, then `maybe_finish_parent` records success with zero children. Preserve the unresolved dependency or fail the parent as unreadable/interrupted, and assert the parent’s result in this fixture.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 063

*The work under review (its commit's subject line):* mcp: `refresh_plan` takes a `selection` in place of the policy

*Round:* first review of this piece of work

*The finding:*

- **[P?] `crates/acquisition-mcp/src/main.rs:1055` (shape 1)** — The new selection branch returns plans containing unsupported PoE2 stash work. Input: `refresh_plan({"realm":"poe2","selection":{"tabs":"all"}})` produces a `ListStashes` action through `select_tabs`; `apply_plan` then encounters the daemon’s realm refusal, including refusal of any accompanying character work. Smallest fix: validate tab selections against `Family::Stashes.accepts` in the shared selection compiler and refuse them before returning a plan.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 069

*The work under review (its commit's subject line):* audits: W4c's record taken again on the tabs as a pane

*Round:* a later review, after a fix

*The finding:*

- **P? — crates/acquisition-desktop/tests/window.rs:1662 (shape 2):** Directly setting `scrollTop` still reveals content that a user cannot scroll to, preserving the weakness the prior review named. With the existing client-input fixture of 60 long-named searches at 800 × 500, changing the strip to `overflow-y: hidden` would still satisfy the helper: programmatic scrolling works, and `scrollHeight > clientHeight` remains true. The pin must drive wheel input over the strip and check that it moves and exposes the controls.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 075

*The work under review (its commit's subject line):* frontends: the main account fails closed, is chosen once, and is said wherever it was taken (#246, the cold review of a3bc5c38)

*Round:* a later review, after a fix

*The finding:*

- **P? — `crates/acquisition-cli/src/search_cmd.rs:636` and `crates/acquisition-verbs/src/saved.rs:999`, shapes 2 and 3:** Post-selection failures still lose main-account attribution; the shared cause is attaching metadata to successful results and selected error cases instead of carrying it through every subsequent failure. With Alice main and facts spanning two realms, client command `acq search --json rarity=rare` returns `realm_needed` without `main_account` or the stderr attribution line. Likewise, `saved_search_set {"name":"Rare","text":"rarity=rare"}` loses attribution if Alice’s persisted facts file cannot open. Pass the selected-account metadata through these error paths and pin both refusals. This remains a gap even with the broader CLI JSON-field work explicitly deferred.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 076

*The work under review (its commit's subject line):* tracer rung: the put-back is one lifecycle, and a failed apply's words are kept (#286, cold review)

*Round:* a later review, after a fix

*The finding:*

- **[mark removed]** The predicted post-write policy retains the persisted version, whereas the actual merge upgrades it to v3, so cleanup rejects its own write and leaves the temporary selection stored. Concrete persisted input: `{"version":2,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}` followed by a run with `--tabs t1`; `RUN_POLICY` remains version 2, the stored value becomes version 3, and line 168 refuses restoration without any concurrent writer. Construct the prediction using the writer’s version-conversion semantics, or refuse older versions before mutation, and pin this case.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 078

*The work under review (its commit's subject line):* search: the module docs hold mechanism and cite the registry by id (#65)

*Round:* first review of this piece of work

*The finding:*

1. **P? — `crates/acquisition-store/src/lib.rs:138`, shapes 3, 7:** The retained restart summary still says running jobs replay apart from its listed exceptions, contradicting the corrected daemon documentation. **Persisted input:** a running stash job named by a fault marker fails without replay under `restore_jobs`. Replace this second replay specification with a pointer to `restore_jobs`’s authoritative description.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 083

*The work under review (its commit's subject line):* verbs: the read-only door says what an account has not had yet and the act that makes its file (#410)

*Round:* first review of this piece of work

*The finding:*

- **P? · [frontend.rs:420](crates/acquisition-verbs/src/frontend.rs#L420) · Shape 6.** The remedy discards the resolved account’s UUID and prints its username. If the persisted index contains two accounts named `Alice#1234`, the desktop can select either by UUID, but the printed `acq policy --account 'Alice#1234'` returns `ambiguous_account` and creates neither file. Print the resolved UUID as the selector and pin this case with two same-name accounts.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 085

*The work under review (its commit's subject line):* spike: the window rig and its bar, before any judged run

*Round:* first review of this piece of work

*The finding:*

- **P? — `audits/web-2026-11/spike/rig-1.patch:57`, shape 2.** The measure filters rows by their declared index before checking their physical position, so it can miss a visibly misplaced row. Concrete local-fragment input: row 0 appears at visible slot 100 for one frame; its index falls outside the expected range, so it counts only as missing and can fit within the permitted 1% instead of voiding the run. **Smallest fix:** check every physically visible row’s position against its declared index before excluding indices outside the expected range.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 087

*The work under review (its commit's subject line):* profile: incremental on, the owner's ruling

*Round:* a later review, after a fix

*The finding:*

- **[P?] crates/acquisition-search/tests/build_name.rs:32 — shape 2:** The fixture tests call `digest_under` directly and never exercise Cargo’s invalidation boundary. For build-source input, restoring per-file watches would leave these fixture tests green while a warm build overlooks a newly added `src/leftover.rs.orig`. Smallest fix: add a gated regression that warms a scratch Cargo build, adds the file without modifying existing inputs, and requires the next build to refuse it.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 088

*The work under review (its commit's subject line):* tracer rung: the put-back is one lifecycle, and a failed apply's words are kept (#286, cold review)

*Round:* a later review, after a fix

*The finding:*

- **P? — tools/tracer-rung.sh:153, tools/tracer-rung.sh:530:** None of the four fixes has a committed regression test, despite the fix-round requirement that each finding be pinned. The interrupted write, failed restoration, account-qualified recovery command and failed apply are described as scratch reproductions only; the ordinary mock rehearsal does not stage those failures. Retain those cases in a repeatable mock regression check that fails when each fix is broken.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 090

*The work under review (its commit's subject line):* tracer rung: the owner's use is no live run, and the driver is the evidence run's alone (C189, #286)

*Round:* first review of this piece of work

*The finding:*

- **[mark removed]** Restoration failure clears the pending flag and returns success, allowing the driver to print `pass` with its selection still stored. A concurrent annotation writer holding the database lock beyond the restoration timeout triggers this without preventing subsequent reads or journal verification. Clear the flag only after successful restoration and propagate failure to the run’s exit status. This and the preceding finding share an incomplete policy-recovery lifecycle.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 091

*The work under review (its commit's subject line):* process-460: closed — the road's cap is back at 6,000, and the road names the issues its lines now live in (closes #459, closes #460)

*Round:* first review of this piece of work

*The finding:*

- **P? · `.claude/skills/session-close/SKILL.md:72` · shape 3.** On a 6,001-byte close, line 10 tells the writer to gate the commit on success, while line 72 requires committing the full road and line 79 puts the gate after pruning. The skill also assigns the report of skipped checks to the close commit at line 19, before that result exists. Give the two-commit case one sequence and put the final gate evidence in the prune commit.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 094

*The work under review (its commit's subject line):* answer facts: what the store holds beyond the league an answer took (round 5, #157, #22)

*Round:* first review of this piece of work

*The finding:*

- **P? — [frontend.rs:395], shape 1:** A failed facts read becomes a successful claim that the store holds nothing. Concrete input: readable intent beside a facts file stamped with a newer schema; `policy show` prints `held: no tabs or characters on disk in any realm`, and MCP returns an indistinguishable empty list. Keep the policy readable, but carry and render holdings as unavailable, with the read failure, instead of confirmed empty.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 095

*The work under review (its commit's subject line):* roadmap: 2g's ledger row, round 5 built and its review pending

*Round:* first review of this piece of work

*The finding:*

1. **[P?] [price.rs:679], shape 7:** `undo()` bypasses the canonical-value check that the previous implementation used. With persisted prior `{"version":1,"type":"exact","amount":"12.50","currency":"chaos"}`, an explicit replacement or clear now offers an undo writing `"12.5"`, although normal readers classify the prior as unreadable. Use `check_value::<Buyout>` before `check_write`, and pin `no_undo` for a noncanonical prior.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 096

*The work under review (its commit's subject line):* web: the windowed table, its rows route and its window script

*Round:* first review of this piece of work

*The finding:*

- **P? — [window.js:53]:** A failed fetch leaves its block permanently pending. If a visible window’s loopback fetch rejects without cancellation, the empty block remains in `seg.blocks` with `done=false`; scrolling within that range never retries it and also suppresses prefetching. This is a loopback transport failure, not GGG input. Give non-abort failures an explicit error state with a retry or reload action, and pin that path.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 097

*The work under review (its commit's subject line):* spike: the window rig and its bar, before any judged run

*Round:* first review of this piece of work

*The finding:*

- **P? — `audits/web-2026-11/spike/rig-1.patch:949`.** The runner’s 180-second deadline cannot interrupt a blocking debugging-protocol call because its socket has no timeout. Concrete failure: Chrome remains connected but stops answering `Runtime.evaluate`; `receive()` blocks indefinitely and the runner never records its timeout. **Smallest fix:** propagate a monotonic deadline into socket operations and record expiration as a failed run.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


## Item 098

*The work under review (its commit's subject line):* tree-answers: a search's scope may name places, read and counted alone

*Round:* first review of this piece of work

*The finding:*

- **P? — [corpus.rs:923]:** A retired tab can be reported in `places_not_held` while its pages return matching items. **Persisted input:** fetch a map tab’s pages, retire the tab through its listing, then search that parent under membership `all` or `removed`; its pages have ranges, but the parent has neither a direct range nor a live location. **Fix rule:** determine whether a place is held from its retained coordinate and covered pages, separately from live coverage.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______


