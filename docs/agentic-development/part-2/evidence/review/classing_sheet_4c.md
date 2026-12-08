# Classing sheet: whom would each fault have hurt?

You are classing 100 findings from code reviews of one software
project. Read each finding and decide **who would ever meet the fault
it describes**, if it had not been fixed. Do not judge whether the
reviewer was right to raise it, or how well it is written. Do not look
anything up. Class from the text alone; if the text does not let you
tell, say so in your reason and pick the most likely class.

## The project, in five sentences

The project is a rewrite of an inventory tool for the online game
Path of Exile, run by one person with AI agents doing most of the
building. The game company (GGG) gives the tool access to a player's
stash and characters through its API, under a registration that can be
revoked if the tool sends too many requests or misbehaves; protecting
that relationship is the project's first rule. A background program
(the *daemon*) alone talks to the game company's servers; the player
uses a command line (`acq`), web pages served on their own computer, a
desktop window, or an AI agent through a tool interface (MCP). The
tool stores the player's items, prices and saved searches on their
own disk (some of it, like prices they set, exists nowhere else). It
also translates searches from the game's trade website into its own
search language and says whether the translation is exact.

## Glossary

- **acq / CLI**: the command-line program a player types into.
- **MCP / agent**: an AI assistant driving the tool on the player's behalf and reading its output.
- **daemon**: the background program that sends every request to the game company.
- **store / facts / intent / world**: what the tool keeps on disk: *facts* (items fetched from the game), *intent* (things the player set: prices, main account, saved searches; irreplaceable), a *world* (one folder of such data).
- **rate limit / choke point / gate**: the machinery that keeps requests to the game company under its limits.
- **trade site / translation**: the game's official item-trading website, whose searches the tool can read.
- **golden / fixture / pin / breaker**: test files: expected output, test input, a test that holds a behaviour, a test that checks a check fails when it should.
- **brief / ruling / registry / road / close / step**: the project's own planning documents and records.
- **gate / arch-check / docs-check**: the automated checks every change must pass.
- **hook**: a script git runs on commit or push.
- **seat / sitting**: a test session of an agent at the tool; the owner at the tool or the trade site.
- **round / fix round**: a review of the first build, or a review of the fix that answered a review.

## The classes (pick one; a second only if two are equally true)

| Class | Meaning |
|---|---|
| **GGG** | The game company: too many or wrong requests, a broken API rule, a risk to the registration. |
| **DATA** | A player's data or money: stored data lost, corrupted, mixed between accounts, or a wrong answer a player would act on with real in-game value (a wrong price, an item wrongly missed or included in a search). |
| **CONV** | A player's convenience: a confusing message, a wrong or missing instruction, a slow or awkward path, a crash with nothing lost, a cosmetic error a player sees. |
| **AGENT** | An AI agent reading the tool's output: a wrong or ambiguous machine-readable answer, a contract an agent relies on broken. (If a player and an agent would both meet it, pick the one more affected.) |
| **BUILDER** | A later developer or building agent: a test that does not test what it claims, a check that can be bypassed, a misleading code comment, a tool for building the project that misbehaves. |
| **RECORD** | Only the project's records: wording in a planning document, a ruling, a history note, a commit message, a review file. Nothing a player, agent or builder would be misled by in practice. |
| **NOBODY** | Real in principle, but the case cannot happen with the tool as built, or needs input no one would type. |

Also mark, if you can, **LIKELY** or **UNLIKELY**: would anyone actually reach this case in ordinary use?

---

## Item 001

