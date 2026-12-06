# Give-up 5, the subscription (C8, C85) — sweep notes

Rows: `giveup-5.tsv`. 19 `goes` rows, 553 lines (protocol, client and daemon
`.rs`: 4 + 4 + 2 items; fixtures: 4 files, 31 lines; tests: 3 items and one
file). 25 `may-stay` rows, in no total.

## 1. Searches

- `git grep -n -e Subscribe -- crates`: where the request is made, sent and
  answered (protocol.rs:571, client.rs:1915, server.rs:389, door.rs:1015,
  wire.rs:264/297).
- `git grep -n -i -e resync -e 'subscri' -- crates | wc -l` (178), then
  `git grep -c -i -e resync -e 'subscri' -- crates`: the reach by file.
  21 files; four of them only use tokio's own `.subscribe()` on a `watch`
  channel and are not this property (daemon.rs:1607 the restore,
  refresh.rs:437 the refresh flight, desktop/launch.rs:107 the page's
  presence, dispatch.rs:543 a comment).
- `git grep -n -e 'Subscription' -e 'Signal::' -e 'open_subscription' -e '\.subscribe()' -e 'Response::Event' -e 'ResyncRequired' -- crates`:
  every consumer of the client type, of the daemon's broadcast and of the
  two frames.
- `git grep -n -e 'Event' -e 'events' -e 'broadcast' -- crates/acquisition-protocol/src crates/acquisition-daemon/src`:
  the daemon's broadcast, apart from `life::Event` (the lifecycle machine,
  not this) and the store's item events.
- `git grep -n -e 'events_capacity' -e 'wait_job_terminal' -e '\.emit(' -e 'fn emit' -e '\.events\b' -- crates`:
  who sends on the broadcast (8 `emit` call sites in dispatch.rs and
  queue.rs) and who reads it.
- `git grep -n -e '--watch' -e 'watch_jobs' -- crates`: the watch flag's
  reach.
- `git grep -n -e 'jobs::wait' -e 'wait_for_job' -e 'block_on_job' -e 'Listed::read' -e 'Request::Dashboard' -e 'Request::List' -e '\.status(' -- crates/acquisition-{cli,mcp,desktop,verbs,window,loopback,client}/src`:
  the polling reads that exist.
- `git grep -n -i -e 'http-equiv' -e 'reload' -e 'fetch(' -- crates/acquisition-cli/src/web`,
  `git grep -n -i -e 'watch' -e 'notif' -e 'progress' -- crates/acquisition-mcp/src`,
  `git grep -n -i -e 'daemon' -e 'Client' -- crates/acquisition-desktop/src/*.rs`:
  whether the web, the MCP or the desktop window follow jobs by events.
- `git grep -c 'handle_request' -- crates/acquisition-daemon/src/daemon/tests`:
  call sites that pass the receiver slot.
- `git grep -n -i -e 'subscri' -e 'resync' -e '--watch' -e 'missed .*event' -- CLI-REFERENCE.md MCP-REFERENCE.md README.md GLOSSARY.md TESTING-NOTES.md AGENTS.md REVIEW-CHECKLIST.md .claude .githooks .github tools 'crates/*/tests/goldens' docs/design/*.md`;
  `grep -rn -e watch_recovery .config .github tools/*.sh .cargo`;
  `grep -n -i -e subscri -e C85 -e '\bC8\b' -e 'invalidation' -e ' poll' decisions/*.md`.
- `python3 -I tools/bothy.py show C8 | C85 | C27 | C158`.

## 2. Pins that hold the property today

- `crates/acquisition-cli/tests/watch_recovery.rs:145`
  `c85_the_watch_subscribes_and_reads_again_after_it_lagged_with_no_leftover_events`:
  C8's named pin; the binary's watch under SIGSTOP lags, resubscribes and
  snapshots again.
- `crates/acquisition-client/tests/contract.rs:1264`
  `c85_a_subscription_carries_events_only_and_lag_is_resync_required`:
  a request on a subscribed connection is `bad_request`, the bootstrap
  plane still answers, 800 jobs overrun the channel, `resync_required`.
- `crates/acquisition-client/tests/contract.rs:1347`
  `c85_a_subscriber_sees_the_disconnect_and_subscribes_and_snapshots_again_after_a_restart`:
  the stream's end on a stop, a new subscription after a restart. Also the
  retired C27's pin (`decisions/daemon.md:24`): `result` answered and ids
  continuing across the restart, which is give-up 1's.
- `crates/acquisition-protocol/tests/wire.rs:496` and `:509`
  (`c85_every_request_variant_has_a_pinned_wire_shape`,
  `c85_every_response_variant_has_a_pinned_wire_shape`): the four fixtures,
  by the exhaustive matches at `:264`, `:325`, `:332`, `:333`. Both tests
  stay; AGENTS.md names the first as C4's pin.
