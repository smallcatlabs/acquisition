`3a170c7d431ac0b5c7253871dbb2b08f47872f9d` — The fix round’s done-when does not hold. The new test pins the first report from `mixed@v2`, but a second identical report fails, the CLI still mislabels observation ages, and the simulation can still credit a window absent from the latest report.

**Findings, most severe first**

- **P1 — `crates/acquisition-pacing/src/limiter.rs:352` (shape 1).** The stated cost of deferring the lane transition is too narrow. Suppose three learned routes for Alice share mixed policy `p`, and GGG drops `Ip`. Once the first route learns the change, it can overlap a send on the second after 200 ms because admission compares `p@alice` with `p`. Even after the second route learns the change, the third can repeat the overlap. The limiter already knows all three use Alice’s counter. Admission must serialize unanswered sends that share a known counter, including during a transition. This needs a rare upstream scope change, but it breaks the single-send invariant.
- **P1 — `crates/acquisition-pacing/src/limiter.rs:142` and `:631` (shapes 2, 7).** A policy name and a scoped storage key still share an ambiguous string representation. A bare upstream policy named `p@<Alice’s account id>` can overwrite Alice’s full account counter for policy `p`, opening admission early. Even without a collision, after the new test’s first `mixed@v2` report, a second identical 200 response compares established `mixed` with observed `mixed@v2` and is classified as a protocol failure. Keep the intact upstream name and optional account distinct internally, and pin both a repeated report and two coexisting keys with the same printed spelling. These are hand-made upstream names. The repeated-report failure would affect every subsequent successful response on such a route.
- **P2 — `crates/acquisition-cli/src/plan_cmd.rs:1709` (shape 3).** The protocol comment now identifies the oldest contributing observation, but the CLI still prints `seen 60s ago` beside the IP window Bob refreshed just now when Alice’s account observation is 60 seconds old. Print the oldest age once for the scope, or give each window its own age. This affects ordinary client quotes whenever accounts receive reports at different times on a mixed policy.
- **P3 — `crates/acquisition-pacing/tests/sim/mod.rs:745` (shape 2).** The simulator updates windows present in a report but retains entries for windows the report removed. A generated reshape can replace two account windows with one. If the removed second window was full and the remaining window reports spare capacity, Bob’s next start can still earn coverage from Alice’s obsolete second entry. Replace each counter’s entire window set on receipt and pin the two-to-one case. This affects generated test evidence only.

**Cases the brief accepts**

- A second account’s discovery HEAD can overlap the shared IP counter before the route learns its policy.
- One account’s 429 closes the shared lane for all accounts.
- An accountless send retains the bare policy key.
- A remap can leave an orphaned count, and another account can retain its old account part until its own report.
- The fix commit explicitly defers account-aware queue estimates. A quote or waiting-job ETA can charge Bob’s queued send to Alice and predict an unnecessary wait. Admission uses its own check.

**Not verified** — Gate status, tests, seed counts and mutation outcomes. This was a read-only review. The commit reports the excuse counts and explicitly defers the mutation run.

**Nitpicks** — None. The `@` examples are unlikely, but they can discard a full window or reject a successful response. The stale simulation entry affects evidence the fix round relies on.

**Brief change** — Allow a narrowly scoped CLI wording and golden update when a protocol field’s meaning changes. The original frontend exclusion gets in the way of fixing the age displayed to users.
