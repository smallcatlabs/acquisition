# Give-up 6, two sends in flight (C21, invariant 1) — sweep notes

Rows: `giveup-6.tsv`. 4 `goes` rows, 66 lines, all in
`crates/acquisition-daemon/src/gate.rs` (two functions, two tests). 38
`may-stay` rows, in no total: a cap of one makes the gate a smaller gate,
and almost every test below is a test of something that stays (C87, C160,
C21's span) staged on two held sends.

## 1. Searches

- `git grep -n MAX_ACTUAL_SENDS -- . ':!audits' ':!roadmap'`: what reads the
  cap. Five files: `gate.rs:36/85/231/246`, `gate/tests/explore.rs:17/199/216`,
  `daemon/tests/dispatch.rs:3309-3342`, and the doc at `daemon.rs:37`.
- `git grep -n -e SendGate -e 'occupancy' -e 'Permit' -- crates/acquisition-daemon/src | wc -l`
  (57), then `-c` by file: `gate.rs` 18, `daemon/tests/dispatch.rs` 11,
  `ratelimit/choke.rs` 10, `ratelimit/tests/spec.rs` 7, `gate/tests/explore.rs`
  4, `daemon.rs` 2, `daemon/server.rs` 2, `daemon/tests/stress.rs` 2,
  `ratelimit.rs` 1.
- `git grep -n -e 'rekey_policy' -e 'acquire_head' -e 'gate\.acquire' -e '\.occupancy()' -e 'acquire_send' -e 'max_in_flight' -e 'in_flight' -- crates`:
  every caller of the gate and every reader of the occupancy pair.
- `git grep -n -e 'serial_key' -e 'mapping_is_current' -e 'scheduling key' -e 'actual_send_occupancy' -- crates`:
  whether the per-policy key has a reader outside the gate (it has: the
  dispatcher and the quote).
- Read whole: `gate.rs`, `gate/tests/explore.rs`; `ratelimit/choke.rs:440-600`
  and `:868-901`; `ratelimit/tests/spec.rs:2085-2260` and `:3495-3830`.
- For tests that need two sends: `grep -n -i -e 'two held' -e 'in flight' -e 'overlap' -e 'concurren' -e 'two sends' -e 'two gets' -e 'two requests' -e 'two live' -e 'occupancy' -e 'the gate' -e 'the cap\b'`
  over `daemon/tests/*.rs`, `src/tests/*.rs`, `tests/*.rs` and `src/*.rs`
  of the daemon; then every hold primitive,
  `grep -n -e 'door.held()' -e 'Reply::Held' -e 'held_whole' -e 'held_body' -e 'transport_holds' -e 'await_behind_own_holds' -e 'Token::Delayed' -e 'Server::Account' -e 'Server::ByPath' -e 'Shape::' -e 'Hold::new'`
  over the same files, and `grep -c 'tokio::spawn'` by file; each hit read
  in its test. `grep -n 'Quiet::\|Scripted::Silent\|Scripted::Delayed'` for
  scripted steps that take clock time.
- For the other crates: `grep -rn -i -e 'concurren' -e 'at once' -e 'overlap' -e 'simultan' -e 'peak' -e 'two wide' -e 'interleav'`
  and `grep -rn -e 'in flight' -e 'in_flight' -e 'max_in_flight'` over
  `crates/acquisition-{client,cli,mcp,verbs}/tests`, `mockggg.rs`, the
  transport crate, and the goldens and fixtures.
- `git grep -n -e 'wait_ms' -e 'PACING_FLOOR' -- crates` and
  `grep -rn wait_ms tools`: what reads a send's journaled wait (see 6).
- Words and rulings: `grep -n -i -e 'send gate' -e 'the gate' -e 'burst' -e 'in flight' -e 'two live' -e 'permit' -e 'two wide' -e 'common gate' decisions/*.md`;
  `grep -n -i gate .claude/skills/*/SKILL.md`; `GLOSSARY.md`,
  `TESTING-NOTES.md`; `grep -n -e 'P-B' -e 'N4' -e 'N18' -e 'Concurrency' docs/design/network-ground-truth.md`;
  `.cargo/mutants.toml` whole; `tools/arch-check.sh:1105-1137` (check 15)
  and `:783-790` (check 10).
- `python3 -I tools/bothy.py show C21 | C22 | C18 | C33 | C161`.

## 2. Pins that hold the property today

- AGENTS.md invariant 1's own pin line (`AGENTS.md:33-40`):
  `tools/arch-check.sh` checks 5 and 15, and
  `crates/acquisition-daemon/src/ratelimit/tests/spec.rs`,
  `c161_each_send_is_cut_at_its_deadline_and_releases_its_permit` (`:2895`,
  one send at a time: stays as it is) and
  `common_gate_caps_each_send_until_its_body_completes` (`:3525`, needs two).
- C21's pins (`decisions/network.md:10`): the same spec test, and
  `gate.rs:297` `permit_lifetime_enforces_global_cap_and_per_policy_serialization`.
- `crates/acquisition-daemon/src/gate/tests/explore.rs:290`
  `c21_every_sequence_of_the_gates_events_to_its_depth_holds_one_live_permit_per_policy`:
  properties (a) to (e) at `:17-22`, the cap read at `:199` and `:216`.
- `tools/arch-check.sh:1105-1137`, check 15: "every send the daemon makes
  goes through one choke point and its one gate"; its last sentence, "the
  limiter's spec and the gate's tests hold its sends". The check reads the
  transport's and the choke point's construction, not the cap, and stays.
- `tools/arch-check.sh:783-786`, check 10's comment: "no send in flight
  (the gate's occupancy)". (The door's hook reads the transports' hold
  today, not the occupancy: `daemon/tests/dispatch.rs:3301-3303`.)
- `.cargo/mutants.toml:28`: `gate.rs` is in `examine_globs`, so the weekly
  run (`.github/workflows/weekly.yml`, by `mutants.toml:8`) mutates the
  cap and the per-policy test; `:15`, "a gate that never grants" counts as
  caught. No `exclude_re` line names `gate.rs`.
- `tools/mutants-compare-breakers.sh:69-76`, `:145`: fabricated mutants at
  `gate.rs` line numbers, as sample input only.
- No CI workflow line or hook names the cap.

## 3. Words a user meets

- `crates/acquisition-cli/src/daemon_cmd.rs:115` (`acq daemon status`):
  "in flight: {in_flight}/{max_in_flight}". No golden holds the line
  (`grep -rn 'in flight: ' crates/*/tests/goldens` is empty); the unit test
  at `daemon_cmd.rs:299` builds a status with `max_in_flight: 2` (`:324`)
  and asserts other words.
- `acq daemon status --json` and `acq dash --json` print the protocol's
  `in_flight` and `max_in_flight` (`protocol.rs:742-743`, `:772-774`, "Requests
  currently holding a slot, and the burst bound (P-B)"); wire fixtures
  `crates/acquisition-protocol/tests/fixtures/wire/response/daemon_status.json:13-14`
  and `dashboard.json:13-14` carry `"max_in_flight": 2`
  (samples of `wire.rs:401-402`, `:419-420`; not read from the gate).
- `GLOSSARY.md:72-74`: "**gate** (the send gate): the daemon's cap on sends
  in flight, each held from its dispatch until its body completes
  (`gate.rs`, invariant 1)". True of a cap of one as written.
- `.claude/skills/live-run/SKILL.md:101-103`: "The gate admits two
  concurrent sends, so one already-dispatched request may land after a
  trip: a 2-send row is not a rail failure."
- `TESTING-NOTES.md:51-52`: "sequential scenarios are blind to the gate, so
  the pin sits at the server, where dispatch order is visible";
  `TESTING-NOTES.md:99`: "no HEAD or GET carrying the rejected bearer
  reaches the server after a 401 was answered (concurrent, at the server)".
- `CLI-REFERENCE.md`, `MCP-REFERENCE.md`, `README.md`, clap help, MCP tool
  text and the goldens: no line states the cap or two sends.
- Code docs that say "two" (no rows; rewritten): `daemon.rs:36-37` ("`SendGate`
  (`gate.rs`, `MAX_ACTUAL_SENDS`, two live sends)"), `gate.rs:11-28`,
  `daemon/tests/harness.rs:831-839` ("the gate is two wide, so a send
  admitted beside the rejected one lands after it"),
  `daemon/tests/bearer.rs:314-316`, `:1189-1191`, `:1279-1282`,
  `daemon/tests/dispatch.rs:1670-1672`.

## 4. Rulings

- **Invariant 1** (`AGENTS.md:27-40`): "Every daemon-originated request to
  GGG goes through one rate-limit choke point and one send-lifetime global
  gate". The words hold for a baton; the paper says the wording is the
  owner's to amend. Its pin names `common_gate_caps_each_send_until_its_body_completes`.
- **C21** (`decisions/network.md:10`): headline "The global burst bound
  sits at the daemon's HTTP send boundary and spans each request from just
  before dispatch until its body completes." A bound of one is still a
  bound; what changes is its *Pinned* line,
  "`gate.rs`, `permit_lifetime_enforces_global_cap_and_per_policy_serialization`"
  (per-policy serialization inside the gate is what goes), and the reading
  of "the dispatcher has no global cap on job tasks" beside a wire of one.
- **C22** (`decisions/network.md:11`): "with three adaptations: OAuth token
  traffic inside the common gate (N33, the token endpoint's policy); plain
  FIFO among the eligible policies; no 250 ms spacing between sends.
  Changing an adaptation is a design change." "Among the eligible
  policies" is the gate's head-of-line rule. Not named by the paper.
- **C87** (`decisions/network.md:13`): "A waiter whose token is gone
  refreshes outside the permit and retries once; sends already on the wire
  may land 401 too". With one send on the wire there is no second to land
  401 beside it. Not named by the paper.
- **C31** (`decisions/daemon.md:33`): "The Cloudflare bound is per IP and
  held as per-process state, so two daemons on one machine make a burst
  neither sees". Still true at one each; as built, `daemon.rs:36-37` says
  "two live sends".
- **C150** (`decisions/network.md:24`): "A proxy carries only sends the
  choke point and the gate have admitted". Unchanged.
- **C158** / C160 (retired to `door.rs`): the door's hold rows include "two
  requests held at once" (`door.rs:1915-1916`).
- Ground truth, not a ruling: **P-B** (`docs/design/network-ground-truth.md:90-100`),
  "a small in-flight cap plus strict HEAD serialization (N18) is what keeps
  layer 1 invisible"; **N18** (`:323-328`); N37's consequence (`:710-712`),
  "two processes each bounding their own concurrency are four sends in
  flight to Cloudflare", which states the cap of two; appendix A (`:1321-1326`).
- C18 and C33: no word changes. The limiter's tables in `spec.rs` are
  synchronous `Limiter` tests and take no permit.

## 5. Every test that asserts or needs two sends in flight

Read from the code; "fails at" is where a cap of one stops it. All under
`crates/acquisition-daemon/src/`. In each gate unit test the failing call
is the helper `ready` (`gate.rs:285-290`, "future should be ready").

The gate's own:

| test | where | what needs the second permit |
| --- | --- | --- |
| `permit_lifetime_enforces_global_cap_and_per_policy_serialization` | `gate.rs:297` | `ready(first_b)` at `:305` with `first_a` live |
| `cancellation_removes_waiters_and_releases_unclaimed_grants` | `gate.rs:340` | `ready(live_b)` at `:345` with `live_a` live |
| `waiting_head_has_writer_preference_and_cancellation_unblocks_readers` | `gate.rs:364` | `ready(reader)` at `:374` with `live` held |
| `head_is_globally_exclusive` | `gate.rs:390` | `ready(second)` at `:395` with `first` live |
| `ordinary_waiters_are_fifo_when_their_policies_are_eligible` | `gate.rs:418` | `ready(blocker_b)` at `:423` with `blocker_a` live |
| `blocked_policy_does_not_stop_an_independent_policy` | `gate.rs:447` | `ready(independent)` at `:455` with `live_a` live |
| `c21_every_sequence_of_the_gates_events_to_its_depth_holds_one_live_permit_per_policy` | `gate/tests/explore.rs:290` | the closing `assert!(found.joins > 0, ...)` at `:316-320`: a rekey that joins two live permits is never reached. Properties (a) to (e) read the cap by name and hold |

`policy_discovery_rekeys_live_and_waiting_reservations_atomically`
(`gate.rs:320`) holds one permit at a time and should pass at cap 1.

At the choke point:

| test | where | what needs the second send |
| --- | --- | --- |
| `common_gate_caps_each_send_until_its_body_completes` | `ratelimit/tests/spec.rs:3525` | `let second = arrived_rx.recv().await` at `:3556`, while the first body is held: a wait with no timeout of its own, so a hang, for each of the three rows. Then `:3557-3562`, "a third actual send bypassed the global cap" |
| `waiting_head_has_writer_preference_over_later_mixed_policy_send` | `ratelimit/tests/spec.rs:3645` | `second_arrived.await` at `:3715` with the first GET's body held: a hang. Later `:3761-3766`, "HEAD overlapped the two live ordinary bodies" |

Through the door (C158 scenarios and component tests):

| test | where | what needs the second send |
| --- | --- | --- |
| `rejected_access_token_is_not_dispatched_after_its_401_under_the_gate` | `daemon/tests/bearer.rs:481` (runner `rejected_bearer_under_the_gate`, `:327`) | `for _ in 0..2 { door.await_behind_own_holds("awaiting two GETs held at the server", held.recv()) }` at `:378-382`; then `assert_eq!(gets(..), 2, "the gate is two wide: ...")` at `:385-389`; and "the two held GETs carried the old bearer" at `:420-427`, "the two held jobs failed on their 401" at `:449-453` |
| `rejected_access_token_is_not_dispatched_by_a_waiting_probe_after_its_401` | `daemon/tests/bearer.rs:493` | the same runner and assertions |
| `a_get_whose_bearer_is_cleared_twice_retries_once_and_gives_up` | `daemon/tests/bearer.rs:844` (runner `bearer_stale_twice`, `:668`) | `await_two_held(.., "at-old")` at `:723` (`:792-800`), and two more held under `at-new` at `:760-769` |
| `a_probe_whose_bearer_is_cleared_twice_retries_once_and_gives_up` | `daemon/tests/bearer.rs:873` | the same runner |
| `at_a_rename_every_job_of_the_account_is_sent_once_under_its_one_key` | `daemon/tests/bearer.rs:1298` | a refresh POST held (`:1341`) and then "awaiting the first held GET" beside it (`:1345-1347`); later the fetch "held in the refresh's place" beside the GET (`:1371-1376`); `on_the_wire.len() == 1` at `:1364-1368` counts the GET beside the POST |
| `c160_the_transports_hold_holds_the_clock_through_the_door` | `daemon/tests/door.rs:1924` | row "two requests held at once" (`:1927`, `held: 2`): both GETs' arrivals awaited at `:1999-2006` ("a GET that cannot reach the transport while the others are held fails at that park", `:1997-1998`). Its other two rows hold one request |
| `authentication_completes_before_the_api_send_takes_a_gate_slot` | `daemon/tests/sessions.rs:438` | the token POST must arrive while `GET /hold` is held: `timeout(HANG, token_arrived)...expect("refresh can use the remaining gate slot before the API send")` at `:547-550`; order asserted at `:557-560` |

The bound's value, not two sends:

| test | where | assertion |
| --- | --- | --- |
| `n6_integration_stress_mixes_policies_refresh_rotation_and_cancellation_under_the_limit` | `daemon/tests/stress.rs:48` | `assert_eq!(daemon.choke.actual_send_occupancy(), (0, 2))` at `:223`, the literal 2 |

Read and judged **not** to need two (one send on the wire, or the bound
read by name): `c160_the_hooks_count_is_zero_at_rest_and_one_under_a_held_send`
(`daemon/tests/dispatch.rs:3308`, `MAX_ACTUAL_SENDS` by name);
`c161_each_send_is_cut_at_its_deadline_and_releases_its_permit`,
`c161_a_dropped_send_releases_its_hold_its_permit_and_its_deadline` and
`c161_the_deadline_closes_the_production_transports_connection`
(`spec.rs:2895`, `:2999`, `:3050`, `occupancy().0` of 0 or 1);
`head_waits_exclusively_for_an_incomplete_get_body` (`spec.rs:3579`);
`a_send_parked_in_the_gate_is_refused_after_a_trip` (`spec.rs:2159`);
`code_exchange_and_refresh_serialize_across_token_policy_discovery`
(`auth.rs:1049`, asserts no overlap);
`dispatcher_auth_waits_do_not_cap_independent_job_progress` and
`dispatcher_rate_waits_do_not_cap_independent_job_progress`
(`dispatch.rs:86`, `:149`: the second job is a `sleep`, no send);
`a_cancel_reaches_a_job_waiting_on_the_token_route` (`dispatch.rs:729`) and
the exit's `park_a_job_at_the_token_route` (`exit.rs:302`), both one POST
held with a second refresh behind it on the same route;
`a_job_parked_after_a_failed_queue_write_is_waiting_in_memory_and_running_on_disk`
(`queue.rs:2426`); `concurrent_expiry_has_one_refresh_owner_and_shared_waiter_result`
(`sessions.rs:240`); every row of `c158_the_wire_table_through_the_door`
(`dispatch.rs:2879`: each row's submits are `fetch` on one scheduling key,
but for the Cloudflare rows' second-account `stashes`, submitted after the
block lands, `dispatch.rs:1670-1673`).

Outside the daemon crate I found **no** test that asserts or needs two
sends in flight: nothing under `crates/acquisition-client/tests`,
`crates/acquisition-cli/tests`, `crates/acquisition-mcp/tests`,
`crates/acquisition-verbs/tests`, `crates/acquisition-transport` or
`mockggg.rs` holds a second request at the mock, reads an occupancy from a
running daemon, or names the cap. The literals `max_in_flight: 2` at
`crates/acquisition-protocol/tests/wire.rs:402/420`,
`crates/acquisition-verbs/tests/documents.rs:1217` and
`crates/acquisition-cli/src/daemon_cmd.rs:324` are samples built by the
test, not read from the gate.

## 6. What must stay that a careless deletion would take

- The permit itself and its span: `struct SendPermit` and `Reservation`
  with its `Drop` (`gate.rs:163-186`), `acquire_kind` (`:136-154`) and the
  cancel path `Inner::cancel_or_release` (`:202-210`): a dropped or
  cancelled send must give the baton back, and a grant made before its
  waiter was polled must return when the waiter is dropped
  (`cancellation_removes_waiters_and_releases_unclaimed_grants`).
- OAuth sends inside the gate: `post_form` takes `acquire_send`
  (`choke.rs:1126`). `code_exchange_and_refresh_serialize_across_token_policy_discovery`
  (`auth.rs:1049`) is the test that fails if a token grant skips the
  permit; it reads as a rekey test and is not one only.
- `ChokePoint::serial_key` (`choke.rs:464-477`): named for the gate, but
  its other readers are the dispatcher's scheduling key
  (`daemon/routes.rs:123-132`, `daemon/dispatch.rs:115`, `:215-220`) and the
  quote's scopes (`daemon/quote.rs:55`, `:81`). Only its use at
  `choke.rs:506-507` and `:516` is the gate's.
- The permit-free waits: `acquire_send` and `acquire_head` sleep on the
  limiter before asking for a permit and drop the permit to sleep again
  (`choke.rs:500-503`, `:517-524`, `:540-542`, `:554-559`), and a job takes
  its token before the permit (`gate.rs:17-22`). This is the paper's "only
  the wire is serialized, never a wait", and it exists today; the tests
  that hold it are `dispatcher_auth_waits_do_not_cap_independent_job_progress`
  and `dispatcher_rate_waits_do_not_cap_independent_job_progress`
  (`dispatch.rs:86`, `:149`) and, in its second-slot form,
  `authentication_completes_before_the_api_send_takes_a_gate_slot`.
- The rechecks under the permit: rails halted, `wanted()`, and
  `self.check(route)` after admission (`choke.rs:508-524`). Only
  `mapping_is_current` is the per-policy key's.
- C87's order: the rejection is published under the permit and the waiter
  reads the session after admission (`bearer.rs:319-323`). The four bearer
  tests above are its only pins and all are staged on two held sends.
- The limiter, `policy.rs`, every table of `spec.rs`, the rails, the block
  mark: none takes or reads the cap.
- The dispatcher's one task a scheduling key (`dispatch.rs:48-50`): it
  preserves priority and FIFO and is not a consequence of the cap.
- `occupancy`'s first number: `in_flight` in the status documents
  (`server.rs:459`, `:500`) and the three `c161_` tests read it.

## 7. Not decided, and surprises

- **How little is `goes`.** Read conservatively, a cap of one deletes two
  functions and two tests in `gate.rs` (66 lines). The rest of the 461
  lines of `gate.rs` and the 321 of `explore.rs` is a smaller gate or the
  same permit. If the design replaces `SendGate` with a mutex or with the
  owning loop itself (the paper: "invariant 1's gate is the loop itself"),
  the whole file, its exploration and most of the tests in 5 go instead;
  that is the design's, and none of it is counted here.
- **The HEAD's class.** `Kind::Head`, `acquire_head` and writer preference:
  exclusivity (N18) is automatic at cap 1, so what remains is whether a
  queued HEAD still goes before ordinary waiters. I could not decide it
  from the tree; C22 says "plain FIFO among the eligible policies" and is
  silent on the HEAD. Three tests pin the preference today
  (`gate.rs:364`, `:390`, `spec.rs:3645`).
- **`max_in_flight`** in two protocol documents and one line of
  `daemon status`: a constant 1 under a baton. Dropping it is a contract
  change (C10); keeping it is a field that says nothing. `may-stay`.
- **A send's journaled wait counts time queued at the gate.** `wait` is
  taken after the permit is granted (`choke.rs:1127`, `:1157-1160`), so
  `wait_ms` already includes gate time. With a cap of one, a ready send
  on one policy waits for another policy's body, and that shows as
  `wait_ms`. Two readers treat a wait as pacing: the daemon harness's
  teardown oracle `assert_pacing_follows_responses`
  (`daemon/tests/harness.rs:904-970`: "nothing demanded a hold on {route},
  yet the send waited", exact 0 on a manual clock, under `PACING_FLOOR`
  = 50 ms on a real one, `choke.rs:263`), run over every scripted or
  serverless harness daemon's journal; and `tools/tracer-verify.py:217`,
  which counts `wait_ms >= 1000` as a hold in a live run. I found no
  scripted scenario where the clock moves while a second route's send
  queues (the two steps that take clock time, `dispatch.rs:2090` and
  `:2124`, are on one scheduling key), so I predict no failure from it,
  but it is a way for a test to fail at cap 1 while asserting nothing
  about two sends, and it changes what a live run's journal says.
  `TESTING-NOTES.md:209`: "`wait_ms` is a requirement on any design."
- **Order under scripts.** A scripted transport asserts each request's
  method and path in order (`src/tests/transport.rs:443-447`). I read the
  scenarios that hold a request and those on the counting mock; I did not
  walk every scripted scenario in `refresh.rs`, `login.rs`, `queue.rs` and
  `rails.rs` for an order that today depends on two sends being admitted
  together. Those I read submit one job at a time or keep to one route.
  A failure there under cap 1 would be one this list does not predict.
- **The stress test**: beyond the literal at `stress.rs:223` I could not
  rule out a second effect by reading (ten jobs on four routes behind a
  held token POST); its other assertions are counts and pacing and looked
  independent of the cap.
- **Surprise: a rule the tree withholds because of the cap.** The wire
  contract oracle deliberately has no rule "after a 401 the next send is
  the refresh", because "the gate is two wide, so a send admitted beside
  the rejected one lands after it" (`daemon/tests/harness.rs:831-839`).
  With one send on the wire that rule becomes assertable over the journal.
- **Surprise: the live-run skill excuses a second send after a trip**
  (`.claude/skills/live-run/SKILL.md:101-103`); under a baton a 2-send row
  after a ceiling of one would be a rail failure.
- **The paper against the tree.** Its account of the C++ app matches
  appendix A (`network-ground-truth.md:1321-1326`): one request in flight,
  and a stashes-first queue that held other policies' ready sends. One
  thing it leaves unsaid: today's cap of two is not an accident of the
  Rust build but the ground truth's own postulate P-B ("Parallelism across
  policies is safe at the policy layer, but must be packaged with a
  deliberate global burst bound", `:90-100`), so the baton also retires a
  design postulate's first clause in practice, and that text is a
  governed document `acquisition-qt` copies.
- Not swept: `audits/`, `roadmap/`, `HISTORY.md`, `RUN-LEDGER.md`.