- `crates/acquisition-daemon/src/daemon/tests/dispatch.rs:2879`
  `c158_the_wire_table_through_the_door`: subscribes (`:2927`) and fails a
  row whose subscription lost events (`:3064`), and counts one terminal
  event a job (`:3058-3066`). C158's named pin; it stays, this part of it
  does not.
- `tools/arch-check-breakers.sh:416-447`: three breaker cases use
  `watch_recovery` as their example of a test binary's root (the manifest
  entry, `mod watch_recovery;`). They need another example if the file goes.
- `crates/acquisition-cli/Cargo.toml:71-73`: the `[[test]] name =
  "watch_recovery"` entry (not a `.rs` row).
- `REVIEW-CHECKLIST.md:65`: "A hint trusted over a re-read", held by
  `watch_recovery.rs`.
- No CI workflow line, hook or `tools/*.sh` check names the subscription
  itself. `.cargo/mutants.toml` does not examine `server.rs`.

## 3. Words a user meets

- `crates/acquisition-cli/src/cli.rs:405-407` (clap help of `jobs --watch`):
  "Subscribe, print the queue, then every job-state change as it happens;
  the queue is printed again after a missed-events signal, and the watch
  ends when the daemon stops".
- `CLI-REFERENCE.md:585`: the same sentence, generated.
- `CLI-REFERENCE.md:586` / `cli.rs:413`: "with --watch, in every snapshot".
- `README.md:174`: `acq jobs [--watch] [--all]` (the tour line; parsed by
  `crates/acquisition-cli/tests/readme_tour.rs:279`).
- `crates/acquisition-cli/src/dash.rs:17`: "`acq jobs --watch` follows the
  queue" (asserted at `crates/acquisition-cli/tests/daemon_observe.rs:78`).
- `crates/acquisition-cli/src/jobs_cmd.rs:157`, `:174`, `:180`: the watch's
  own lines, "re-reading job N failed (...); subscribing and reading
  again", "missed N event(s); subscribing and reading again", "daemon went
  away; watching for it".
- `crates/acquisition-daemon/src/daemon/server.rs:230`: the refusal "this
  connection is a subscription: after `subscribed` it carries events only;
  requests go on a connection of their own".
- `crates/acquisition-client/src/client.rs:489`: "the subscription", the
  word an unanswered observe request is named by.
- `crates/acquisition-client/src/client.rs:1131`, `:1141`, `:1985`: "the
  daemon sent a frame over N bytes on a subscription", "unexpected frame on
  a subscription", "protocol violation: an event arrived on a request
  connection".
