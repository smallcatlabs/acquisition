Reviewed by a model of the author's family (a Claude model), which C177 asks a review to say in its first line. It read only, in a clone at the commit.

**Commit 5049f6370 against `roadmap/briefs/interlock-3.md`: the done-when holds, with one line met loosely (the message counts the tests it changed where the brief asks for a list, and the count is off) and two lines not verified (the breaker runs and the gate: nothing was built or run).**

I found no P1 and no P2. The wiring is correct on every path I could trace, and all seven findings are P3.

## Findings

**1. P3 — `crates/acquisition-daemon/src/ratelimit/choke.rs:1355-1358` and `:1381-1385` (shape 7). A disagreement between the judges is met late or never, though it is knowable at the check.**
- **What is wrong:** the limiter's `head_due` and the interlock's declared/probed sets are one fact held twice, and the two directions of disagreement end differently.
- **Limiter says counted, interlock needs a probe:** `check` answers `WhenASendEnds` with no send open, the step says `Busy`, and the job waits for good with nothing logged. The live job also keeps the daemon from idling out, and the estimate says "now".
- **Limiter says HEAD, interlock holds the route declared:** the permit comes back `Counted` and the `expect` aborts the daemon. This is after the ladder may have written a trial out, so the closure stands again as long at the next start (C217).
- **Failing input:** none in production today. In tests, `opened("x@a")` then a GET on `x@b` hits the abort, and any `post_form` on a route never `opened` hits the hang. `post_form` at `:1192` still takes any route.
- **Rule a fix must hold:** a disagreement about a route's opening is found at the check, before the ladder's ticket and before `begin`, in both directions, and is said. For example, `check` returns the kind it would permit, and a counted ask refused for want of a probe while the interlock has no send open is the same C47 stop.
- **What could go instead:** `post_form`'s `route` parameter, since its one caller passes `TOKEN_ROUTE`.
- **Who meets it:** only a hand-made state or a test today; the first future change that teaches one judge by a door the other lacks.

**2. P3 — `choke.rs:322-346` and `ratelimit/tests/spec.rs:2655-2697` (shape 2). The dropped send's end at the interlock is pinned by nothing I found.**
- **What is wrong:** `c161_a_dropped_send_releases_its_hold_its_lane_and_its_deadline` asserts `choke.in_flight() == 0`, which is the limiter's count alone.
- **Failing reading:** with `interlock.ended` taken out of `Drop for Started`, that test stays green, and the interlock holds the dropped send's lane forever (finding 1's silent wait).
- **Fix:** one assertion in that existing test, after the spacing: `choke.check("dropped") == Ok(())`. `check` asks the interlock, and both loop cases discriminate. No new test.
- **Who meets it:** production drops a started send only at process exit (no `.abort()` in non-test daemon code), so a test or a future cancel path.

**3. P3 — commit message (shape 1). Three statements are wider than the code.**
- **"Nine places … teach both judges through one tests' door":** the parent spec had ten places that taught through the lock and then sent. Eight now use `teach`/`taught` (spec.rs:1951, 1986, 2097, 2829, 2899, 2963, 3066, 3938); two went with the retired tests. The done-when asks for each changed test listed; they are counted, not named.
- **"both shown by a test that had to change":** both tests were retired. No test at the choke point shows either new behaviour; the `rule_3`/`rule_4` tests show them at the interlock.
- **"What changes for a user" lists two changes; rule 6 gives at least two more, across accounts** (`interlock.rs:295-309`):
  - A counted send on an unlearned endpoint waits for any open send of its route on any account. `profile` is never learned, so two accounts' profile fetches no longer overlap, and neither do two accounts' first `league` sends.
  - A counted send that ended with no report holds other accounts' unlearned endpoints on that route for 60 s.
  - By reading only: rule 5 counts a restriction on the monotonic clock, so after a suspend it can outlast the ladder's wall-clock closure.
