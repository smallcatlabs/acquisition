# Give-up 2 — a breaking body sent once, by a marker a job (C134)

Rows: `giveup-2.tsv`. 17 `goes` (407 lines: 43 production in
`daemon/queue.rs`, 364 test in `daemon/tests/exit.rs`), 16 `may-stay`.
All in `crates/acquisition-daemon`, but one `may-stay` in the protocol
crate. Read at `main` 7899c2ae.

## 1. Searches

- `git grep -n -i -e fault_marker -e FaultMarker -e 'fault\.json' -- crates`
  — the brief's starting point. Hits `daemon/queue.rs`, `daemon/start.rs`,
  `daemon/tests/exit.rs`, `daemon/tests/credentials.rs`, as it says.
- `python3 -I tools/bothy.py show C134`, then `git grep -n -w C134 -- crates`
  — the 42 places, each read. They sort three ways: the marker (queue.rs
  63-74, 260-293, 304, 351, 419, 452-457, 545, 687; start.rs 253, 505;
  dispatch.rs 27; daemon.rs 1499; tests/exit.rs 9-12, 1454-1931;
  tests/credentials.rs 539-542; tests/door.rs 676), the abort alone, which
  stays (auth.rs 382, refresh.rs 286, tests/login.rs 1086,
  tests/refresh.rs 388), and the listener, which stays (endpoint.rs 99,
  131; start.rs 660-706; tests/exit.rs 1933-2065).
- `git grep -n -e RUNNING_JOB -- crates` — the task-local the hook reads.
- `git grep -n -e 'broke the daemon' -e 'fault in the daemon' -e 'PROBE_FAULT' -e 'FAULT: ' -e '[Ff]ault marker' -e 'fault\.json' -e 'failed by a fault' -e 'a_fault_marker' -e 'a_faulted_probe' -e 'marks_its_job' -e 'marks_the_job' -- . ':!roadmap' ':!audits' ':!HISTORY.md'`
  — the marker's words and its tests' names over the whole tree.
- `git grep -n -w -e world_daemon -e fault_door -e stage_fault_marker -e listed_states -e failure_of -e sleep_row -e seed_faulted_probe -e assert_failed_on_the_closed_route -e on_disk -e row_of -- crates`
  — which test helpers the going tests use alone (`on_disk` and `row_of`
  have other users and are no rows).
- `git grep -n -e '\.degrade(' -e 'fn degrade' -e 'failed by a fault' -e 'JOBS: restored' -- crates`
  — whether closing a route, or the restore's log line, has other users.
- `git grep -n -e install_panic_hook -e 'Boundary::Child' -e PANIC -- . ':!roadmap' ':!audits' ':!HISTORY.md'`
  — the hook's callers and anything that reads its log line.
- `sed -n 236,300p crates/acquisition-protocol/src/job.rs`,
  `git grep -n -i interrupted -- crates/acquisition-cli/src/cli.rs crates/acquisition-mcp/src crates/acquisition-verbs/src`,
  `crates/acquisition-protocol/tests/fixtures/wire/failure_kinds.json`
  — the failure kind and how frontends word it.
- `git grep -n -i -e marker -e abort -e faulted -- README.md GLOSSARY.md TESTING-NOTES.md CLI-REFERENCE.md MCP-REFERENCE.md SURFACES.md .claude tools .github .githooks .cargo .config`
  and `git grep -n -w C134 -- . ':!crates' ':!roadmap' ':!audits' ':!HISTORY.md'`
  — users' words, skills, checks, CI.
- `grep -n -o -i -E '[^.]*(marker|aborts|a panic|faulted)[^.]*\.' decisions/*.md AGENTS.md`
  — the rulings' sentences.

## 2. Pins

- `decisions/daemon.md:26`, C134's *Pinned:*: `exit.rs`,
  `a_fault_marker_fails_its_job_once`, `a_listener_error_is_served_through`,
  `a_faulted_probe_closes_its_route`. `tools/bothy.py` rule 7 (lines
  49-54) requires each ticked name to occur in a named file, so the
  gate's `bothy` stage fails once two of the three tests are gone and the
  entry still names them.
- `crates/acquisition-daemon/src/daemon/tests/exit.rs:1550`
  `a_fault_marker_fails_its_job_once`; `:1656`
  `a_faulted_probe_closes_its_route`; `:1692`
  `a_faulted_probe_fails_its_route_jobs_even_when_halted`; `:1739`
  `a_fault_marker_outlives_a_failure_the_queue_could_not_write`; `:1907`
  `a_panic_is_logged_marks_its_job_and_ends_the_process` (the marker's
  content, lines 1919-1924 and 1930).
- `crates/acquisition-daemon/src/daemon/tests/credentials.rs:545`
  `c148_a_panic_in_a_jobs_landing_marks_the_job` (the marker at 572-578).
- `REVIEW-CHECKLIST.md:68` names that last test as the holder of another
  property (a child ended by `exit` writes only under its parent's
  directory).
- No `tools/arch-check.sh` check, no `.cargo/mutants.toml` entry, no
  workflow line and no hook names the marker.