- MCP-REFERENCE.md, GLOSSARY.md, TESTING-NOTES.md, the goldens under
  `crates/*/tests/goldens` and `.claude/skills/`: no line speaks of a
  subscription or of `--watch`. The MCP's words already say polling
  (`crates/acquisition-mcp/src/describe.rs:19`, "poll job_status, then read
  job_result"; `server.rs:530`, `:871`).

## 4. Rulings

- **C8** (`decisions/daemon.md:11`), the whole entry: "The protocol has a
  subscribe channel from the start: job-state events over the same
  socket." with its *Why* ("GUI push updates and `jobs --watch` come nearly
  free, and adding a channel later is painful") and its *Pinned* line.
- **C85** (`decisions/daemon.md:13`): the headline's second half, "and a
  subscription has a connection of its own: hello, subscribe, subscribed,
  then events only."; and the sentence "Events are invalidation hints,
  never a complete stream: a subscriber snapshots after subscribing and
  re-reads before relying on its view, and after `resync_required` or any
  disconnect it subscribes and snapshots again." Its *Why*, "a client must
  see its losses to recover from them", is about the lag signal. The rest
  of the entry stays.
- **C27** (`decisions/daemon.md:24`, already retired to its pins): "*Pinned:*
  `acquisition-client/tests/contract.rs`,
  `c85_a_subscriber_sees_the_disconnect_and_subscribes_and_snapshots_again_after_a_restart`".
  The pin's name goes with the test.
- **C158** (`decisions/daemon.md:22`): "It enters through the protocol and
  reads the journal and the protocol's answers; it moves its clock
  explicitly or lets the runtime move it, never a poll". No word changes,
  but a daemon scenario today waits for a job's end on the event broadcast
  (see 5); "never a poll" and "frontends poll" meet here.
- **C148**, as built (`crates/acquisition-daemon/src/daemon/server.rs:7-13`,
  module doc): "`cancel`, `set_priority` and `subscribe` answer at once"
  during the start's restore.
- AGENTS.md: no invariant or cross-cutting entry speaks of the subscription.
  C4's pin there is `c85_every_request_variant_has_a_pinned_wire_shape`,
  which stays. `decisions/frontends.md:39` ("a live feed for them", the web
  pages) is a "Not doing" line and names no subscription.
- Module docs that restate C85's subscription half and would be rewritten
  (no row: a module doc is no item): `crates/acquisition-protocol/src/protocol.rs:23-53`,
  `crates/acquisition-client/src/client.rs:163-184` (and `:45`, `:75`),
  `crates/acquisition-client/tests/contract.rs:1-8`,
  `crates/acquisition-daemon/src/daemon/server.rs:114-126`,
  `crates/acquisition-daemon/src/daemon/tests/door.rs:15-18`; and the
  `ErrorKind::BadRequest` doc, `protocol.rs:257-258` ("or a versioned
  request on a connection that has subscribed").

## 5. Every consumer of a subscription today, and the polling read it could use

Consumers of the **protocol's** subscription (`Request::Subscribe`):

| consumer | where | a polling read that exists |
| --- | --- | --- |
| `acq jobs --watch` (`watch_jobs`) | `crates/acquisition-cli/src/jobs_cmd.rs:114` (subscribes `:127`, reads `:141`) | yes: it already takes its snapshot with `Listed::read` (`jobs_cmd.rs:139`, `Request::List`, `crates/acquisition-verbs/src/jobs.rs:199`) and re-reads each job with `client.status` (`jobs_cmd.rs:152`); the event is only the wake. A poll replaces the wake with a timer |
| the client contract tests | `crates/acquisition-client/tests/contract.rs:1291`, `:1327`, `:1350`, `:1381` | go with the tests |
| the watch's process test | `crates/acquisition-cli/tests/watch_recovery.rs:90` (`jobs --watch --json`) | goes |
| the door's `subscribe` helper, used by the wire table and one bearer scenario | `crates/acquisition-daemon/src/daemon/tests/door.rs:1014`; callers `daemon/tests/dispatch.rs:2927`, `daemon/tests/bearer.rs:733` (read in `on_script`, `bearer.rs:808`) | `Request::List` and `Request::Status` through `Door::request` exist (`Door::every_job`, `door.rs:983`), but a poll in a door scenario is what C158 forbids; see below |

That is all. **No other frontend consumes a subscription today**, which is
not what the task's list assumed:

- `acq dash`: one `Request::Dashboard`, printed once
  (`crates/acquisition-cli/src/dash.rs:21`). Nothing to rewrite.
- `acq web`'s jobs page: reloads itself by `<meta http-equiv="refresh">`
  every `JOBS_REFRESH` = 3 s while a job is not done
  (`crates/acquisition-cli/src/web/mod.rs:523`, `web/page.rs:193`), each
  load a fresh `jobs` read. Already a poll. "A live feed" for the pages is
  a "Not doing" line (`decisions/frontends.md:39`).
- An apply's progress, and every job a CLI verb waits on:
  `acquisition_verbs::jobs::wait` (`crates/acquisition-verbs/src/jobs.rs:124-154`):
  a loop of `client.status(id)` (`Request::Status`,
  `crates/acquisition-client/src/client.rs:2000`), for an `apply` parent
  the children's `tally` from the list (`jobs.rs:241`), `closed_routes`
  from the daemon's status, then `tokio::time::sleep(POLL)` with `POLL` =
  500 ms (`jobs.rs:29`). The CLI reaches it through `wait_for_job`
  (`crates/acquisition-cli/src/jobs_cmd.rs:205`). This is the "job's wait"
  the paper points at.
- `acq auth`: polls `auth_status` (`crates/acquisition-cli/src/auth_cmd.rs:17-18`).
- The MCP: no subscription, no notification; its tool text tells the
  caller to poll (`crates/acquisition-mcp/src/describe.rs:19`,
  `server.rs:925` `job_status`, `:936` `job_result`).
- The desktop window: "connects to no daemon"
  (`crates/acquisition-desktop/src/main.rs:18`).

Consumers of the **daemon's own broadcast** (`Daemon::events`,
`daemon.rs:1080`), which is the same channel a subscribed connection reads
but is no part of the protocol:

- `Daemon::wait_job_terminal` (`crates/acquisition-daemon/src/daemon/login.rs:445`,
  receiver at `:450`), called by the login's profile fetch (`login.rs:233`).
  Production code. No polling read: it re-reads `shared` after each event.
- `Door::await_job` (`daemon/tests/door.rs:1186`) and
  `Door::await_terminal_declaring` (`door.rs:1239`): how nearly every door
  scenario waits for a job, "Never a poll or a yield, so the runtime parks
  whenever nothing can run" (`door.rs:1216-1217`).
- `an_evicted_tree_answers_from_the_table_as_memory_did`
  (`daemon/tests/evict.rs:112`).

## 6. What must stay that a careless deletion would take

- C85's other clauses and their code: the hello gate (`server.rs:137`,
  `:221-226`), the bootstrap plane on any connection, the frame bound and
  the `bad_request` answers (`server.rs:147-156`, `:233-252`), `frame.rs` in
  both crates, `deny_unknown_fields` on `Request`
  (`protocol.rs:519`), and the tests
  `c85_malformed_and_oversize_frames_get_bad_request_and_the_connection_stays`
  (`contract.rs:1100`), `c85_the_daemon_identifies_itself_and_stops_across_a_contract_mismatch`
  (`:163`), `c85_a_client_identifies_and_stops_a_foreign_daemon_across_a_contract_mismatch`
  (`:636`), `c85_error_kinds_classify_the_domain_failures_a_client_can_stage`
  (`:1410`), and every `c85_` test of `wire.rs` (`:496`-`:1001`).