- **Fix:** a later commit's message names this hash and corrects the three.
- **Who meets it:** a reader of the record; the cross-account waits, any user with two accounts refreshing together, for about one response time.

**4. P3 — sibling sentences left standing (shape 3). These still describe what the limiter alone does as what the choke point does.**
- `decisions/network.md:31` (C222): "a report that moves a route moves its unanswered send with it", and "Two sends already out when a report shows them one counter are the one over C219 names". The message says "C219's one over no longer goes", while `interlock.rs:50-53` lists a first counted send sharing a counter with an open send, under that same name, as not held. The label now means two things.
- `choke.rs:813-816` (`observe`'s doc), `:351-354` (`Step::Busy`) and `:676-681` (`tell_changed`): each says a report may free a lane. At the choke point now only an end does.
- `ratelimit.rs:24-27` and `:36-40`: "nothing can send a request without first asking the limiter", with no interlock.
- `daemon.rs:1033-1047`, the lock order: no `interlock`, which is held while the ladder's `state` and `jobs_db` (through `begin`) are taken.
- `daemon/routes.rs:115-127`: "two declarations", where `declare_policyless` now implies the excuse.
- `acquisition-pacing/tests/sim/mod.rs:394-395`: "a policyless route named last, so that its opening stands". Order no longer matters.
- **Rule:** the registry and the docs on the path say the choke point's rule. The last three files are outside the brief's file list, so they fall to the next round.
- **Who meets it:** the next session that reads C222 before changing the step.

**5. P3 — `choke.rs:902-917` (`taught`), shape 7. The door restates what a HEAD's exchange tells each judge, and the two are left unequal.**
- **What is wrong:** the interlock gets a start (so its spacing runs) and the limiter an `issue` (no spacing). On a route already `opened`, the interlock records a counted send where the limiter records an uncounted one.
- **Reading:** `teach` hides the spacing by advancing 200 ms, which is why the c219 stamps moved. A change to what `observe` or `record_completed` tell the interlock leaves `taught` saying the old thing.
- **The message declares this as a third way against decision 8.** I would accept it, and have the next round's census ask which of the eight tests a real answer or the simulation could replace.
- **Who meets it:** tests only.

**6. P3 — `choke.rs:887-894` (`opened`).**
- **What is wrong:** it opens the keyed endpoint on the limiter and declares the bare route on the interlock.
- **Failing input:** `opened("r@a")`, then a send on `r@b`, aborts in the step with words about a check that passed.
- **Fix:** refuse a keyed route in the door, or say in its doc that it takes bare routes only. No test passes one today.
- **Who meets it:** a test author.

**7. P3 — `daemon/tests/harness.rs:987-1000`, `:1490-1495`, `:1634`.**
- **What is wrong:** the journal oracle `assert_paced` replays "the daemon's own rules" through the limiter and ladder alone. It accepts "the discovery overlap's one over goes at once", which the daemon can no longer write, and it would pass a daemon with the interlock unwired.
- **What holds the wiring:** the three `c235_` tests alone, each red by the step's own panic at `start`, as the message says.
- **No change asked of this commit:** it belongs to the census, which should either hold the oracle to the interlock or say it is the limiter's.

## Checked and found to hold

- **`retired c219_the_discovery_overlap…`:** held.
  - Both discovery orders run one code path: `done < since` at `interlock.rs:271`, with equal instants counted.
  - The named `rule_4_a_send_started_before…` runs one arrival order; the second half of `rule_4_a_send_heard_before…` runs the other.
  - "One send per known lane" is `rule_3_no_start_while…`, and at the choke point `c222_each_send_holds_its_lane_until_its_body_completes` and the third `c235_` test.
  - All run in the gate through the pacing crate's `tests/main.rs`.
- **`retired c222_a_moved_route…`:** held.
  - The half asserting that the lane it left frees is deliberately gone.
  - "Holds the lane it joined until its body ends" is `rule_3_an_open_send_follows…`, and at the choke point also `c223_a_heads_report_holds_its_lane_until_its_body_ends`, which the line does not name.
  - The report's instant is held by the c219 test: `check` takes the larger of the two judges' waits, so an interlock that dated the report at the body's end would fail its "usable" case.
- **The two behaviour changes:** both follow from the code as stated (rule 4's others; rule 3 keeping old counters).
- **The judges cannot disagree in production:** true by construction.
  - The limiter's `excused` is written only by the choke point's two doors, which tell both judges under the limiter's lock. `TOKEN_ROUTE` is in both.
  - `opened` is written only by the end of an uncounted send. The step makes one only with a `Probe` permit, and both of its ends (`record_completed`, `Drop`) tell both judges.
  - The only production POST is `auth.rs:295` on `TOKEN_ROUTE`.
  - No production code outside `choke.rs` writes the limiter.
  - The route tables agree: `profile` is declared both ways and `league` is excused.
- **Lock order:** the interlock is taken only under the limiter's lock at all eight sites, and never the reverse. Nothing that runs under it takes the limiter.
- **Every end of a send:**
  - Answer: heard at headers, ended at the body's end.
  - Cut before an answer: no `heard`, then ended.
  - Cut in the body: heard, then ended.
  - Drop: ended, through a poisoned lock too.
  - Panic in the step: nothing handed off, and the panic hook aborts the process (`start.rs:253-299`).
  - A panic inside `record_completed` after the ticket is taken would leave the send open in both judges, as it did in the limiter before. The abort makes that moot.
- **The `c235_` tests:** each waits for the reason stated. The limiter is new and says go, no closure stands, and only the interlock refuses.
- **Upstream input:** the parser bounds periods and restrictions to a day and `max_hits` to at least 1, so the interlock's unchecked `Instant` sums and its "full with no end" answer cannot be driven from GGG's headers.
- **Measured lines:** 411 added, 412 removed; the spec went from 4,959 to 4,818 lines.
- **C235's *Pinned* dropped the `seeds.rs` adversary test:** `tools/bothy.py`'s rule 7 allows three files, so this is no finding.

## Cases the brief accepts

- Estimates stay the limiter's, so an interlock-only wait is longer than estimated (decision 9).
- A start refused after its check passed panics after `begin` wrote the row (decision 4). Finding 1 touches only the part knowable before `begin`.
- The interlock has a mutex of its own (decision 2).
- The token route is declared where the choke point is built (decision 7).
- What `interlock.rs`'s "What it does not hold" lists (C235 cites it).
- The census of retirements, the typed route value, #601 and #593 are out of scope.

## Not checked, and why

- **The gate, the three breaker runs, the timings and the test counts:** nothing was built or run; the tree is read-only and disk is short.
- **The interlock's rules against GGG's claims, `search.rs`, and the simulation's internals:** read only where the wiring leans on them.
- **The process tests under `daemon/tests/`:** unchanged by the commit, not read whole. I cannot say whether one of them drops a send and then sends on its lane, which would cover finding 2.
- **Windows; the mock's token answers.**

## Nitpicks

Findings 5, 6 and 7, and the lock-order and sim-comment lines of finding 4.

## About the brief and the prompt

- **Decision 2's second mutex is discipline where structure was free.** Every interlock call is already under the limiter's lock, so one mutex over both judges would make the lock order and "told at the same instant" a type. That is something to remove.
- **Decision 4 treats "start after check" and "the kind asked" as one failure.** The second is knowable at the check, before the ladder and `begin`.
- **The brief's goal sentence did not foresee rule 6's cross-account waits.** "Nothing else a user or a journal sees changes where the limiter is right" needed "on one account".
- **The prompt's "report in this form, nothing else" has no place for what was verified and holds.** The caller asked for exactly that, so I added the section above.

## Memory

I read two stored notes, "simplify-and-remove" and "owner-working-style". They shaped the fixes toward one assertion in an existing test and things to remove, and toward plain wording. Neither asked for any action, and I have nothing new to save.
