# desktop-578-round — The verbs hold one round of a refresh a frontend does not wait for

Issue #578, the second of its four briefs, after `desktop-578-texts`;
`desktop-578-door` and `desktop-578-window` follow, and the last one's
close closes #578. Builder: Opus.

## Goal

A frontend that does not wait can start one round of `acq refresh
--apply`, read how far it is, stop it and read its end, each as one
call on the verbs, in the sentences the terminal prints.

## Inputs

- C232 (a click in the window is a command typed at the terminal:
  Update is `acq refresh --apply`, one round a click) and C233 (the
  window holds no connection, and asks the daemon nothing while it
  watches no refresh).
- C46 (shared semantics live in Rust), C122 (pinned once, at the lowest
  crate), C165 (a job's end says its times), C111 (a plan spends each
  request once), C3 (the daemon exits an hour after its last
  connection).
- The texts and their arguments, as `desktop-578-texts` left them.
- The desktop program's production dependencies name neither the
  client, the protocol nor the planner, and gain none:
  `git show HEAD:crates/acquisition-desktop/Cargo.toml`.
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

## Decisions

1. **One round, held by the verbs**, `refresh::Round`: the program can
   name no `RefreshPlan`, `Realm` or `Client`. `Account::round(realm:
   &str, league: &str)` converts the realm word the window holds by
   `acquisition_verbs::frontend::realm`, whose sentence becomes
   `Fault::Other`, kind `refused`, as `acq web` makes it. It opens the
   account read-only (a second `Opened`, so no ask waits behind a
   daemon), then calls what `refresh_apply` calls with no plan
   file: `Opened::compile(realm, league, now, None)`, then
   `Opened::apply_to_land`. Never `Opened::plan`, which also asks a
   running daemon for a quote. It drops the connection and keeps the
   `Opened`, the plan, the `Apply` and the `Watermark`.
2. **One reading is one function, and `wait` is the loop over it.** It
   returns three things together, in the order `wait` reads them today:
   the `Progress`, where the caller asked for it; the `Outcome`, where
   the job is terminal; the halt `stranded` found, where it is not. A
   terminal reading carries both, so `wait` still hands its callback
   the last line before it returns the end. A caller that asks for no
   progress costs what the wait with no callback costs today: no tally,
   no closure query. The function judges nothing across readings:
   `Strand` stays as it is, and its caller feeds it.
3. **A round keeps its own `Strand`, and the instant it last fed it.**
   Two stranded readings mean a halt only a poll apart. A reading
   sooner than `POLL` after the last one fed (a Stop right after a
   reading, a second page) neither counts toward a halt nor clears one.
   The halt's refusal is made by one function `wait` also calls.
4. **What a reading comes to**, `Round::read`, a connection for each
   (`Frontend::observe`, then decision 2's function, progress asked):
   - the job is open: its progress, read again in one second;
   - it ended, by the daemon (`result_live` on that connection) or,
     with none running, by the ledger (`Frontend::result_on_disk`):
     decision 5's `Landed`; the round is over, and the daemon's last
     progress line stays above the report, as at the terminal;
   - a halt the wait would end on: its refusal; the round is over;
   - anything else (no daemon and the row unfinished, another daemon, a
     stalled peer): the fault's words, the round still open, read again
     in five seconds.
   The fault is the last reading's alone. A round that is over, or that
   submitted nothing, contacts no daemon when read.
5. **The end without a wait.** What follows the wait in
   `Opened::landed` becomes `Opened::landing(&self, plan, submitted,
   before, result)`; `landed` is the wait, `result_live` and it. A
   round calls `landing` alone. An end read from the ledger says no
   times: the last progress line says them, and it had none.
6. **Stop cancels by one criterion: a job this round submitted that it
   still holds open.** Then it is `Frontend::cancel` of that job and
   one reading; the daemon's `wrong_state` (the job ended between the
   reading and the cancel) and no daemon running are no faults of the
   click. Anything else (nothing to do, a spent plan, a round that is
   over) contacts nothing and returns the document as it stands: a
   spent plan's note can name another submitter's job.
7. **The round's document**, `Round::document(&dyn Spelling)`, is all a
   page is handed. Keys, each absent where it has nothing to say:
   `job_id`, of a job this round submitted; `open`; `applied`,
   `progress`, `fault`, `report` and `landed`, in the order drawn;
   `again`, the seconds to the next reading (one, five, or absent).
   `applied` is what the terminal prints before it waits, a spent
   plan's note and its line of what is left included. `report` is the
   job's and `landed` this submitter's (the changes, and what is left
   after a success alone), never merged. The spelling is for the
   fault's words alone: every text is made with no command given and
   the result is never offered, so a failure's line is its reason.

## Find first

Each lists candidates; none is an acceptance command.

- The recipe's signatures:
  `git grep -n -E 'pub (async )?fn (open_read_only|compile|apply_to_land|observe|attach|cancel|result_on_disk|result_live|landed|realm|wait)\b' -- crates/acquisition-verbs/src`
- The wait's parts, and every caller of the wait and the end:
  `git grep -n -e 'fn stranded' -e 'fn tally' -e 'fn closures_over' -e 'struct Strand' -e 'const POLL' -- crates/acquisition-verbs/src`
  and `git grep -n -e '\.landed(' -e 'jobs::wait(' -e ' wait(&mut' -e 'apply_to_land(' -- crates/acquisition-cli/src crates/acquisition-verbs ':!crates/acquisition-cli/src/web'`

## Done when

- `git show --stat` of each commit names no golden of the CLI and no
  `Cargo.toml`.
- A verbs test: `wait` hands its callback a terminal reading before it
  returns the outcome.
- Verbs tests over the mock, in `tests/daemon.rs`, beside
  `a_plan_held_whole_by_a_queued_job_has_no_remaining_count`, each
  asserting its stage before the act it sets up, so none passes by a
  race:
  - a round over a read-only account lands: `report`, and `landed` the
    changes and what is left, no `again`;
  - a first round's job reads open, its requests waiting, when a second
    round answers: the second is spent, names the first's job, has no
    `job_id`, and Stop on it leaves the first's job open;
  - a round whose job reads open is stopped and ends cancelled; one
    stopped after its end says its end;
  - the daemon stopped with the job unfinished: `open`, the ledger's
    words, five seconds; a daemon started again, no `fault`;
  - the job ended, then the daemon stopped before the round reads: the
    first reading has `report` and `landed` and no `again`;
  - a word that names no realm is refused in the verbs' sentence.
- A unit test: two stranded readings a poll apart end the round with
  the halt's refusal; two closer than a poll do not.
- A daemon whose idle exit is a few seconds exits on time while a round
  that is over is read again and again.
- One golden in `acquisition-verbs/tests/` holds the document at each
  state, naming the facts a reader must find.
- `tools/gate.sh` exits 0 on the last tree.

## Not in scope

- The texts and their arguments: `desktop-578-texts`. The window's
  door: `desktop-578-door`. Its routes, its page, its `Spelled` and the
  measurement: `desktop-578-window`. #579 to #582.
- Any request or answer on the wire, and any crate edge. Stop and say
  so if one is needed.

## Rules

`TEMPLATE.md`, and:
- One heavy job at a time on this machine: `free -g` before each.
- Do not push, write no close commit, and do not touch
  `roadmap/README.md`.

## Report

`TEMPLATE.md`.