*The work under review (its commit's subject line):* sheet: round zf, fifteen searches for what the last two sittings left open (#309, #34, #318, #33)

*Round:* first review of this piece of work

*The finding:*

- **P? — [tools/trade-sheet.py:2954], shapes 1 and 2:** zf08 requests only total life while promising to show all four totals. An upstream result where life counts the line but Intelligence still omits it produces the same observations as all four being fixed: zf07 finds none and zf08 finds jewels. Require the ordinary line independently and request all four totals in an `if` group, then compare each against the fetched item’s contributing lines; regenerate the sheet.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 002

*The work under review (its commit's subject line):* roadmap: the C135 round's ledger row, Do 2 to 4 built, review pending

*Round:* first review of this piece of work

*The finding:*

- **[P?] [start.rs:759]: Restore resurrects access tokens already rejected with 401.** Rejection clears only the live session (`daemon.rs:639`), leaving the newly persisted access token untouched. Concrete sequence: save `at-kept` with an hour remaining, receive a 401 carrying it, stop before another lookup refreshes, then restart; restore installs `at-kept`, and the next job sends the rejected bearer again, violating the dead-bearer rule. Persist token-specific invalidation, ordered against saves already in flight, and have restore discard that access token while retaining the refresh token; extend the existing rejection tests across restart.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 003

*The work under review (its commit's subject line):* values-1: a weighed sum is a number the language reads or undecided, a weight a small number, and a row names the sum by its own text

*Round:* a later review, after a fix

*The finding:*

4. **P? · Shapes 3, 6, 7 · [search_cmd.rs:151](crates/acquisition-cli/src/search_cmd.rs#L151)** — Both edited help entries still advertise `'sum("T")'`, which fails when copied because `T` has no numeric slot. The CLI test supplies its own copy of the corrected weighted example, so reverting the help alone leaves that test green. Use a runnable template for the sibling examples and exercise the values extracted from the rendered help. [Sum help](crates/acquisition-cli/src/search_cmd.rs#L227) · [CLI test](crates/acquisition-cli/tests/search_json.rs#L413)

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 004

*The work under review (its commit's subject line):* answer facts: a count of none says which none and what to do (seat fix round 3, run 2 cli fault 14)

*Round:* first review of this piece of work

*The finding:*

- **[P?] [plan_cmd.rs:798], shape 3:** The audit renderer still prints frozen listing ages without naming their clock. For a saved plan made two hours ago over a listing 53 seconds older, `refresh --plan=FILE --expand` still says `stash listing 53s old`, with no plan age. This meets a persisted plan envelope. Apply the same “before the plan; plan made … ago” rule to the audit basis and pin that rendering. Removing the default header suffix itself loses nothing: its age remains in the facts line.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 005

*The work under review (its commit's subject line):* web: a place page stands at one basis and says it, and names a league as held

*Round:* a later review, after a fix

*The finding:*

- **P? — `crates/acquisition-cli/src/web/mod.rs:1813`, shape 1:** Any nonempty `toggle` suppresses item windows, although only a toggle naming a current place causes a redirect. **Failing input:** client request `tabs?realm=pc&league=Standard&open=t1&toggle=gone`, where persisted `t1` contains items and `gone` was removed by a refresh, renders `t1` open without its rows; characters share this cause. **Smallest fix:** skip windows only when the validated toggle will redirect, and test a retired toggle with another populated place open.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 006

*The work under review (its commit's subject line):* refusals: a request read whole is repeated as another account by one rule — its envelope kept, a continuation from its start; the fix round's review saved

*Round:* a later review, after a fix

*The finding:*

- **[P?] crates/acquisition-cli/src/search_cmd.rs:371 — Shape 3: recovery loses `--routes`, although the sibling `--next` path preserves it.** With `route.json` containing `{"request":{"scope":{"account":"Typo","realm":"pc"},"query":{"text":"class:currency"}},"count":12}`, run `acq --json search --request route.json --routes`: the parsed request gains `view.routes = true`, but recovery receives the original JSON, so replaying an offer silently omits requested count routes. Apply the accepted routes override inside the preserved envelope before passing it to `open_as_asked`, and pin replay with `--routes` present.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 007

*The work under review (its commit's subject line):* saved search: the row keeps its source, its text derived at every read (C194, #193)

*Round:* first review of this piece of work

*The finding:*

- **P? — `crates/acquisition-cli/src/web/page.rs:312`, shape 3:** The saved-page renderer hides the new source fault, displaying an empty query instead. **Persisted input:** a version-2 row containing `query.trade: "not a site search"` produces `fault` and no `text`; the HTML list and clear confirmation then look like an unrestricted empty query. Render `fault` in the shared query cell and pin that rendering in the existing page golden.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 008

*The work under review (its commit's subject line):* cli: a refusal naming accounts to pick from prints one ready command each (#168, text)

*Round:* first review of this piece of work

*The finding:*

- **P? — `crates/acquisition-search/src/tabs.rs:214`, `crates/acquisition-store/src/lib.rs:2239`: rows/counts and coverage describe different snapshots.** With valid persisted input, a daemon fetch committed between `store.tabs()` and `store.coverage()` can leave a row saying “never fetched” while the facts line names that tab’s fetch; status likewise collects counts before coverage, and its refused count separately from its newest refusal. Smallest fix: assemble each document’s database reads under one store-owned read transaction, using one answer time, and pin a write between the component reads.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 009

*The work under review (its commit's subject line):* trade-rows: a bound on Map Tier says the maps it cannot read (#47)

*Round:* first review of this piece of work

*The finding:*

4. **[mark removed]** [translate.rs:1570](crates/acquisition-search/src/trade/translate.rs#L1570) treats the presence of any numeric socket constraint as resolving the socketless case. For `links: {"max":0,"min":0}`, a stored socketless belt still raises the open question from T51, yet the report labels the clause exact and omits its other reading. Suppress that reading only when a remaining constraint actually requires a socket.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 010

*The work under review (its commit's subject line):* sheet: round zh, twenty-five searches for what #33 holds for the next sitting (#309, #316, #415, #33)

*Round:* first review of this piece of work

*The finding:*

- **[mark removed]** zh04 and zh05 do not isolate the lone abyssal socket they claim to test. **Concrete upstream input:** Darkness Enthroned is also a Stygian Vise and has two abyssal sockets, as the committed bodies already show. Results containing those belts cannot establish the lone-socket rule. Restrict both queries to items with exactly one socket, or qualify conclusions by the sockets actually fetched.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 011

*The work under review (its commit's subject line):* mcp: the instructions' daemon line names the tools that need one (#84, rule 5)

*Round:* first review of this piece of work

*The finding:*

- **[P?] crates/acquisition-mcp/src/main.rs:928 — shape 3:** The command table omits flags emitted by the shared command producer, leaving some recovery instructions untranslated. Calling `show` with a removed tab’s id produces a `not_an_item` refusal whose reading includes `--membership all`, without its MCP spelling; `Request::command` can also emit `--trade`. Add mappings to `scope.membership` and `query.trade`, and extend the sweep to those refusal shapes.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 012

*The work under review (its commit's subject line):* process-460: the cold review's four findings answered — the prune's order, "Next" kept, a breaker at the cap's own byte

*Round:* a later review, after a fix

*The finding:*

- **P? · `.claude/skills/session-close/SKILL.md:77` · shape 3.** The new protection for open “Next” items is in the writer’s instructions, but the handoff still gives the fresh pruner only the path, cap, and C214 text. C214 permits removing a whole item that has another home. If the road is still 6,100 bytes and an open 200-byte item has an issue, the handoff leaves the pruner to resolve that permission against the road’s ordering rule. Put the protection and owner-escalation rule in C214 or explicitly pass them to the pruner.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 013

*The work under review (its commit's subject line):* protocol, daemon, verbs: a failed job says its kind and offers the way on

*Round:* first review of this piece of work

*The finding:*

- **P? — [daemon/dispatch.rs:574] and [daemon/kinds.rs:56], shape 3:** Failure classification loses upstream distinctions when it maps broad intermediate error categories. A successful GET with malformed rate-limit headers becomes `internal`, although `PolicyObservationError` describes upstream parsing or policy mismatch; an expired session whose refresh receives GGG’s policy-bearing 429 becomes `upstream`, although that rate limit ends the job. Preserve the originating typed cause through these adapters, classify these cases as `upstream` and `rate_limited` respectively, and pin both paths.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 014

*The work under review (its commit's subject line):* daemon: a probe's line and GGG's policy and rule names reach the log as labels (daemon-safety review 3)

*Round:* a later review, after a fix

*The finding:*

1. **[P?] crates/acquisition-daemon/src/ratelimit/policy.rs:311 — shapes 1, 3:** The shared renderer still prints an over-cap `Retry-After` verbatim, including values that never parsed as numbers. Concrete upstream input: a successful HEAD with valid policy headers and `Retry-After: 18446744073709551616000123456789` writes that entire string through the newly changed HEAD logger; an echoed numeric credential therefore escapes the stated rule against upstream text accepted merely by shape. Smallest fix: make `RetryAfter::OverCap` display fixed words without `raw`, retain the original in diagnostic evidence, and pin the overflow-length header case against the whole log.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 015

*The work under review (its commit's subject line):* frontends-471: the window joins the release — four programs in every archive, acq-desktop signed on macOS, and the smoke serves its page with no browser and ends it (#471)

*Round:* first review of this piece of work

*The finding:*

- **[mark removed]** The install section promises four programs, but every archive name and download command below it selects `alpha.1`, which has no `acq-desktop`. A reader following those commands cannot launch the window. Identify `alpha.2` as the first four-program release and distinguish it from the published `alpha.1` downloads.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 016

*The work under review (its commit's subject line):* web: the landing rule — every leaving request carries its page as `from` and leads back to it (4-full-1-form-landing)

*Round:* first review of this piece of work

*The finding:*

- **P? — [web/mod.rs:3958], shape 2:** A save conflict suppresses the editable save form required by the brief. Concrete case, already staged in `landing.txt`: the client submits name `mine`, but persisted input has advanced to a row named `elsewhere`; the refusal displays `elsewhere`, while `mine` survives only in a hidden retry field and cannot be reviewed or edited. Render the offered saved write through `save_form`, retaining the submitted name and source with the offered revision; assert the visible name input in the conflict case.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 017

*The work under review (its commit's subject line):* store: a store error no verb words reaches a user as the file they know, and what to do next (#234)

*Round:* first review of this piece of work

*The finding:*

- **P? — `crates/acquisition-store/src/annotations.rs:675`, shape 4.** The `Db`, `Io`, and `Json` fallbacks still provide no next action. A valid price or policy write against a persisted file containing non-SQLite bytes ends with “could not be read or written: file is not a database”; no frontend adds recovery advice. Give these fallbacks a shared, actionable recovery sentence and pin a non-busy refusal.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 018

*The work under review (its commit's subject line):* tests leave nothing in the temp directory: a store in memory, or a folder the test holds

*Round:* first review of this piece of work

*The finding:*

- **[P?] [diagnostics.rs:29], shapes 1 and 3:** permission restoration remains success-only, so `TempDir` cannot clean a populated directory left non-writable by a panic. For example, an unexpected error from `rotate_if_over()` panics at line 30 while the directory is mode `0500`; recursive deletion then fails for an ordinary Unix user. The same fault occurs if `valid_access_token(...).await.unwrap()` fails between `freeze(true)` and `freeze(false)` in the refresh tests. Smallest fix: restore permissions through a guard that drops before the directory owner.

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

## Item 021

*The work under review (its commit's subject line):* frontends: the main account is said on every failure after it was taken, and chosen once by tabs (#246, the second cold review)

*Round:* a later review, after a fix

*The finding:*

- **P? — `crates/acquisition-mcp/src/server.rs:824`, shapes 3 and 7:** Saved-search creation resolves the account once for attribution and again inside `saved::resolved_realm`, reintroducing inconsistent account selection. For client input `saved_search_set {"name":"Rare","text":"rarity=rare"}`, a concurrent persisted main-account change from Alice to Bob between those reads, followed by failure opening Bob’s facts, returns Bob’s failure attributed to Alice. The CLI repeats this pattern at `crates/acquisition-cli/src/saved_cmd.rs:80`. Resolve once inside the verb and carry that choice through its receipt and every subsequent failure.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 022

*The work under review (its commit's subject line):* roadmap: 2g's ledger row, round 6 built and its review pending

*Round:* first review of this piece of work

*The finding:*

- **P? — `crates/acquisition-store/src/age.rs:45`**: Both `ago` and `before` subtract timestamps unchecked, newly exposing JSON reads to overflow. An accepted account-index entry with `last_login: -9223372036854775808` makes `accounts` panic with overflow checks enabled, or report `0s ago` after wrapping. Use `saturating_sub` in both helpers and pin the extreme timestamp cases once.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 023

*The work under review (its commit's subject line):* audits: desktop-spike's rig and its bar, before any judged run

*Round:* first review of this piece of work

*The finding:*

- **P? — rig-1.patch:419, 1641, 1958 — Shape 1:** Answer provenance is incomplete: server responses retain only `basis.snapshot`, and locally answered scrolls log `basis: null`. A client scroll within held rows therefore has no recorded basis, while responses from different intent revisions cannot be distinguished by their logged identity. Carry the complete search basis through responses, held rows and every answered act.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 024

*The work under review (its commit's subject line):* daemon: one constructor, `Daemon::builder` (roadmap/briefs/4-0-life.md)

*Round:* first review of this piece of work

*The finding:*

- **[P?] crates/acquisition-daemon/src/daemon/tests/list.rs:174 — Shape 1: the remaining performance timeout violates the explicit done-when condition banning elapsed upper bounds throughout daemon tests.** Concrete input: the existing 20,000-job synthetic queue on a runner that takes over two seconds still panics despite producing the correct list. Calling this a performance budget or deferring it to #131 does not meet that condition or C137. Use the hang ceiling and retain the printed measurement.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 025

*The work under review (its commit's subject line):* (commit no longer in history)

*Round:* first review of this piece of work

*The finding:*

- **[P?] crates/acquisition-protocol/digest.rs:43 — shapes 1 and 2:** Watching only existing hashed files makes digest validation depend on build history. For build-source input, after a warm build, adding `crates/acquisition-store/src/leftover.rs.orig` triggers no watched change: the next build can succeed although a clean build refuses that same tree. Adding an unreferenced `.rs` similarly leaves the embedded revision behind the digest of its declared inputs. The build-name tests call `digest_under` directly, so they bypass the broken invalidation boundary. Smallest sufficient fix: restore directory tracking until equivalent membership tracking exists, and pin addition detection through Cargo’s actual rebuild boundary.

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

## Item 028

*The work under review (its commit's subject line):* arch-check: the daemon names the transport crate in the choke point's file alone, where a review row held what that crate exports (#434, part of #223)

*Round:* first review of this piece of work

*The finding:*

- **P? — REVIEW-CHECKLIST.md:26 — shapes 1, 10:** The retired export review is stronger than its replacement because transport items already reach other daemon files through `crate::ratelimit` re-exports. Concrete source input: add `Prepared::client(agent) -> reqwest::Client` in the transport crate, then call `crate::ratelimit::Prepared::client(agent).get(url).send().await` elsewhere in the daemon. Check 15 sees neither another `Production` nor a forbidden crate name, yet the send bypasses admission and the gate. Preserve the export review unless its replacement also covers capabilities exposed through re-exported types; the transport documentation’s confinement claim needs the same correction.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 029

*The work under review (its commit's subject line):* roadmap: the clock-dependent tests are built, review pending

*Round:* first review of this piece of work

*The finding:*

- **[P?] [crates/acquisition-store/src/lib.rs:4410], shape 3:** The required sweep leaves the unchanged re-ingest test asserting completion within five seconds; the committed account of #131 names elapsed bounds in the daemon and client, without disposing of this store instance. **Failing input:** the synthetic upstream tab containing 10,000 items, re-ingested unchanged while scheduling or CPU contention stretches execution beyond five seconds, fails despite correct ingest results. **Smallest fix:** retain the semantic assertions and timing diagnostic, remove the elapsed-time assertion, and adjust the test’s name and comment; alternatively, explicitly defer this instance with its evidence.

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

## Item 032

*The work under review (its commit's subject line):* verbs, cli: a plan's ages are derived once, and read at one instant (#211)

*Round:* first review of this piece of work

*The finding:*

- **P? — `crates/acquisition-verbs/src/refresh.rs:564`; shapes 3, 7.** The captured instant is lost at the frontend boundary, so fresh-plan ages still disagree. **Client input:** a normal refresh request compiled at second 1000 whose daemon quote returns at 1002 produces `Planned.ages.generated_at_age = "0s ago"`, but the CLI reads the clock again at `plan_cmd.rs:370` and prints `"2s ago"`. Selection rendering (`plan_cmd.rs:467`) and the web page (`web/mod.rs:1508`) do likewise. Carry the captured instant or computed spans alongside the plan and use them in fresh-plan rendering; loaded files should capture their own presentation instant.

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

## Item 035

*The work under review (its commit's subject line):* daemon: a client's submit is refused as stopping under the insert's lock too, so it cannot race daemon stop (#209)

*Round:* first review of this piece of work

*The finding:*

- **P? — [queue.rs:1047], shape 2:** The stop race remains because stop never takes `shared`. A client can pass this check, block during persistence, then have another worker call `begin_exit` before its insert completes; it still receives `Submitted` for work this lifetime cannot pick. Serialize client insertion and stop’s admission closure through one admission guard, preserving lock-free watchdog arming, and pin that overlap rather than only an already-stopped daemon.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 036

*The work under review (its commit's subject line):* values-1: the gate's two faults: the tree's re-export on one line each, and sum's definition ends where a pattern finds it

*Round:* first review of this piece of work

*The finding:*

5. **P? — [counts.rs:429](crates/acquisition-search/src/counts.rs#L429).** The new range of per-item values reaches an unchecked addition in `--sum`. For example, with a stored price amount of `10⁹`, the term `1000000000*sum(1000000000*price.amount)` contributes `10²⁷`. Ten such terms per item over 20,000 matching items give a bucket of `2 × 10³⁸` units. Every item fits, but the bucket panics with overflow checks or wraps without them. Check accumulation for both complete values and readable subtotals, and report a bucket that exceeds the supported range.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 037

*The work under review (its commit's subject line):* roadmap: 2g's ledger row, round 4 built and its review pending

*Round:* first review of this piece of work

*The finding:*

- **[P?] crates/acquisition-cli/src/main.rs:1147 — Shapes 4 and 6: whole-request account recovery is missing or broken depending on flag spelling.** With `bad.json` containing `{"scope":{"account":"Typo","realm":"pc"}}`, `search --request bad.json` suppresses every account offer, whereas `search --request=bad.json` offers commands that change only the selected store and subsequently fail with `account_mismatch`. Emit the parsed request with `scope.account` corrected for each known account, consistently across both spellings and `--next`.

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

## Item 044

*The work under review (its commit's subject line):* cli: a refusal's repeat offer is made from the parsed command — none for one that read stdin, the request itself for one read whole

*Round:* a later review, after a fix

*The finding:*

- **[P?] crates/acquisition-cli/src/search_cmd.rs:371 — Shape 3: CLI account recovery drops route-comparison evidence, although the MCP sibling now preserves it.** Given `--request route.json` containing `{"request":{"scope":{"account":"Typo","realm":"pc"}},"count":12}`, the refusal retains only `asked.request`; replay against an account holding one item silently omits `before.count: 12`, losing any `counted_at` too. Preserve the accepted envelope while changing its nested account, and pin CLI replay of a counted route.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 045

*The work under review (its commit's subject line):* audits: desktop-spike's rig and its bar, before any judged run

*Round:* first review of this piece of work

*The finding:*

- **P? — rig-1.patch:820, 973 — Shapes 1 and 2:** The late-frame judge measures the steady wheel together with subsequent jumps and pauses, despite the bar specifying the steady wheel alone. For persisted measurement input containing eight late intervals among 600 steady intervals, adding 350 smooth pause intervals changes a miss into a pass. Record and judge phase boundaries separately, with the display interval established outside the measured workload.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 046

*The work under review (its commit's subject line):* frontends-480: the review answered — the window says what the store holds and the two commands that fill it, every body carries it, and a restore after a login moves both files aside (#480)

*Round:* a later review, after a fix

*The finding:*

- **P? · Shape 3 · `crates/acquisition-desktop/src/page/draw.js:545`** — The chooser puts both commands in a paragraph inside a pane with `overflow: hidden`. In a narrow window, the policy JSON is a single long word that can extend beyond the pane and be clipped. The browser assertion reads `textContent`, which includes clipped characters. Give the chooser the wrapping and scrolling needed to read the entire command, as the list notice already has.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 047

*The work under review (its commit's subject line):* verbs: a frontend's writes of the facts go through one door, which refuses where a daemon could be hurt (#212)

*Round:* first review of this piece of work

*The finding:*

- **[mark removed]** `crates/acquisition-store/src/world.rs:376` · Shape 1. Daemon startup deletes any file with a nonempty name between `daemon.` and `.lock`. A persisted file such as `daemon.previous.backup.lock` is deleted even though no contract revision could have produced that name. Restrict cleanup to the revision filename format and pin preservation of a near-match containing data.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 048

*The work under review (its commit's subject line):* diagnose: a journal the daemon could not open is its words, never a path

*Round:* a later review, after a fix

*The finding:*

1. **P? — [diagnose.rs:355], shapes 1 and 2:** The journal fix still exposes the failed journal’s directory when the diagnosing frontend has different settings. Start the daemon with an unwritable `ACQ_JOURNAL=/srv/private-runs/sends.jsonl`, outside its home, store and log directories, then diagnose from a shell with `ACQ_JOURNAL` unset: `/srv/private-runs` survives in both output forms. The new test shares the knob between processes, narrowing the saved review’s failing case; the commit acknowledges this remainder. Smallest sufficient fix: report the daemon’s configured journal path separately from its failure text, use its directory for redaction, and pin the differing-environment case.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 049

*The work under review (its commit's subject line):* tests: ten tasks counted through both doors, one golden the reader's journal

*Round:* first review of this piece of work

*The finding:*

- **P? — [counted_tasks.rs:601], shapes 1/2:** Several predicates establish word presence rather than the wanted fact. An MCP answer containing `"sockets":[]` passes task 5 despite losing Kaom’s seeded sockets; similarly, line 423 accepts `poe2` anywhere alongside `undecided` about a pc item. These share one cause: predicates must associate the requested value or status with its subject in the frontend answer.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 050

*The work under review (its commit's subject line):* daemon tests: the rails through the door (t5-r5b)

*Round:* first review of this piece of work

*The finding:*

- **P? — [harness.rs:1469], shapes 1/2:** The account fixture can discard an unexpected request before its wire record sees it, contrary to Do 1. A daemon-to-fixture `POST /token` missing `grant_type`, `code`, or `refresh_token` panics at a map index before the record at line 1483; that detached handler is never joined. This weakens the bait used for client and persisted-input refusal scenarios. Smallest fix: record receipt before decoding the grant and handle missing fields without indexing panics.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 051

*The work under review (its commit's subject line):* web: the pages' words — hover text, the search that ran, a listing control's value

*Round:* first review of this piece of work

*The finding:*

- **P? — [web/mod.rs:3289], shapes 2 and 3:** The carried search survives links but is omitted from the tabs/characters list’s GET form. **Failing client interaction:** run `search?realm=pc&text=class%3Arings`, visit Stash tabs, then open a tab or press Show; the submission drops `from`, and Search returns to the empty form. The new test examines `href`s, missing these submissions. Saved’s “list every one” also drops the search through `saved_links`. These share incomplete propagation across navigation makers. Carry the search through each place’s self-navigation fields and test actual form submissions and list expansion.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 052

*The work under review (its commit's subject line):* mcp: `refresh_plan` takes a `selection` in place of the policy

*Round:* first review of this piece of work

*The finding:*

- **[P?] `crates/acquisition-search/src/describe.rs:674`** — Narrowed answers now remove the previously unconditional `totals` string, violating the rule that JSON changes are additive. Input: `describe({"names":["fields"]})`, or `acq search --describe fields --json`; consumers expecting that string now receive no field. Smallest fix: retain `totals` in existing answers while adding support for requesting it explicitly.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 053

*The work under review (its commit's subject line):* pricing: describe says what a container row's receipt counts (#171)

*Round:* first review of this piece of work

*The finding:*

- **[P?] `crates/acquisition-plan/src/pricing.rs:864` — shape 1: character receipts count only the default realm.** Concrete client input: set or clear `character/ch2` when persisted facts hold that character and its equipment in `poe2/Standard`; `realm_of` defaults the realm-less character address to pc, and `show_view` returns none, silently omitting the counts despite readable facts. Smallest fix: derive the character’s realm from the facts before building its report, with a non-pc character pin.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 054

*The work under review (its commit's subject line):* network: C190 loses its closed-for-good state; a closed route's cooldown doubles to a cap and stays (#291)

*Round:* first review of this piece of work

*The finding:*

- **P? — `crates/acquisition-cli/tests/apply_loop.rs:325`, shapes 2 and 10:** The replacement test does not establish that the apply keeps waiting, because it kills the client and discards its exit status after receiving one progress line. A regression that reports progress and immediately returns an error still passes; the later `result --wait` only proves the daemon retained the jobs. Keep the original client through the reset and require it to finish successfully, using the harness’s process guard and deadline.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 055

*The work under review (its commit's subject line):* process-470: the cold review answered by removing the writer — the road keeps numbers alone, and the tool prints them with their titles

*Round:* a later review, after a fix

*The finding:*

- **[mark removed]** On a checkout without `gh` on `PATH`, `subprocess.run` raises `FileNotFoundError` before the command can print its numbers-only fallback. Handle failure to launch `gh` through the same fallback as a failed GitHub request.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 056

*The work under review (its commit's subject line):* values-1: the gate's two faults: the tree's re-export on one line each, and sum's definition ends where a pattern finds it

*Round:* first review of this piece of work

*The finding:*

1. **P? — [eval.rs:888](crates/acquisition-search/src/eval.rs#L888).** Weighted comparisons convert the exact result to `f64` before testing it. On an item with `ilvl=1`, the client query `sum(100000000*sum(100000000*ilvl), ilvl)=10000000000000000` matches even though the sum is `10000000000000001`. The sort retains the distinction. Compare the bound and the result without losing a unit, and preserve that distinction in the reported value.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 057

*The work under review (its commit's subject line):* daemon tests: sessions.rs and the cancel family as scenarios, the retirements (t5-r4)

*Round:* first review of this piece of work

*The finding:*

- **P? — [sessions.rs:185]:** All components using `session_daemon` now journal, but none runs the journal teardown required by `TESTING-NOTES.md`. For example, the gate-slot component sends a synthetic `GET hold-route` without a probe—something the contract oracle would reject—yet its journal goes unread. End the components through the applicable teardown and adapt the synthetic route fixture to satisfy that contract.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 058

*The work under review (its commit's subject line):* store, roadmap: two guarantees written without their exceptions, and the brief's three sentences settled

*Round:* a later review, after a fix

*The finding:*

- **[P?] [listing.rs:1762]:** Unreadable JSON rows reach report metadata but never enter the manual-resolution index, violating the checklist’s “fall-through past an unreadable row.” **Failing persisted input:** an item’s own price value is `{nope`, while its public tab names a price; the tab price wins instead of becoming unresolved. A readable inherited manual price can likewise win incorrectly. The same omission excludes these rows from accounting and status text. Include their addresses in `Rows.unreadable` and `RowAccounting`, and pin a damaged row on an actual subject through resolution.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 059

*The work under review (its commit's subject line):* next-b2: a refusal's remedy reaches the reader by every route, and a person's act names its world

*Round:* a later review, after a fix

*The finding:*

- **P? — [crates/acquisition-verbs/src/frontend.rs:373], shapes 3 and 6:** Omitting `ACQ_PROVIDER` for `ggg` lets the remedy inherit the terminal’s provider. Concrete case: client request `tabs {}` against a real-mode MCP with an empty persisted index under `<local path>` returns `ACQ_STORE_DIR=<local path> acq auth`; pasted into a terminal exporting `ACQ_PROVIDER=mock`, it targets `<local path>`, leaving the real-mode refusal unresolved. The shared command maker must explicitly select the captured provider, including `ggg`, and pin this case with an opposing terminal provider.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 060

*The work under review (its commit's subject line):* poe2-prep: the first-contact checklist for the day GGG documents PoE2 stashes

*Round:* first review of this piece of work

*The finding:*

- **P? — `roadmap/poe2-first-contact.md:39`, `:129`:** The checklist puts the gate on the wrong side of its prerequisites, both before preparation and before publication. Following its order with an existing live daemon builds during that daemon’s lifetime because the skill’s “Before” comes next; after recording and committing the contacts, it pushes before gating that final tree. Run the skill’s cleanup before any build or gate, and gate the tree containing the committed evidence before pushing.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 061

*The work under review (its commit's subject line):* daemon: a client's submit is refused as stopping under the insert's lock too, so it cannot race daemon stop (#209)

*Round:* first review of this piece of work

*The finding:*

- **P? — [queue.rs:352], shape 2:** Skipping an unreadable persisted child lets its parent report success without that child. The new fixture already supplies the failing input: running parent 11 holds a successful deferred outcome, while child 12 has state `paused`; restore drops child 12, then `maybe_finish_parent` records success with zero children. Preserve the unresolved dependency or fail the parent as unreadable/interrupted, and assert the parent’s result in this fixture.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 062

*The work under review (its commit's subject line):* docs: the instructions answer what #228's sitting stopped on

*Round:* first review of this piece of work

*The finding:*

- **P? — audits/governance-2026-11/seat/README.md:186,191 (shapes 1, 3):** Two stops are marked fixed by a future close, but their conflicting instructions remain at this commit. For “Start the next step,” `roadmap/README.md:34` and `:50` still offer different queues; for “Fix issue #200,” `:70` still says `trigger:step` issues wait for the next step in their area. Both share one cause: promised road changes are counted as fixes before landing. Apply the two promised road edits, or file these unresolved stops as issues and correct their fates.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 063

*The work under review (its commit's subject line):* mcp: `refresh_plan` takes a `selection` in place of the policy

*Round:* first review of this piece of work

*The finding:*

- **[P?] `crates/acquisition-mcp/src/main.rs:1055` (shape 1)** — The new selection branch returns plans containing unsupported PoE2 stash work. Input: `refresh_plan({"realm":"poe2","selection":{"tabs":"all"}})` produces a `ListStashes` action through `select_tabs`; `apply_plan` then encounters the daemon’s realm refusal, including refusal of any accompanying character work. Smallest fix: validate tab selections against `Family::Stashes.accepts` in the shared selection compiler and refuse them before returning a plan.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 064

*The work under review (its commit's subject line):* daemon, tools: a bound's expiry never waits behind its future's budget, and check 12 reads every spelling of tokio's timers (roadmap/briefs/151-stuck-verdict.md; the review at 2c5cd9aa, roadmap/reviews/151-stuck-verdict-82ac4f4c.md)

*Round:* a later review, after a fix

*The finding:*

- **[mark removed]** Check 12 still permits production Tokio timers through a crate alias despite claiming enforcement “under any spelling.” Concrete source input `use tokio as runtime;` followed by `runtime::time::sleep(std::time::Duration::ZERO).await` matches none of the three patterns, allowing a timer invisible to the door’s clock accounting. Enforce an unaliased Tokio root for production imports, including grouped crate renames, or resolve aliases before checking; add a breaker for this case.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 065

*The work under review (its commit's subject line):* trade-rows: a bound on Map Tier says the maps it cannot read (#47)

*Round:* first review of this piece of work

*The finding:*

1. **[mark removed]** [trade-translate.toml:216](crates/acquisition-search/tests/trade-translate.toml#L216) pins an Armour 99 item as added and an Armour 100 item as dropped for a client minimum of 100, although both stored items already have 20% quality. At that quality the site uses the displayed defence directly. The same applies under the enchant that removes quality’s effect on defences. Keep those items on their original side of the bound, and pin the rounding uncertainty with below-20% items whose defences actually require conversion.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 066

*The work under review (its commit's subject line):* daemon: a login finalised under an unwritable index leaves nothing to restore (C144, pinned)

*Round:* first review of this piece of work

*The finding:*

- **[P?] [annotations.rs:1267]:** A caller-supplied destination such as `Path::new("backup.db")` now produces an error after successfully publishing the backup on Unix. Its parent is `Some("")`, so `sync_dir` calls `File::open("")`, which fails; retrying then encounters the existing backup. Normalize an empty parent to `"."` in the shared helper and pin export to a bare relative filename.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 067

*The work under review (its commit's subject line):* daemon tests: the harness's duplicates are one, and the exempt-route set has one source under a check (t5-r5c)

*Round:* first review of this piece of work

*The finding:*

- **Finding — P?:** [tools/arch-check.sh:534], shape 1 and the checklist’s partial-reader fault: `names()` silently ignores single-quoted Python entries while claiming equality of the whole set. Concrete source-file input: `NO_PROBE = {"oauth-token", "profile", "league", 'stash'}` passes this comparison although the verifier now wrongly exempts `stash`. Both Python copies share this cause. Parse the complete set with `ast.literal_eval`, require string members, and add a mixed-quote drift breaker.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 068

*The work under review (its commit's subject line):* mock: a divisor for the rate-limit windows, behind a measurement (roadmap/briefs/time-residue.md, Do 4; #131)

*Round:* first review of this piece of work

*The finding:*

- **P? — [mockggg.rs:657], shape 1:** The in-process mocks do not reliably “keep” divisor 1; they inherit the environment. With `ACQ_MOCK_WINDOW_DIVISOR=10` exported, `list_matches_the_per_job_walk_on_a_mixed_queue` and `quote_projects_per_scope_reserves_nothing_and_names_what_it_cannot_see` receive shortened windows despite retaining assertions requiring the originals. This is process-configuration input, not client, persisted, or GGG input. Smallest fix: let in-process fixtures explicitly select divisor 1 through a constructor argument, retaining environment parsing for daemon startup.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 069

*The work under review (its commit's subject line):* audits: W4c's record taken again on the tabs as a pane

*Round:* a later review, after a fix

*The finding:*

- **P? — crates/acquisition-desktop/tests/window.rs:1662 (shape 2):** Directly setting `scrollTop` still reveals content that a user cannot scroll to, preserving the weakness the prior review named. With the existing client-input fixture of 60 long-named searches at 800 × 500, changing the strip to `overflow-y: hidden` would still satisfy the helper: programmatic scrolling works, and `scrollHeight > clientHeight` remains true. The pin must drive wheel input over the strip and check that it moves and exposes the controls.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 070

*The work under review (its commit's subject line):* process: the seven rulings a hook, a gate stage or a workflow holds retire to their holders (#337)

*Round:* first review of this piece of work

*The finding:*

- **[mark removed]** The retired-line checker validates extracted backticks rather than the whole holder list. For locally authored registry input, appending `, tools/missing.sh. *Why:* retained reason.` after C196’s ticked holder passes: the missing file and forbidden reason are ignored. Require the entire tail to contain only ticked holder paths and punctuation; stage a breaker with prose after `*Held by:*`, alongside the existing before-marker case.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 071

*The work under review (its commit's subject line):* daemon: a client's stash job for a tab its stored listing does not name is refused

*Round:* first review of this piece of work

*The finding:*

1. **[mark removed]** [daemon/queue.rs:1276], **shape 4**: a substash refusal recommends refreshing the wrong listing. With persisted parent `M` naming `S1`, a client requesting newly available `S9` is refused; following the suggested `stashes` job preserves those substash rows, so the retry remains refused. Recommend fetching `M` itself to refresh its substashes, and pin that recovery sequence.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 072

*The work under review (its commit's subject line):* daemon, store: a list page chosen by size before its rows are built (roadmap/briefs/56-list-paging.md)

*Round:* a later review, after a fix

*The finding:*

- **[P?] crates/acquisition-daemon/src/daemon/queue.rs:793 — shapes 1, 2:** `list_rows_built` counts returned rows rather than materialized rows, so `c166_no_row_past_a_page_is_built` cannot detect the original memory failure. Concrete client/persisted input: the test’s `finished`, `limit: 1` request over three persisted jobs still reports one build if eager table reads return all three and discard two. Eager memory cloning likewise remains invisible. Count actual memory clones and table-row materializations, including discarded candidates, and retain the existing small-budget assertions.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 073

*The work under review (its commit's subject line):* frontends-471: the review answered — the smoke's window line says what it showed, its versions are the archive's name's, its cleanup reads nothing inherited, and the install section says which archive holds the window (#471)

*Round:* a later review, after a fix

*The finding:*

- **[mark removed]** Initializing `desktop` and `dir` fixes the inherited-environment fault, but the commit describes the regression check only in its message. Removing either initializer leaves the normal release smoke green. Pin the early archive-failure case with a live sentinel PID and a marker-producing `acq` in the inherited directory, and require both to stay untouched.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 074

*The work under review (its commit's subject line):* search: the 3.30 regeneration, every table at poe1@52980e52 and the captures of 2026-11-17 (#276)

*Round:* first review of this piece of work

*The finding:*

- **P? — `crates/acquisition-search/tests/trade_forms.rs:434`, shapes 1 and 2:** The new gap exemption hides false negatives that the translation still labels exact. Client input asking for `explicit.stat_661376813` misses a persisted Rotgut displaying “Gain Onslaught for 2 seconds per Frenzy Charge consumed on use”; `explicit.stat_3714207489` similarly misses Daresso’s Defiance. Both plural displays remain in the fixed 3.30 export; its upstream `trade_stats` joins disappeared. The fallback rules supply neither plural. Smallest fix: retain capture-evidenced forms in the hand table whenever the export loses their join, and restore the assertion that these six captured lines match.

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

## Item 077

*The work under review (its commit's subject line):* search: the sitting of 2026-11-17 landed — the Viscera sizes, the oracle's rows, the counts (#282)

*Round:* first review of this piece of work

*The finding:*

- **P? — `crates/acquisition-search/tests/trade_forms.rs:347`, shape 2:** The expanded test exempts new upstream lines because their IDs changed historically, although their captured wording is current. For example, `za01[8]` carries the new “five Allies within 6 metres” Onslaught wording, but the unconditional moved-ID branch skips its presence check; the oracle’s name/type query does not check that modifier either. A regression matching this line could therefore pass both tests. Restrict the stale-wording exemption to captures predating the patch and evaluate newer captures normally.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 078

*The work under review (its commit's subject line):* search: the module docs hold mechanism and cite the registry by id (#65)

*Round:* first review of this piece of work

*The finding:*

1. **P? — `crates/acquisition-store/src/lib.rs:138`, shapes 3, 7:** The retained restart summary still says running jobs replay apart from its listed exceptions, contradicting the corrected daemon documentation. **Persisted input:** a running stash job named by a fault marker fails without replay under `restore_jobs`. Replace this second replay specification with a pointer to `restore_jobs`’s authoritative description.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 079

*The work under review (its commit's subject line):* cli: the login waits on the daemon's flow, with no deadline of its own

*Round:* first review of this piece of work

*The finding:*

- **P? — crates/acquisition-cli/tests/error_kind.rs:175:** The new process test leaves its lazily spawned daemon running when `Scratch` is dropped (“a test that owns what it does not clean”). Input: the ordinary `ACQ_LOGIN_WITHIN=0` run exits while the daemon retains its database, lock and log handles until idle shutdown; on Windows, scratch deletion can fail and leave files behind. Smallest fix: hold a cleanup guard that stops the daemon before scratch removal, including on assertion failure.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 080

*The work under review (its commit's subject line):* audits: the window's bar taken on its last product commit, the launch measuring each reload's gap

*Round:* first review of this piece of work

*The finding:*

- **[mark removed]** The card comparison checks only its names, so two persisted items with identical names but different modifiers or notes can leave the previous card displayed while the click passes. Compare the card’s rendered sections and location with the answering document, as decision 2 requires.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 081

*The work under review (its commit's subject line):* daemon tests: sessions.rs and the cancel family as scenarios, the retirements (t5-r4)

*Round:* first review of this piece of work

*The finding:*

- **P? — [sessions.rs:740], shape 10:** The successful-refresh generation assertions were retired without a holder, explicitly acknowledged by `26e92b66`’s “held by no boundary surface” line. For a successful upstream grant, the replacement’s username, save and journal assertions do not establish that the session generation stays unchanged while both token generations advance. Keep those assertions in an existing component test’s successful-refresh path and name that holder.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 082

*The work under review (its commit's subject line):* frontends: a main account, taken where several are known and none is named (#246)

*Round:* first review of this piece of work

*The finding:*

- **P? — `crates/acquisition-mcp/src/server.rs:831`, shape 3: Saving a search without a realm silently takes the main account without disclosing it.** Client input `saved_search_set {"name":"Rare","text":"rarity=rare"}` resolves the realm through `saved::resolved_realm`, which calls `Frontend::account` directly and bypasses `took_main`; both its receipt and subsequent refusals lack attribution. Carry the chosen-account metadata out of realm resolution and through the receipt/refusal path on both frontends.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 083

*The work under review (its commit's subject line):* verbs: the read-only door says what an account has not had yet and the act that makes its file (#410)

*Round:* first review of this piece of work

*The finding:*

- **P? · [frontend.rs:420](crates/acquisition-verbs/src/frontend.rs#L420) · Shape 6.** The remedy discards the resolved account’s UUID and prints its username. If the persisted index contains two accounts named `Alice#1234`, the desktop can select either by UUID, but the printed `acq policy --account 'Alice#1234'` returns `ambiguous_account` and creates neither file. Print the resolved UUID as the selector and pin this case with two same-name accounts.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 084

*The work under review (its commit's subject line):* store-backup: the two refusals that freed a facts file say move, and what a refresh does not fetch

*Round:* first review of this piece of work

*The finding:*

- **P? — crates/acquisition-cli/tests/store_answers.rs:788, shapes 1 and 2:** The mock rehearsal does not establish the brief’s concurrent backup and full-document restoration requirement. The refresh can finish before backup starts, and the final assertions at line 880 compare only three counts: changed first-seen times, different event contents, or missing saved-search contents could pass. Establish the overlap and compare the backup’s documents with the restored documents, including unlimited events and removed items.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 085

*The work under review (its commit's subject line):* spike: the window rig and its bar, before any judged run

*Round:* first review of this piece of work

*The finding:*

- **P? — `audits/web-2026-11/spike/rig-1.patch:57`, shape 2.** The measure filters rows by their declared index before checking their physical position, so it can miss a visibly misplaced row. Concrete local-fragment input: row 0 appears at visible slot 100 for one frame; its index falls outside the expected range, so it counts only as missing and can fit within the permitted 1% instead of voiding the run. **Smallest fix:** check every physically visible row’s position against its declared index before excluding indices outside the expected range.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 086

*The work under review (its commit's subject line):* audits: the window's bar taken with the tool its review left, the scrolls' overlap said as measured

*Round:* a later review, after a fix

*The finding:*

- **[mark removed]** An unseen intermediate page can still satisfy the reload wait because half a second with an unchanged origin does not establish completion of the latest navigation. For driver-issued reloads, if the first page is unobserved during the quarter-second poll, then becomes drawn while the second reload remains pending for over 500 ms, it is accepted as the second page; the second page’s gap is omitted. Track navigation identity and completion explicitly, collect each page’s gap, and pin this delayed-navigation schedule.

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

## Item 089

*The work under review (its commit's subject line):* governance: process rulings as a registry area, the road cut to state, briefs that carry commands

*Round:* first review of this piece of work

*The finding:*

- **P? — `.claude/skills/cold-review/SKILL.md:67` — shape 3:** The unconditional exemption for document-only rounds contradicts the registry’s exception for cuts or moves across many files. Following this skill would exempt this very commit, although `decisions/process.md:23` requires its review. Refer to that registry rule instead of restating an incomplete exemption.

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

## Item 092

*The work under review (its commit's subject line):* mcp: the spelling table retires, with nothing left for it to spell (#178)

*Round:* first review of this piece of work

*The finding:*

- **P? — crates/acquisition-daemon/src/daemon/start.rs:395 — shape 4.** Removing the CLI commands also removes the recovery instruction, and no adapter restores it. A second daemon started against an occupied world now reports only why it cannot start; the client’s startup-log excerpt carries that same dead end. This meets local process state, not client, persisted or upstream input. Smallest fix: add frontend-neutral guidance to use the existing daemon or have a person stop it before retrying, and pin that guidance in the existing world-lock refusal test.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 093

*The work under review (its commit's subject line):* sheet: round zd, nine searches asking the site what it takes of a link it did not write (#303)

*Round:* first review of this piece of work

*The finding:*

- **P? — tools/trade-sheet.py:2811, shapes 2 and 8:** The encoding guard checks freshly composed links, while verification accepts committed links solely by decoded query equality, so it does not protect the bytes the sitting actually opens. Concrete persisted input: replace zd02’s committed URL with the default encoding of the same query; `same()` accepts it, `kept()` preserves it, and the new guard still checks the independently generated stored encoding. The control encoding can therefore masquerade as the experimental one. Validate the required encoding properties on the committed URLs, and pin rejection of that substitution; likewise preserve the serialized key order that zd06 tests.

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

## Item 099

*The work under review (its commit's subject line):* daemon: a status row carries its account's id, and a check is headed by the account it checked (#448)

*Round:* first review of this piece of work

*The finding:*

- **P? — `crates/acquisition-daemon/src/daemon/server.rs:79`:** A successful check can fall back to an account it never checked. Concrete client input: with A and B live, send `AuthCheck { account: A_uuid }`, then concurrently log A out after its refresh lands but before `auth_status_of` reads the sessions. The lookup misses A and substitutes B; the CLI consequently prints “session verified for B.” The refresh landing releases its credentials lock before returning, so this interleaving is permitted. A successful check must preserve the identity actually verified; a vanished session must never cause another account to be substituted. Pin this interleaving.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______

## Item 100

*The work under review (its commit's subject line):* frontends-480: the second review answered — the window prints no argument it does not know: one line that shows the account's sync policy (#480)

*Round:* a later review, after a fix

*The finding:*

- **P? · Shapes 2 and 6 · `crates/acquisition-cli/src/plan_cmd.rs:113`** — In a POSIX shell, the window’s provider and store assignments apply only to `acq policy`. With no persisted policy, its answer prints a bare `acq policy set`. If the terminal defaults to another store, pasting that second line either fails to find the account or writes a policy in the other store if the same account exists there. Preserve the window’s world through the suggested write. The desktop test at `crates/acquisition-desktop/tests/window.rs:543` checks only the command prefix. Run the returned line from a terminal pointed at a different mock store and check which store received the write.

*Class:* ______  *Second class (optional):* ______  *One line of reason:* ______
