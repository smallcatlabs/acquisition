`a51bc7af6^..4a073ed2a` — the brief’s done-when does not fully hold. The budget’s promised progress and the accuracy of the plan and user-facing guidance need fixes.

## Findings

- **P1 — `crates/acquisition-plan/src/lib.rs:2197,2312` (shapes 1, 2).** A cut command can fetch exactly the same things when repeated. With two previously fetched tabs whose fetches share a second, `acq refresh tabs --max-requests 2` sends the listing and the first tab. If that fetch lands in the same second, the stable sort preserves the tie and the offered command selects the first tab again. The tests at `crates/acquisition-verbs/tests/daemon.rs:468` exercise previously unfetched alternatives, which outrank the newly fetched tabs. Break equal-time ties using fetch response order and pin progress with previously fetched, tied targets. Real accounts can meet this with fast successive requests, particularly automated callers.
- **P1 — `crates/acquisition-plan/src/lib.rs:2671` and `crates/acquisition-verbs/src/words.rs:464` (shape 1).** The plan counts pages as work that `--pages` would add without judging their age. With a fetched map tab and a fetched nonempty page, `acq refresh tabs --type MapStash --never-fetched --plan` can say nothing needs fetching and also say that `--pages` fetches the omitted page. Adding it fetches nothing. Either count the pages that would actually become fetches under the requested age or describe the count as omitted inventory and qualify the remedy. Ordinary use of age filters on populated map tabs.
- **P2 — `crates/acquisition-cli/src/plan_cmd.rs:838–871` (shape 1).** A round whose entire cut is already spent ends the command even when its budget could still fetch other selected targets. For example, with a fresh listing, two stale tabs, `--older-than 1h --max-requests 1`, and another client fetching the first tab between compile and spend, this command sends nothing and reports its budget spent. Reconcile landed work before deciding whether to continue, distinguish queued work, and charge only submissions by this command. Real accounts sharing a daemon between frontends can meet this intermittently.
- **P2 — `crates/acquisition-plan/src/request.rs:25,61` (shape 2, strict parsing).** The new object-only facet reader leaves two ways for malformed MCP client input to select everything. `{"request":[{}]}` deserializes `RequestWords` positionally as an all-tabs request, and `{"request":{"tabs":{"ids":null}}}` treats the supplied ids as absent. Require the documented request object and reject a supplied non-list `ids` before an empty filter acquires meaning. This affects agents constructing requests incorrectly. The saved-plan round-trip check protects that separate input path.
- **P2 — `README.md:281,329–342` and `crates/acquisition-cli/src/cli.rs:551,568` (shapes 1, 3).** The README still gives the policy-first rule for every single-league verb and calls the list a dry run without qualifying the place. With a policy naming Settlers and facts held only in Standard, `acq tabs --type PremiumStash` and `acq refresh tabs --type PremiumStash` concern different leagues. The command help also implies that the list accepts the same positional ids. State the new commands’ exception, require the same resolved place for the comparison, and limit the equivalence to filter and age words. Ordinary use during a league transition.
- **P3 — `crates/acquisition-verbs/src/words.rs:458–463` (arithmetic).** The new page totals sum unchecked and cast a `u64` page count to `i64`. A hand-edited plan with two `pages_left_out` entries carrying `i64::MAX` and `1` items passes the new envelope checks and overflows during text rendering, panicking with overflow checks or displaying a negative total otherwise. Validate representable nonnegative counts and checked totals when reading the plan. Hand-made plan input, or implausibly large upstream counts.
- **P3 — `crates/acquisition-mcp/src/server.rs:513` and `crates/acquisition-cli/src/cli.rs:661–664` (shapes 1, 3).** The MCP description promises a recomputed `remaining_requests` on replay although request plans deliberately return null, and the CLI promises an immediate age-filtered rerun sends nothing even when a budget left work out. Qualify both promises by the plan kind and whether the command completed its selection. Ordinary agent and CLI use, with the defect confined to the wording.

## Cases the brief accepts

- A list and a refresh can resolve different places until policy removal. The misleading description of that difference is the finding above.
- An age-filtered refresh can fetch a target disputed by a newer listing that the list omits.
- A reviewed plan and an MCP apply execute one round, leaving newly discovered targets for another request.
- Empty page stubs with no stored items require no fetch, and a fresh parent need not be fetched for its pages.
- The budget bounds logical requests. First-contact probes, OAuth traffic and wire retries remain outside that count.
- The old selection and policy paths retain their own resolution and compilation rules.

## What I did not check

Gate, test execution, generated-reference reproducibility and runtime behaviour — **not verified**, as required by the read-only review.

## Nitpicks

The overflow finding is unlikely in practice. The wording-only findings are small fixes, though their examples occur in ordinary use.

## Brief and prompt

The brief should distinguish pages omitted from the selection from additional requests that enabling pages would authorize under an age filter.

The progress guarantee should specify how equal fetch timestamps and concurrent work affect a repeated command.
