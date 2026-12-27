`578992b36^..30b0a48b9` — **The fix round’s done-when does not fully hold.** The concurrent-fetch finding remains, and its new test depends on timing.

## Findings

- **P2 — `crates/acquisition-cli/src/plan_cmd.rs:838–872` (shape 2).** The fix removes the false budget-spent message but still ends a request when another client has already fetched its entire first round. With a fresh listing, two stale tabs and `--older-than 1h --max-requests 1`, another client landing the first tab between compile and spend leaves this command sending nothing despite an available request and a stale second tab. The commit explicitly retains termination to bound the loop, but the new test stages queued work only. Recompile after demonstrable landed progress, distinguish queued work, and charge only this command’s submissions. Real accounts sharing a daemon can encounter this intermittently.
- **P2 — `crates/acquisition-cli/tests/refresh_request.rs:355–390` (shape 2).** The new test assumes twenty detached submissions keep another job pending through two more CLI invocations. The mock runs on `SystemClock` (`crates/acquisition-daemon/src/mockggg.rs:659–661`), so a delayed runner can let the holding job finish before either assertion. Force the pending state through a controlled interleaving or clock, as C137 requires. This affects tests on slow or heavily loaded machines.
- **P3 — `crates/acquisition-cli/src/cli.rs:665` (shape 1).** Completing a selection does not guarantee that an immediate rerun sends nothing. A large refresh under `--older-than 1m` can take longer than a minute, making its earliest fetches eligible again before it finishes. `0m` is also accepted. Qualify the promise by whether the listing and targets remain fresh and undisputed. Real accounts with short windows and rate-limited downloads can encounter this.
- **P3 — `crates/acquisition-mcp/src/describe.rs:70` and `README.md:281–282` (shapes 1, 3).** The dry-run comparison now requires the same place but still omits the exception for disputed targets that the list commands’ help correctly explains. A tab fetched ten minutes ago whose newer listing disagrees with its item count is absent from an `older_than: 3600` list but included in the corresponding refresh. State the exception wherever the equivalence is promised. Ordinary accounts can encounter this after inventory changes.
- **P3 — `crates/acquisition-verbs/src/words.rs:458–470` (shape 1).** Saturation prevents the reported panic but presents an inexact total as GGG’s count. A hand-edited plan with `u64::MAX` pages prints `i64::MAX`, and negative item counts still pass through. Reject invalid counts or explicitly indicate an unrepresentable total. This requires a hand-made plan or implausible upstream counts.

## Cases the brief accepts

- Lists and refresh requests can resolve different leagues until policy removal.
- A refresh can include disputed targets omitted by an age-filtered list.
- A reviewed plan or MCP apply executes one round and leaves discoveries for another request.
- A queued request is already spent for that plan and must not be submitted again.
- Empty page stubs require no fetch, and a fresh parent need not be fetched for its pages.
- The budget counts logical requests, excluding probes, OAuth traffic and wire retries.
- Old selection and policy plans retain their existing ordering and resolution.

## What I did not check

Gate, test execution, generated-reference reproducibility and runtime behaviour — **not verified**, as required by the read-only review.

## Nitpicks

The saturated-count finding is unlikely in practice. The two wording findings concern real usage but are confined to guidance.

## Brief and prompt

The brief should specify when a command may stop with unused budget after another client completes work.

The age-rerun guarantee should state its assumptions about elapsed time and intervening listings.