## 3. Words a user meets

No line of `CLI-REFERENCE.md`, `MCP-REFERENCE.md`, `README.md`,
`GLOSSARY.md`, `TESTING-NOTES.md`, a skill, clap help, an MCP tool text
or a golden speaks of the marker. What a user reads is a job's error
and the daemon log:

- `crates/acquisition-daemon/src/daemon/queue.rs:67` "interrupted by a
  fault in the daemon while it ran (the daemon log has the panic), and not
  replayed, so whatever broke the daemon is not sent again; resubmit if
  still wanted".
- `queue.rs:72` "a probe on this route broke the daemon the last time it
  ran, so the route is closed for its cooldown and nothing is sent on it;
  resubmit after the cooldown if still wanted" (also `queue.rs:569` "not
  sent on route {route}: …").
- The log: `start.rs:276` "; the fault marker {} names it", `:278`
  "could not be written"; `queue.rs:277`, `:288`, `:432`, `:695`, `:704`
  the `FAULT:` lines; `queue.rs:711` "{fault} failed by a fault".
- The kind those jobs carry is `interrupted`, worded "interrupted (the
  same job again)" at `CLI-REFERENCE.md:34`, `:608` and
  `crates/acquisition-cli/src/cli.rs:445`. It is shared and stays.

## 4. Rulings

- C134 (`decisions/daemon.md:26`): "A panic is logged through a handle
  that takes no lock, a marker names the job it ran in, and the process
  aborts; the next lifetime fails that job as faulted instead of
  replaying it (C6), and a probe's marker also closes its route for the
  cooldown, failing the jobs that would recreate it, so a body that
  breaks the daemon is sent once." Its *Pinned:* too (section 2).
- C47 (`AGENTS.md:154`), the *Why*: "a persisted queue turns a
  reproducible panic on bad input into a crash loop." It is the reason
  the marker exists; give-ups 1 and 2 together change what it rests on.
- C6 (retired) is named by C134 as what replays. Not found beyond the
  paper's own list: no other ruling speaks of the marker.

## 5. What must stay

- The hook's other three acts (`start.rs:284-300`): one log line through
  a clone of the log's file, the default hook's report, the end; taking
  no lock and holding no `Daemon`; installed before the restore and any
  send (`start.rs:505-511`).
- C134's listener half: `Accept` (`endpoint.rs:131`), `Daemon::serve`,
  `AcceptErrors`, `ACCEPT_PAUSE_CAP`, `ACCEPT_PAUSE_FIRST`
  (`start.rs:660-730`), and `Faulty`, `accept_failures`,
  `a_listener_error_is_served_through`,
  `a_run_of_listener_errors_logs_a_bounded_number_of_lines`
  (`tests/exit.rs:1933-2065`), which sit directly under the going tests.
- `ChokePoint::degrade` and the probe cooldown: a failed probe's own
  closure uses them (`kinds.rs:853`, `:895`, `:962`; C20).
- `restore_jobs`'s other arms: the unreadable tree (C47), the lost
  login (C50), the unknown account (C210), the mid-fan-out parent, the
  no-probe route. `every_write_landed` is read only to keep or remove
  the marker (`queue.rs:692-708`), so it goes with the marker and the
  arms' writes stay.
- `FailureKind::Interrupted`, `DoorBuilder::world` (`tests/door.rs:674`,
  used by `tests/login.rs:2088`, `:2149`; only its doc cites C134).
- The two tests that cite C47 with C134 for the abort
  (`tests/login.rs:1086`, `tests/refresh.rs:388`).

## 6. Undecided, and surprises

- There is no `Faulted` kind and no wire fixture for one. The marked job
  fails as `FailureKind::Interrupted` (`queue.rs:566`), the closed route
  degrades as `FailureKind::Upstream` (`queue.rs:430`). Nothing in the
  protocol crate goes; no frontend words a faulted job apart from the
  daemon's two sentences.
- The marker's stated reason is replay: "only a job is replayed (C6), so
  only a job can bring the fault back" (`start.rs:263-264`). Give-up 1
  alone ends replay, so every `goes` row here loses its reason under
  give-up 1 whether or not a breaker is built, and all four going tests
  stage a restored `daemon.db`. By the brief's rule these would be
  counted under give-up 1 if its reader names them.
- "Sent once" has a hole the code states: a panic in the HTTP library's
  connection tasks writes no marker, and its job is replayed, "one send
  for each start a client causes" (`dispatch.rs:34-38`).
- A daemon without a world writes and reads no marker
  (`queue.rs:263-266`).
- Left as `may-stay`, not decided: whether the panic's log line still
  names the job. If it does not, `RUNNING_JOB` (dispatch.rs 26-39), its
  two scopes, the landing test and its helpers in `credentials.rs`
  (486-591) and `Boundary::Child` go as well, about 120 lines.
- Left out: doc comments that only mention the marker (`tests/exit.rs`
  module doc 9-12, `tests/door.rs:676`, `daemon.rs:1499`) and the section
  comment at `tests/exit.rs:1454`: no item of their own.
