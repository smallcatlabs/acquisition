# desktop-578-round — The verbs hold one round of a refresh, and say it in the terminal's sentences

Issue #578, the first of its three briefs: `desktop-578-door` and
`desktop-578-window` follow, and the last one's close closes #578.
Builder: Opus.

## Goal

A frontend that does not wait can start one round of `acq refresh
--apply`, read how far it is, stop it and read its end, each as one
call on the verbs, and every sentence it shows is the one the terminal
prints, made by one function. Nothing a player sees changes yet: `acq`
prints what it printed, byte for byte. The window's Update is then a
button over these calls.

## Inputs

- C232 (a click in the window is a command typed at the terminal:
  Update is `acq refresh --apply`, one round a click) and C233 (the
  window holds no connection, and asks the daemon nothing while it
  watches no refresh).
- C46 (shared semantics live in Rust), C143 (a shared text names no
  frontend's flag), C122 (pinned once, at the lowest crate), C116 (no
  id in user-facing text), C16 (a page draws the verbs' documents), C3
  (the daemon exits an hour after its last connection).
- `roadmap/briefs/desktop-refresh.md`, sections 2.1 to 2.4; where this
  brief differs, it was read against the code.
- `crates/acquisition-desktop/Cargo.toml`: the program links neither
  the client, the protocol nor the planner, and gains no edge.
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

## Decisions

1. **One round, held by the verbs.** The program can name no
   `RefreshPlan`, `Realm` or `Client`, so what a frontend keeps of a
   refresh it does not wait for is a verbs type, `refresh::Round`.
   `Account::round(realm, league)` opens the account read-only (a second
   `Opened`, so no ask of the window waits behind a daemon), then calls
   what `refresh_apply` calls with no plan file: `Opened::compile(realm,
   league, now, None)`, then `Opened::apply_to_land`. Never
   `Opened::plan`, which also asks a running daemon for a quote. It
   drops the connection and keeps the `Opened`, the plan, the `Apply`
   and the `Watermark`. A refusal is the verbs' `Fault`, unchanged.
2. **The wait's loop body is one function, and a round calls it.**
   `jobs::wait` reads the status, the tally, the closures and the halt
   inline. That body becomes one function of a connection, a job and
   the wait's `Strand`, answering the `Progress`, the end, or the
   halt's refusal; `wait` is the loop over it. So a halt ends a round
   in the terminal's words, and no second tally exists.
3. **What a reading comes to**, `Round::read`, a connection for each
   (`Frontend::observe`, then decision 2's function):
   - the job is open: its `Progress`, read again in one second;
   - it ended, by the daemon or, with none running, by the ledger
     (`Frontend::result_on_disk`): decision 4's `Landed`; the round is
     over;
   - a halt the wait would end on: its refusal; the round is over;
   - anything else (no daemon and the row unfinished, another daemon, a
     stalled peer): the fault's words, the round still open, read again
     in five seconds. A daemon `acq` is replacing is absent for a
     moment, and that must not lose the line.
   A round that is over, or that submitted nothing, contacts no daemon
   when read: a connection stamps the daemon's activity at its start
   and its end (`git grep -n mark_activity -- crates/acquisition-daemon/src/daemon/server.rs`).
4. **The end without a wait.** `Opened::landed` waits on a connection
   it is handed. What follows the wait becomes `Opened::landing(&self,
   plan, submitted, before, result)`; `landed` is the wait,
   `result_live` and it. A round calls `landing` alone.
5. **Stop is `acq cancel`**: `Round::stop` is `Frontend::cancel` of the
   round's own job, then one reading. The daemon's `wrong_state` (the
   job had ended) and no daemon running are no faults of the click: the
   reading says the end, or the ledger's words. It starts no daemon.
6. **An apply's three texts are verbs functions, and the CLI prints
   what they return.** What the apply said (the `applying N requests as
   job J` line, the nothing-to-do text, a spent plan's note with its
   wait hint and what is left); the progress line with its closures;
   the end (`job_report` and `way_on_line`, then the lines `apply_plan`
   prints after them: the changes, and what is left, which it prints
   after a success alone). They move as they are, with their unit tests.
   The sentence is the terminal's whole, `job 12 (<account id>): 30/112
   done, … (stash waits)`, head included.
7. **A command in a sentence is spelled by the caller.** The speller
   (`terminal::way_words`) is the CLI's. A moved function takes each
   command it names: `ways::Spelling::way` where a `Way` spells it to
   the byte, an argument where none does (`acq result <id> --json`,
   `acq store events`). A clause whose command is not spelled is left
   out, as `fault_words` leaves one out.
8. **The round's document**, `Round::document(&dyn Spelling)`, is all a
   page is handed. Keys, each absent where it has nothing to say:
   `job_id`; `open`; `applied`, `progress`, `fault`, `report` and
   `landed`, decision 6's texts in the order drawn; `again`, the seconds
   to the next reading (one, five, or absent). `report` is the job's and
   `landed` this submitter's, never merged: "changed … since the apply
   started" counts every writer's changes, as at the terminal.

## Find first

Each lists candidates; the report says which are in scope.

- The sentences, their callers, helpers and unit tests:
  `git grep -n -e progress_line -e job_line -e children_line -e closure_words -e job_report -e child_rows -e way_on_line -e changes_line -e remaining_line -e wait_hint -e nothing_to_do -e facts_line -e '"applying ' -- crates/acquisition-cli/src ':!crates/acquisition-cli/src/web'`
- What holds the terminal's bytes, none of which may move:
  `git grep -l -E 'applying [0-9]|more are planned now|since the apply started|next in ~|lists every id|nothing to do' -- crates/acquisition-cli/tests crates/acquisition-mcp/tests`
- The wait's body and the end's callers:
  `git grep -n -e 'fn wait' -e 'fn stranded' -e 'fn tally' -e 'fn closures_over' -e 'struct Strand' -e '\.landed(' -e apply_to_land -- crates`

## Done when

- `git show --stat` of each commit names no golden of the CLI, no
  `Cargo.toml`, and no file under `crates/acquisition-mcp`,
  `-protocol`, `-daemon`, `-client`, `-desktop` or `-window`.
- The first "Find first" command prints no definition: each is a call
  into the verbs.
- Verbs tests over the mock, beside
  `a_plan_applied_twice_is_spent_the_second_time`: a round over a
  read-only account lands, its `landed` the changes and what is left;
  a second round at once is spent and names the first's job; a round
  stopped as it is submitted ends cancelled, and one stopped after its
  end says its end; a round read with no daemon and its job unfinished
  stays `open`, with the ledger's words and five seconds.
- A daemon whose idle exit is a few seconds exits on time while a round
  that is over is read again and again (staged as
  `crates/acquisition-cli/tests/daemon_idle_exit.rs` stages its daemon).
- One golden in `acquisition-verbs/tests/` holds the document at each
  state, naming the facts a reader must find.
- `tools/gate.sh` exits 0 on the last tree.

## Not in scope

- The window's door (`desktop-578-door`); its routes, its page, its
  `Spelled` and the measurement of one reading (`desktop-578-window`).
  The list redrawing: #579. A refresh started elsewhere: #580. Sign in:
  #581. The pages: #582.
- Any request or answer on the wire, and any crate edge. Stop and say
  so if one is needed.
- A tab said by its name in a report's rows (#182): file it.

## Rules

`TEMPLATE.md`, and:
- One heavy job at a time on this machine: `free -g` before each.
- Do not push, write no close commit, and do not touch
  `roadmap/README.md`.

## Report

`TEMPLATE.md`.
