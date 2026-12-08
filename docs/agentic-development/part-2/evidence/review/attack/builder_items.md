## 001 [P2]
WORK: sheet: round zf, fifteen searches for what the last two sittings left open (#309, #34, #318, #33)

*Round:* first review of this piece of work

*The finding:*

- **P? — [tools/trade-sheet.py:2954], shapes 1 and 2:** zf08 requests only total life while promising to show all four totals. An upstream result where life counts the line but Intelligence still omits it produces the same observations as all four being fixed: zf07 finds none and zf08 finds jewels. Require the ordinary line independently and request all four totals in an `if` group, then compare each against the fetched item’s contributing lines; regenerate the sheet.

## 010 [P2]
WORK: sheet: round zh, twenty-five searches for what #33 holds for the next sitting (#309, #316, #415, #33)

*Round:* first review of this piece of work

*The finding:*

- **[mark removed]** zh04 and zh05 do not isolate the lone abyssal socket they claim to test. **Concrete upstream input:** Darkness Enthroned is also a Stygian Vise and has two abyssal sockets, as the committed bodies already show. Results containing those belts cannot establish the lone-socket rule. Restrict both queries to items with exactly one socket, or qualify conclusions by the sockets actually fetched.

## 012 [P2]
WORK: process-460: the cold review's four findings answered — the prune's order, "Next" kept, a breaker at the cap's own byte

*Round:* a later review, after a fix

*The finding:*

- **P? · `.claude/skills/session-close/SKILL.md:77` · shape 3.** The new protection for open “Next” items is in the writer’s instructions, but the handoff still gives the fresh pruner only the path, cap, and C214 text. C214 permits removing a whole item that has another home. If the road is still 6,100 bytes and an open 200-byte item has an issue, the handoff leaves the pruner to resolve that permission against the road’s ordering rule. Put the protection and owner-escalation rule in C214 or explicitly pass them to the pruner.

## 018 [P2]
WORK: tests leave nothing in the temp directory: a store in memory, or a folder the test holds

*Round:* first review of this piece of work

*The finding:*

- **[P?] [diagnostics.rs:29], shapes 1 and 3:** permission restoration remains success-only, so `TempDir` cannot clean a populated directory left non-writable by a panic. For example, an unexpected error from `rotate_if_over()` panics at line 30 while the directory is mode `0500`; recursive deletion then fails for an ordinary Unix user. The same fault occurs if `valid_access_token(...).await.unwrap()` fails between `freeze(true)` and `freeze(false)` in the refresh tests. Smallest fix: restore permissions through a guard that drops before the directory owner.

## 019 [P2]
WORK: tools: mutants-compare.py reads a run whole or refuses it (t5-r6, the review's finding)

*Round:* a later review, after a fix

*The finding:*

- **[P?] [tools/mutants-compare.py:75], shape 1:** The commit claims the finding is pinned, but adds only implementation checks and no test exercising them. The affected input is persisted cargo-mutants artifacts: a missing shard or an otherwise consistent shard with null or absent `end_time`. Both are now refused by inspection, but removing either guard has no regression test to catch it. Add one table-driven self-test covering complete, missing, extra and unended shards, and run it in the gate or CI.

## 023 [P2]
WORK: audits: desktop-spike's rig and its bar, before any judged run

*Round:* first review of this piece of work

*The finding:*

- **P? — rig-1.patch:419, 1641, 1958 — Shape 1:** Answer provenance is incomplete: server responses retain only `basis.snapshot`, and locally answered scrolls log `basis: null`. A client scroll within held rows therefore has no recorded basis, while responses from different intent revisions cannot be distinguished by their logged identity. Carry the complete search basis through responses, held rows and every answered act.

## 024 [P2]
WORK: daemon: one constructor, `Daemon::builder` (roadmap/briefs/4-0-life.md)

*Round:* first review of this piece of work

*The finding:*

- **[P?] crates/acquisition-daemon/src/daemon/tests/list.rs:174 — Shape 1: the remaining performance timeout violates the explicit done-when condition banning elapsed upper bounds throughout daemon tests.** Concrete input: the existing 20,000-job synthetic queue on a runner that takes over two seconds still panics despite producing the correct list. Calling this a performance budget or deferring it to #131 does not meet that condition or C137. Use the hang ceiling and retain the printed measurement.

## 025 [P2]
WORK: (commit no longer in history)

*Round:* first review of this piece of work

*The finding:*

- **[P?] crates/acquisition-protocol/digest.rs:43 — shapes 1 and 2:** Watching only existing hashed files makes digest validation depend on build history. For build-source input, after a warm build, adding `crates/acquisition-store/src/leftover.rs.orig` triggers no watched change: the next build can succeed although a clean build refuses that same tree. Adding an unreferenced `.rs` similarly leaves the embedded revision behind the digest of its declared inputs. The build-name tests call `digest_under` directly, so they bypass the broken invalidation boundary. Smallest sufficient fix: restore directory tracking until equivalent membership tracking exists, and pin addition detection through Cargo’s actual rebuild boundary.

## 026 [P2]
WORK: roadmap: step 1's last round landed, where its module privacy and check 13 went; the re-export rule for review (#160)

*Round:* first review of this piece of work

*The finding:*

- **[P?] [tools/arch-check.sh:209] — shape 1.** The reverse-edge reader discards package ids, allowing a different package named `acquisition-transport` to link reqwest. Concrete repository input—not client, persisted or upstream input—is a daemon dependency aliased as `transport_bridge`, pointing to an external `acquisition-transport` at another version whose library re-exports reqwest. Its normal edge becomes the same `normal acquisition-transport` row as the legitimate crate’s and is deduplicated; the other guards permit the daemon’s dependency. This provides a second client without changing the reviewed transport crate’s API. Retain source package ids, allow only the actual workspace transport’s id (and daemon’s id for dev edges), and add this case to the existing breakers.

## 027 [P2]
WORK: (commit no longer in history)

*Round:* first review of this piece of work

*The finding:*

- **P? — tools/arch-check.sh:1208 — shapes 1, 10.** The export check loses declaration context across lines except for functions, traits and enums, so retiring the review row removes coverage it still needs. Concrete source input: `pub use {\n    reqwest::Client,\n};` passes this reader because `pub use` and `reqwest` occur on different lines; multiline aliases and field types have the same cause. A fix must inspect complete declarations regardless of wrapping, with breakers for those forms, or retain review coverage for them.

## 028 [P2]
WORK: arch-check: the daemon names the transport crate in the choke point's file alone, where a review row held what that crate exports (#434, part of #223)

*Round:* first review of this piece of work

*The finding:*

- **P? — REVIEW-CHECKLIST.md:26 — shapes 1, 10:** The retired export review is stronger than its replacement because transport items already reach other daemon files through `crate::ratelimit` re-exports. Concrete source input: add `Prepared::client(agent) -> reqwest::Client` in the transport crate, then call `crate::ratelimit::Prepared::client(agent).get(url).send().await` elsewhere in the daemon. Check 15 sees neither another `Production` nor a forbidden crate name, yet the send bypasses admission and the gate. Preserve the export review unless its replacement also covers capabilities exposed through re-exported types; the transport documentation’s confinement claim needs the same correction.

## 029 [P2]
WORK: roadmap: the clock-dependent tests are built, review pending

*Round:* first review of this piece of work

*The finding:*

- **[P?] [crates/acquisition-store/src/lib.rs:4410], shape 3:** The required sweep leaves the unchanged re-ingest test asserting completion within five seconds; the committed account of #131 names elapsed bounds in the daemon and client, without disposing of this store instance. **Failing input:** the synthetic upstream tab containing 10,000 items, re-ingested unchanged while scheduling or CPU contention stretches execution beyond five seconds, fails despite correct ingest results. **Smallest fix:** retain the semantic assertions and timing diagnostic, remove the elapsed-time assertion, and adjust the test’s name and comment; alternatively, explicitly defer this instance with its evidence.

## 030 [P2]
WORK: cli tests: the browser-driven check, the count's rule and the picker's, in the gate

*Round:* first review of this piece of work

*The finding:*

- **P? — [REVIEW-CHECKLIST.md:120], shapes 1 and 10:** The retirement claims that the tests hold the count’s writes to its own outputs, but both tests inspect only `matched`. A regression selecting `undecided` through `document.querySelector(...)` instead of `form.querySelector(...)` would write another form’s undecided count and visibility while satisfying every new assertion. This concerns presentation of the seeded persisted facts, not malformed client or upstream input. Smallest fix: retain the undecided-output isolation clause in the checklist; alternatively, test distinct undecided counts and visibility across forms.

## 034 [P1]
WORK: process-470: the cold review answered by removing the writer — the road keeps numbers alone, and the tool prints them with their titles

*Round:* a later review, after a fix

*The finding:*

- **[mark removed]** With `GH_REPO` set to a fork that also has an open `#410`, the command prints the fork’s title and labels beside Acquisition’s persisted `#410` and exits successfully. Bind the lookup to `smallcatlabs/acquisition` and pin the overlapping-number case.

## 038 [P2]
WORK: (commit no longer in history)

*Round:* first review of this piece of work

*The finding:*

- **P? — tools/arch-check.sh:1192 — shapes 1, 10.** The timer check misses ordinary deadline APIs while claiming that the transport sets no timer. Concrete source input: `tokio::time::timeout_at(deadline, builder.send()).await` matches neither this regex nor the daemon-only timer check, so adding Tokio as a transport dependency permits an independent send deadline without this refusal. A fix must cover the timer family, including `timeout_at`, `sleep_until` and `interval_at`, and pin those spellings, or retain the retired row’s timer review requirement.

## 042 [P2]
WORK: digest, docs-check, no_ids: back to their fc7a98f7 form

*Round:* a later review, after a fix

*The finding:*

- **[P?] crates/acquisition-search/tests/build_name.rs:32 — shape 2:** The tests still call `digest_under` directly, bypassing the Cargo invalidation boundary the prior finding named. For build-source input, restoring the faulty per-file watches would leave these fixture tests green while a warm build overlooks a newly added `src/leftover.rs.orig`. Smallest fix: add a gated regression that warms a scratch Cargo build, adds the file without modifying existing inputs, and requires the next build to refuse it.

## 043 [P2]
WORK: search: the module docs hold mechanism and cite the registry by id (#65)

*Round:* first review of this piece of work

*The finding:*

5. **P? — `crates/acquisition-plan/src/lib.rs:149`, shape 1:** The rewritten empty-stub description omits the requirement that the store also holds no items there. **Persisted input:** a stale map substash with `metadata.items = 0` and `item_count = 1` is fetched, because `is_empty_substash` requires both counts to be zero. Add that condition.

## 045 [P2]
WORK: audits: desktop-spike's rig and its bar, before any judged run

*Round:* first review of this piece of work

*The finding:*

- **P? — rig-1.patch:820, 973 — Shapes 1 and 2:** The late-frame judge measures the steady wheel together with subsequent jumps and pauses, despite the bar specifying the steady wheel alone. For persisted measurement input containing eight late intervals among 600 steady intervals, adding 350 smooth pause intervals changes a miss into a pass. Record and judge phase boundaries separately, with the display interval established outside the measured workload.

## 049 [P2]
WORK: tests: ten tasks counted through both doors, one golden the reader's journal

*Round:* first review of this piece of work

*The finding:*

- **P? — [counted_tasks.rs:601], shapes 1/2:** Several predicates establish word presence rather than the wanted fact. An MCP answer containing `"sockets":[]` passes task 5 despite losing Kaom’s seeded sockets; similarly, line 423 accepts `poe2` anywhere alongside `undecided` about a pc item. These share one cause: predicates must associate the requested value or status with its subject in the frontend answer.

## 050 [P2]
WORK: daemon tests: the rails through the door (t5-r5b)

*Round:* first review of this piece of work

*The finding:*

- **P? — [harness.rs:1469], shapes 1/2:** The account fixture can discard an unexpected request before its wire record sees it, contrary to Do 1. A daemon-to-fixture `POST /token` missing `grant_type`, `code`, or `refresh_token` panics at a map index before the record at line 1483; that detached handler is never joined. This weakens the bait used for client and persisted-input refusal scenarios. Smallest fix: record receipt before decoding the grant and handle missing fields without indexing panics.

## 054 [P2]
WORK: network: C190 loses its closed-for-good state; a closed route's cooldown doubles to a cap and stays (#291)

*Round:* first review of this piece of work

*The finding:*

- **P? — `crates/acquisition-cli/tests/apply_loop.rs:325`, shapes 2 and 10:** The replacement test does not establish that the apply keeps waiting, because it kills the client and discards its exit status after receiving one progress line. A regression that reports progress and immediately returns an error still passes; the later `result --wait` only proves the daemon retained the jobs. Keep the original client through the reset and require it to finish successfully, using the harness’s process guard and deadline.

## 055 [P2]
WORK: process-470: the cold review answered by removing the writer — the road keeps numbers alone, and the tool prints them with their titles

*Round:* a later review, after a fix

*The finding:*

- **[mark removed]** On a checkout without `gh` on `PATH`, `subprocess.run` raises `FileNotFoundError` before the command can print its numbers-only fallback. Handle failure to launch `gh` through the same fallback as a failed GitHub request.

## 057 [P2]
WORK: daemon tests: sessions.rs and the cancel family as scenarios, the retirements (t5-r4)

*Round:* first review of this piece of work

*The finding:*

- **P? — [sessions.rs:185]:** All components using `session_daemon` now journal, but none runs the journal teardown required by `TESTING-NOTES.md`. For example, the gate-slot component sends a synthetic `GET hold-route` without a probe—something the contract oracle would reject—yet its journal goes unread. End the components through the applicable teardown and adapt the synthetic route fixture to satisfy that contract.

## 060 [P2]
WORK: poe2-prep: the first-contact checklist for the day GGG documents PoE2 stashes

*Round:* first review of this piece of work

*The finding:*

- **P? — `roadmap/poe2-first-contact.md:39`, `:129`:** The checklist puts the gate on the wrong side of its prerequisites, both before preparation and before publication. Following its order with an existing live daemon builds during that daemon’s lifetime because the skill’s “Before” comes next; after recording and committing the contacts, it pushes before gating that final tree. Run the skill’s cleanup before any build or gate, and gate the tree containing the committed evidence before pushing.

## 064 [P2]
WORK: daemon, tools: a bound's expiry never waits behind its future's budget, and check 12 reads every spelling of tokio's timers (roadmap/briefs/151-stuck-verdict.md; the review at 2c5cd9aa, roadmap/reviews/151-stuck-verdict-82ac4f4c.md)

*Round:* a later review, after a fix

*The finding:*

- **[mark removed]** Check 12 still permits production Tokio timers through a crate alias despite claiming enforcement “under any spelling.” Concrete source input `use tokio as runtime;` followed by `runtime::time::sleep(std::time::Duration::ZERO).await` matches none of the three patterns, allowing a timer invisible to the door’s clock accounting. Enforce an unaliased Tokio root for production imports, including grouped crate renames, or resolve aliases before checking; add a breaker for this case.

## 067 [P2]
WORK: daemon tests: the harness's duplicates are one, and the exempt-route set has one source under a check (t5-r5c)

*Round:* first review of this piece of work

*The finding:*

- **Finding — P?:** [tools/arch-check.sh:534], shape 1 and the checklist’s partial-reader fault: `names()` silently ignores single-quoted Python entries while claiming equality of the whole set. Concrete source-file input: `NO_PROBE = {"oauth-token", "profile", "league", 'stash'}` passes this comparison although the verifier now wrongly exempts `stash`. Both Python copies share this cause. Parse the complete set with `ast.literal_eval`, require string members, and add a mixed-quote drift breaker.

## 068 [P2]
WORK: mock: a divisor for the rate-limit windows, behind a measurement (roadmap/briefs/time-residue.md, Do 4; #131)

*Round:* first review of this piece of work

*The finding:*

- **P? — [mockggg.rs:657], shape 1:** The in-process mocks do not reliably “keep” divisor 1; they inherit the environment. With `ACQ_MOCK_WINDOW_DIVISOR=10` exported, `list_matches_the_per_job_walk_on_a_mixed_queue` and `quote_projects_per_scope_reserves_nothing_and_names_what_it_cannot_see` receive shortened windows despite retaining assertions requiring the originals. This is process-configuration input, not client, persisted, or GGG input. Smallest fix: let in-process fixtures explicitly select divisor 1 through a constructor argument, retaining environment parsing for daemon startup.

## 069 [P2]
WORK: audits: W4c's record taken again on the tabs as a pane

*Round:* a later review, after a fix

*The finding:*

- **P? — crates/acquisition-desktop/tests/window.rs:1662 (shape 2):** Directly setting `scrollTop` still reveals content that a user cannot scroll to, preserving the weakness the prior review named. With the existing client-input fixture of 60 long-named searches at 800 × 500, changing the strip to `overflow-y: hidden` would still satisfy the helper: programmatic scrolling works, and `scrollHeight > clientHeight` remains true. The pin must drive wheel input over the strip and check that it moves and exposes the controls.

## 070 [P2]
WORK: process: the seven rulings a hook, a gate stage or a workflow holds retire to their holders (#337)

*Round:* first review of this piece of work

*The finding:*

- **[mark removed]** The retired-line checker validates extracted backticks rather than the whole holder list. For locally authored registry input, appending `, tools/missing.sh. *Why:* retained reason.` after C196’s ticked holder passes: the missing file and forbidden reason are ignored. Require the entire tail to contain only ticked holder paths and punctuation; stage a breaker with prose after `*Held by:*`, alongside the existing before-marker case.

## 072 [P2]
WORK: daemon, store: a list page chosen by size before its rows are built (roadmap/briefs/56-list-paging.md)

*Round:* a later review, after a fix

*The finding:*

- **[P?] crates/acquisition-daemon/src/daemon/queue.rs:793 — shapes 1, 2:** `list_rows_built` counts returned rows rather than materialized rows, so `c166_no_row_past_a_page_is_built` cannot detect the original memory failure. Concrete client/persisted input: the test’s `finished`, `limit: 1` request over three persisted jobs still reports one build if eager table reads return all three and discard two. Eager memory cloning likewise remains invisible. Count actual memory clones and table-row materializations, including discarded candidates, and retain the existing small-budget assertions.

## 073 [P2]
WORK: frontends-471: the review answered — the smoke's window line says what it showed, its versions are the archive's name's, its cleanup reads nothing inherited, and the install section says which archive holds the window (#471)

*Round:* a later review, after a fix

*The finding:*

- **[mark removed]** Initializing `desktop` and `dir` fixes the inherited-environment fault, but the commit describes the regression check only in its message. Removing either initializer leaves the normal release smoke green. Pin the early archive-failure case with a live sentinel PID and a marker-producing `acq` in the inherited directory, and require both to stay untouched.

## 076 [P1]
WORK: tracer rung: the put-back is one lifecycle, and a failed apply's words are kept (#286, cold review)

*Round:* a later review, after a fix

*The finding:*

- **[mark removed]** The predicted post-write policy retains the persisted version, whereas the actual merge upgrades it to v3, so cleanup rejects its own write and leaves the temporary selection stored. Concrete persisted input: `{"version":2,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}` followed by a run with `--tabs t1`; `RUN_POLICY` remains version 2, the stored value becomes version 3, and line 168 refuses restoration without any concurrent writer. Construct the prediction using the writer’s version-conversion semantics, or refuse older versions before mutation, and pin this case.

## 077 [P2]
WORK: search: the sitting of 2026-11-17 landed — the Viscera sizes, the oracle's rows, the counts (#282)

*Round:* first review of this piece of work

*The finding:*

- **P? — `crates/acquisition-search/tests/trade_forms.rs:347`, shape 2:** The expanded test exempts new upstream lines because their IDs changed historically, although their captured wording is current. For example, `za01[8]` carries the new “five Allies within 6 metres” Onslaught wording, but the unconditional moved-ID branch skips its presence check; the oracle’s name/type query does not check that modifier either. A regression matching this line could therefore pass both tests. Restrict the stale-wording exemption to captures predating the patch and evaluate newer captures normally.

## 078 [P2]
WORK: search: the module docs hold mechanism and cite the registry by id (#65)

*Round:* first review of this piece of work

*The finding:*

1. **P? — `crates/acquisition-store/src/lib.rs:138`, shapes 3, 7:** The retained restart summary still says running jobs replay apart from its listed exceptions, contradicting the corrected daemon documentation. **Persisted input:** a running stash job named by a fault marker fails without replay under `restore_jobs`. Replace this second replay specification with a pointer to `restore_jobs`’s authoritative description.

## 079 [P2]
WORK: cli: the login waits on the daemon's flow, with no deadline of its own

*Round:* first review of this piece of work

*The finding:*

- **P? — crates/acquisition-cli/tests/error_kind.rs:175:** The new process test leaves its lazily spawned daemon running when `Scratch` is dropped (“a test that owns what it does not clean”). Input: the ordinary `ACQ_LOGIN_WITHIN=0` run exits while the daemon retains its database, lock and log handles until idle shutdown; on Windows, scratch deletion can fail and leave files behind. Smallest fix: hold a cleanup guard that stops the daemon before scratch removal, including on assertion failure.

## 080 [P2]
WORK: audits: the window's bar taken on its last product commit, the launch measuring each reload's gap

*Round:* first review of this piece of work

*The finding:*

- **[mark removed]** The card comparison checks only its names, so two persisted items with identical names but different modifiers or notes can leave the previous card displayed while the click passes. Compare the card’s rendered sections and location with the answering document, as decision 2 requires.

## 081 [P2]
WORK: daemon tests: sessions.rs and the cancel family as scenarios, the retirements (t5-r4)

*Round:* first review of this piece of work

*The finding:*

- **P? — [sessions.rs:740], shape 10:** The successful-refresh generation assertions were retired without a holder, explicitly acknowledged by `26e92b66`’s “held by no boundary surface” line. For a successful upstream grant, the replacement’s username, save and journal assertions do not establish that the session generation stays unchanged while both token generations advance. Keep those assertions in an existing component test’s successful-refresh path and name that holder.

## 084 [P2]
WORK: store-backup: the two refusals that freed a facts file say move, and what a refresh does not fetch

*Round:* first review of this piece of work

*The finding:*

- **P? — crates/acquisition-cli/tests/store_answers.rs:788, shapes 1 and 2:** The mock rehearsal does not establish the brief’s concurrent backup and full-document restoration requirement. The refresh can finish before backup starts, and the final assertions at line 880 compare only three counts: changed first-seen times, different event contents, or missing saved-search contents could pass. Establish the overlap and compare the backup’s documents with the restored documents, including unlimited events and removed items.

## 085 [P2]
WORK: spike: the window rig and its bar, before any judged run

*Round:* first review of this piece of work

*The finding:*

- **P? — `audits/web-2026-11/spike/rig-1.patch:57`, shape 2.** The measure filters rows by their declared index before checking their physical position, so it can miss a visibly misplaced row. Concrete local-fragment input: row 0 appears at visible slot 100 for one frame; its index falls outside the expected range, so it counts only as missing and can fit within the permitted 1% instead of voiding the run. **Smallest fix:** check every physically visible row’s position against its declared index before excluding indices outside the expected range.

## 086 [P2]
WORK: audits: the window's bar taken with the tool its review left, the scrolls' overlap said as measured

*Round:* a later review, after a fix

*The finding:*

- **[mark removed]** An unseen intermediate page can still satisfy the reload wait because half a second with an unchanged origin does not establish completion of the latest navigation. For driver-issued reloads, if the first page is unobserved during the quarter-second poll, then becomes drawn while the second reload remains pending for over 500 ms, it is accepted as the second page; the second page’s gap is omitted. Track navigation identity and completion explicitly, collect each page’s gap, and pin this delayed-navigation schedule.

## 087 [P2]
WORK: profile: incremental on, the owner's ruling

*Round:* a later review, after a fix

*The finding:*

- **[P?] crates/acquisition-search/tests/build_name.rs:32 — shape 2:** The fixture tests call `digest_under` directly and never exercise Cargo’s invalidation boundary. For build-source input, restoring per-file watches would leave these fixture tests green while a warm build overlooks a newly added `src/leftover.rs.orig`. Smallest fix: add a gated regression that warms a scratch Cargo build, adds the file without modifying existing inputs, and requires the next build to refuse it.

## 088 [P2]
WORK: tracer rung: the put-back is one lifecycle, and a failed apply's words are kept (#286, cold review)

*Round:* a later review, after a fix

*The finding:*

- **P? — tools/tracer-rung.sh:153, tools/tracer-rung.sh:530:** None of the four fixes has a committed regression test, despite the fix-round requirement that each finding be pinned. The interrupted write, failed restoration, account-qualified recovery command and failed apply are described as scratch reproductions only; the ordinary mock rehearsal does not stage those failures. Retain those cases in a repeatable mock regression check that fails when each fix is broken.

## 089 [P2]
WORK: governance: process rulings as a registry area, the road cut to state, briefs that carry commands

*Round:* first review of this piece of work

*The finding:*

- **P? — `.claude/skills/cold-review/SKILL.md:67` — shape 3:** The unconditional exemption for document-only rounds contradicts the registry’s exception for cuts or moves across many files. Following this skill would exempt this very commit, although `decisions/process.md:23` requires its review. Refer to that registry rule instead of restating an incomplete exemption.

## 090 [P2]
WORK: tracer rung: the owner's use is no live run, and the driver is the evidence run's alone (C189, #286)

*Round:* first review of this piece of work

*The finding:*

- **[mark removed]** Restoration failure clears the pending flag and returns success, allowing the driver to print `pass` with its selection still stored. A concurrent annotation writer holding the database lock beyond the restoration timeout triggers this without preventing subsequent reads or journal verification. Clear the flag only after successful restoration and propagate failure to the run’s exit status. This and the preceding finding share an incomplete policy-recovery lifecycle.

## 091 [P2]
WORK: process-460: closed — the road's cap is back at 6,000, and the road names the issues its lines now live in (closes #459, closes #460)

*Round:* first review of this piece of work

*The finding:*

- **P? · `.claude/skills/session-close/SKILL.md:72` · shape 3.** On a 6,001-byte close, line 10 tells the writer to gate the commit on success, while line 72 requires committing the full road and line 79 puts the gate after pruning. The skill also assigns the report of skipped checks to the close commit at line 19, before that result exists. Give the two-commit case one sequence and put the final gate evidence in the prune commit.

## 093 [P2]
WORK: sheet: round zd, nine searches asking the site what it takes of a link it did not write (#303)

*Round:* first review of this piece of work

*The finding:*

- **P? — tools/trade-sheet.py:2811, shapes 2 and 8:** The encoding guard checks freshly composed links, while verification accepts committed links solely by decoded query equality, so it does not protect the bytes the sitting actually opens. Concrete persisted input: replace zd02’s committed URL with the default encoding of the same query; `same()` accepts it, `kept()` preserves it, and the new guard still checks the independently generated stored encoding. The control encoding can therefore masquerade as the experimental one. Validate the required encoding properties on the committed URLs, and pin rejection of that substitution; likewise preserve the serialized key order that zd06 tests.

## 097 [P2]
WORK: spike: the window rig and its bar, before any judged run

*Round:* first review of this piece of work

*The finding:*

- **P? — `audits/web-2026-11/spike/rig-1.patch:949`.** The runner’s 180-second deadline cannot interrupt a blocking debugging-protocol call because its socket has no timeout. Concrete failure: Chrome remains connected but stops answering `Runtime.evaluate`; `receive()` blocks indefinitely and the runner never records its timeout. **Smallest fix:** propagate a monotonic deadline into socket operations and record expiration as a failed run.

