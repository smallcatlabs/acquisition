`0d3755837` — The fix-round done-when is incomplete. A HEAD-induced closure can still go unlogged during the wait, and the finished-probe test passes even if restore deletes only open probes.

**Findings**

- **P2 · Upstream response · [server.rs:486](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/server.rs:486).** If GGG answers an opening HEAD with `429` and nobody requests the dashboard, the daemon log stays silent while the GET waits. The new test requests the dashboard, which itself publishes the news. An operator following the log can miss the reason for the entire wait, and stopping the daemon during that wait can lose the announcement. Publish the closure when the HEAD lands and check the log before either a dashboard read or the GET. A real account can meet this whenever its opening HEAD is rate-limited.
- **P2 · Persisted input · Shape 3 · [page.rs:4886](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-cli/src/web/page.rs:4886).** Removing the `probe` description regresses the Jobs page before the upgraded daemon’s first start. With the daemon stopped, the page reads the old ledger directly. An open probe appears in the list, and a retained finished probe opened by ID reaches the same renderer. Both now display bare `probe`. Keep the description wherever the page can read an earlier daemon’s row, and pin the stopped-daemon path. A player can meet this during an ordinary upgrade. A failed restore delete leaves the same fallback reachable by ID.
- **P2 · Persisted fixture · Shape 2 · [queue.rs:2203](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/tests/queue.rs:2203).** Finished probe 9 has `updated_at = 0`, while the test clock starts at Unix second `946684800`. Restore’s seven-day retention prune deletes that parentless row before `delete_kind("probe")` runs. Its absence from status and disk, and the next ID of 10, all hold with the old open-probe-only behavior. Seed a finished probe at the test clock’s current time and require `no_job` on lookup. The fixture is hand-made, but the missing pin covers a recent job on an ordinary upgrade.
- **P3 · Upstream response · Shapes 1 and 3 · [ratelimit.rs:28](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-daemon/src/ratelimit.rs:28) and [quote.rs:655](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/tests/quote.rs:655).** The quote now qualifies when a GET teaches the limiter, but the limiter’s module documentation still promises that the first GET teaches it. The existing headerless HEAD/GET test checks only that the note omits `HEAD`, so restoring the unconditional promise would pass. Qualify the sibling sentence and check the condition in the actual quote. A maintainer meets the wording during a header regression.
- **P3 · Persisted input · Shape 1 · [lib.rs:244](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-plan/src/lib.rs:244).** The commit’s reason for declining compatibility calls the saved format “schema 1”; both writers use refresh-plan schema 7. An unpublished writer is a stated reason to decline support, but a local checkout can also save a plan. Record the exclusion as applying to plans written by `fae993240`, without claiming none could exist. Only someone who ran that development revision meets this case.

**Cases the brief accepts**

- A crash after a blocked HEAD can replay the job as the closure’s trial.
- A job can retain its original scheduling key after its HEAD discovers a shared policy. The limiter still governs starts.
- The first eligible send can take a closure’s trial, including another job’s send.
- The degraded-HEAD mock opens its route and leaves discovery to the GET.
- The protocol retains the `probe` kind and an empty `degraded_endpoints` field until the wire change.

**Execution — not verified.** The read-only review excluded builds, tests, the gate, and breakers. A live run is outside this round.

**Nitpicks.** The stale module wording and the schema number in the commit message. The stopped-daemon renderer and the expired fixture both concern ordinary upgrades.

**Brief change.** Name the daemon log and dashboard separately in the announcement requirement, and specify that the retained-row fixture must survive ordinary retention pruning.