- `Daemon::emit`'s log line, "job N -> state" (`daemon.rs:1636`): the
  daemon's log of every state change rides in the function that sends the
  event.
- Some wake for `wait_job_terminal` and for the door's waits. Deleting
  `Daemon::events` with the subscription breaks the login's profile wait
  and the door harness, not only the watch.
- `enum Observed` (`client.rs:1042`): `Client::observe` uses it; only its
  type parameter is the subscription's.
- `Request::Subscribe {}` is the protocol doc's example of why a field-less
  request is an empty struct variant and not a unit one (`protocol.rs:514-517`);
  the rule stays and needs another example (`AuthStart {}`).
- `life::Event` (`daemon/life.rs:65`), `acquisition_verbs::events`
  (the store's item events) and `Presence::gone`'s `subscribe`
  (`desktop/launch.rs:107`) share words with this property and nothing else.
- The harness helpers `open_list` and `wait_all_terminal`
  (`crates/acquisition-client/tests/harness/mod.rs:1186`, `:1224`) are used by
  tests that stay (`contract.rs:581`, `:1470`). `every_job` (`mod.rs:1196`)
  is called today only by the two going tests (`contract.rs:1293`, `:1319`,
  `:1328`, `:1383`); it is a general list read, so I classed it `may-stay`
  and counted nothing, though the rules' letter (a helper used by going
  tests alone) would count its 27 lines.
- The contract revision moves with the four variants (C10, C84): every
  wire fixture's reviewer sees it; nothing to delete, but the removal is a
  protocol change, not an internal one.

## 7. Not decided, and surprises

- **Whether the daemon's broadcast goes.** The paper lists "the daemon's
  subscriber bookkeeping and broadcast" as going, but the broadcast has a
  production reader that is no subscriber (`wait_job_terminal`) and is the
  door harness's wake. I classed the sender, `emit`, the capacity and the
  harness's waits `may-stay`. If the design keeps an internal wake, about
  30 lines more go (the capacity knob, `Door::subscribe`); if it does not,
  the door's two waits (77 lines) are rewritten against C158's "never a
  poll".
- **`Door::events`** (2 lines) is classed `goes` on the reading that
  `handle_request` loses its parameter. If the design keeps the parameter
  for another reason it stays.
- **The shared test.** `c85_a_subscriber_sees_the_disconnect_...` is
  listed here whole; give-up 1's reader may list it too. By the brief's
  rule it counts under give-up 1.
- **`watch_recovery.rs` lines 205-223** read a bounded snapshot (C53,
  ten rows and `finished_left_out`) through a second watch. That is no
  subscription property; I found no other test that reads it through
  `--watch` (the list's bound is pinned without the watch elsewhere, not
  checked row by row here).
- **Surprise: the list of consumers is one.** Give-up 5 rewrites one
  function in one frontend (`watch_jobs`, 87 lines); every other frontend
  already polls or does not follow jobs.
- **Surprise: a watch holds the daemon up.** A subscribed connection
  counts as an open connection, and the idle verdict holds while any is
  open (`server.rs:705`, `Connections::open_in(word) != 0`). A watch that
  polls on a kept connection keeps that; one that reconnects for each read
  lets the daemon idle out under it. No test I found pins a watch against
  the idle exit.
- **The help and the code disagree today**: `cli.rs:407` says "the watch
  ends when the daemon stops"; the code prints "daemon went away; watching
  for it" (`jobs_cmd.rs:180`) and then ends on the next observe with
  "daemon stopped" (`jobs_cmd.rs:129`). Both are true in sequence; noted
  only because the sentence is rewritten anyway.
- Not swept: `audits/`, `roadmap/` and `HISTORY.md` mention the
  subscription as history and are outside the rows' scope.
