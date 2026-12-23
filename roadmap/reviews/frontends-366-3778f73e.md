**90bc026aa..3778f73e5 — The brief’s done-when does not hold.**

## Findings

1. **P2 — `crates/acquisition-verbs/src/onward.rs:487` (shape 1).** The offer says “this plan, applied” even when its command recompiles the policy. A client previews a budgeted plan, another command changes the policy or fetches a tab, and the offered bare `--apply` can execute different actions. `plan_cmd.rs:532–539` confirms the distinction. Describe recompilation explicitly and reserve the promise of applying the reviewed plan for file-backed offers. Ordinary use, whenever state changes between preview and application.

2. **P2 — `crates/acquisition-verbs/src/onward.rs:836` (shape 6).** Every successful price write offers `price show`, including a write whose receipt already establishes `in_facts: false`. For example, `acq price set item/missing exact 4 chaos` can write intent successfully, but the offered read returns `not_found` through `pricing.rs:608–616`. Suppress that offer when the receipt establishes the target is absent, on both surfaces. Real accounts encounter this with mistyped or not-yet-fetched targets.

3. **P2 — `crates/acquisition-cli/src/store_cmd.rs:1070` (shape 3).** A partial restore offers another restore without putting the prerequisite human action in `next`. With an existing intent file, the text at lines 1224–1227 tells the person to stop Acquisition and move the file and its sidecars aside. Repeating the offered request alone leaves the file standing again. Carry that prerequisite in `next` through the shared act maker. Ordinary recovery from a backup into a populated store.

4. **P2 — `crates/acquisition-cli/src/jobs_cmd.rs:405`, `crates/acquisition-cli/tests/offered.rs:570` (shapes 1, 3).** The classification table calls `acq result ID --json` prose, although `words.rs:823–827` explicitly directs the reader to run it to list every child ID. A refresh with eleven skipped children prints the parent-result command, while its document offers no such request. Make the parent-result read an offer wherever the report directs the reader to it, and exercise that branch. Real accounts with large refreshes and changed stash listings can encounter this.

5. **P2 — `crates/acquisition-cli/src/store_cmd.rs:66`, `crates/acquisition-verbs/src/jobs.rs:965`, `crates/acquisition-verbs/src/onward.rs:622` (shape 3).** Several human actions remain exclusive to text because the document independently selects which act to report. With one persisted account and one unpersisted account, absent-daemon `auth status` prints `acq auth` but `.all()` suppresses `next`. A `NotLoggedIn` job likewise names login without a `next`, and simultaneous daemon halt and refresh failure lose the login instruction. Derive text and `next` from the same applicable actions, including combinations. The first two cases occur in ordinary multi-account or expired-session use. The simultaneous daemon conditions are rare.

6. **P2 — `crates/acquisition-verbs/src/onward.rs:706`, `crates/acquisition-cli/src/price_cmd.rs:86`, `crates/acquisition-mcp/src/server.rs:616` (shapes 1, 7).** `price status` reads persisted policy again after `Held::read` has already read it, and `covers` treats an unreadable policy or read failure as definite noncoverage. An empty league with a newer unreadable policy can therefore report unreadable coverage and then assert that the policy does not cover the league. A concurrent policy edit can also split the document across revisions. Use one `PolicyRead` for holdings and offers, and distinguish unknown coverage from known absence. Real accounts encounter this after incompatible policy changes or concurrent writes.

7. **P3 — `crates/acquisition-cli/tests/offered.rs:135–165`, `crates/acquisition-mcp/tests/offered.rs:18–29` (shapes 1, 2).** The replay tests do not establish their stated coverage. Both choose `undo` **or** `clear`, skipping the latter when both exist. The CLI accepts any non-usage failure for `price status` and `store characters` because it searches every argument for a daemon verb, and checks only successful exit for the filtered tabs replay. The MCP explicitly accepts refused submissions. Replay each alternative against an independent starting state, classify daemon needs by the actual command, assert the expanded selection, and exercise MCP submissions against a mock daemon. Test-only exposure, present in the committed rows.

8. **P3 — `crates/acquisition-cli/src/saved_cmd.rs:26–46,232–237,249–289,314–328` (shape 7).** Saved-search text still constructs its own run, clear and expansion commands while JSON separately constructs offers. For example, `saved show` creates its clear from the row in both `show_text` and `onward::saved_search`. Build the offered document before choosing the rendering and read its commands from there, as brief decision 3 requires. Every saved-search user traverses the duplicated path, although the current spellings agree.

## Cases the brief accepts

- A plan read from stdin has no apply offer because its input is spent.
- MCP cannot apply a newly compiled plan by league or wait for a job through a blocking result tool.
- A command needing a user-selected value stays in words, including policy values and the first N rows.
- `store events` text corresponds to summary JSON, while bare JSON retains the event list.
- An unnamed realm or league can be resolved when an offer is sent, with the existing ambiguity refusal where necessary.
- Shop audit expansion, search continuations, diagnostic prose and the daemon’s own sentences remain outside this step.

## What I did not check

Execution, gate status, test counts and `bothy.py check` — **not verified**, as requested for this read-only review.

## Nitpicks

Finding 8 is a maintenance nitpick in its present behavior. The simultaneous halt and refresh failure in finding 5 is unlikely in practice. The other cases warrant correction.

## Brief and review prompt

The MCP done-when should specify whether a deliberate no-daemon refusal counts as successful replay, since the current test and the brief disagree.

The brief should distinguish a command that recompiles a plan from one that applies the reviewed envelope, particularly in the offer’s description.
