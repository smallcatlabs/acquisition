# desktop-578-round, whole — The apply's texts move to the verbs, then the verbs hold one round of a refresh

Issue #578. Builder: Opus. This is the round's part of the step written
whole, revised against its cold review
(`roadmap/reviews/desktop-578-round-brief-f52abca8c.md`). It is over the
cap (C174, what a brief carries) and is built as two briefs at the seam
the code has: `desktop-578-texts` (decisions 1 to 4), then
`desktop-578-round` (decisions 5 to 12). `desktop-578-door` and
`desktop-578-window` follow, and the window's close closes #578.

## Goal

First: every sentence `acq refresh --apply` prints, before its wait,
while it waits and at its end, is made by a function of the verbs, and
`acq` prints what it printed, byte for byte. Then: a frontend that does
not wait can start one round of that command, read how far it is, stop
it and read its end, each as one call on the verbs, in those sentences.
Nothing a player sees changes yet. The desktop window's Update is then a
button over these calls, with no meaning and no wording of its own.

## Inputs

- C232 (a click in the window is a command typed at the terminal:
  Update is `acq refresh --apply`, one round a click; a fault it shows
  is fixed in the verbs) and C233 (the window holds no connection, and
  asks the daemon nothing while it watches no refresh).
- C46 (shared semantics live in Rust), C143 (a shared text names no
  frontend's flag; a way on is spelled per surface), C53 (a text is a
  function of its document), C122 (pinned once, at the lowest crate),
  C153 (one golden per wording), C116 (no id in user-facing text), C16
  (a page draws the verbs' documents), C165 (a job's end says its
  times), C111 (a plan spends each request once), C3 (the daemon exits
  an hour after its last connection).
- `roadmap/briefs/desktop-refresh.md`, sections 2.1 to 2.4; where this
  brief differs, it was read against the code.
- The desktop program's production dependencies name neither the
  client, the protocol nor the planner (all three are
  `[dev-dependencies]`): `git show HEAD:crates/acquisition-desktop/Cargo.toml`.
  It gains no edge.
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

## Decisions

### The texts

1. **Three texts of an apply become verbs functions, and the CLI prints
   what they return.**
   - Before the wait: the `applying N requests as job J` line, which
     `apply_plan` formats inline, and the nothing-to-do text
     (`render_nothing_to_do`, `nothing_to_do` and the plan's
     `facts_line`). A spent plan's note is the verbs' already. Update on
     a fresh league is the commonest click, so its sentence must be the
     terminal's.
   - While it waits: `progress_line` with `job_line`, `children_line`
     and `closure_words`, and the times a terminal reading's line ends
     with, which `Progressor::report` appends today (`times_said`). One
     function says the line whole, times included; `Progressor` keeps
     the tty's redraw and its pace, and no words.
   - At the end: `job_report` with `child_rows`, the way on's line, the
     line of what changed (`changes_line`) and the line of what is left
     (`remaining_line`'s sentences).
   They move as they are, with the unit tests that hold them. A helper
   another renderer of the CLI also calls (`dur`, `policy_window`,
   `requests`, `at_cap`) moves and is called from there, never copied.
2. **A command a sentence names is an argument its caller spells**
   (C143). No moved function takes a `Spelling`: none of these commands
   is a `Way` every surface spells, and the CLI builds each as it does
   today. With none given, the clause that names it is left out and the
   rest stands:
   - `acq result <id> --json` in the report: the line "what it fetched
     is kept with the result" is left out, and "and N more failed" ends
     there.
   - `acq store events …` after the changes: no parenthesis.
   - the plan command in what is left: `left: N more are planned now
     (…)`, beside `left: nothing — every covered entry is fresh`. Given,
     it is today's sentence whole, `next: … ; plan and apply until the
     plan says nothing to do`: that tail is a terminal's procedure, so
     it goes with the command.
   - the wait hint inside the `applying` line: the caller's string, and
     `wait_hint` stays the CLI's.
3. **The way on's line reads the result's offers, and counts no rest**
   (C53, C143). Its caller offers first, with its `Surface`, as
   `apply_plan` does (`Landed::offered`, `JobResult::offered`). The
   function says the way on's words and the first offer's line. ", and
   N more in `--json`'s offers" names a CLI flag, so the CLI's
   `way_on_line` stays, as the wrapper that appends it. A result never
   offered has no offer, and its line is the way on's words alone, by
   the branch the function has today: the reason is kept either way.
4. **Nothing else moves.** Pricing's and the shop's `facts_line`, the
   store status's `status_facts_line`, `acq web`'s own `closure_words`
   and the rest of `acq refresh --plan`'s rendering stay where they
   are, and no surface's words change.

### The round

5. **One round, held by the verbs.** The program can name no
   `RefreshPlan`, `Realm` or `Client`, so what a frontend keeps of a
   refresh it does not wait for is a verbs type, `refresh::Round`.
   `Account::round(realm: &str, league: &str)` takes the realm as the
   word the window holds and converts it by
   `acquisition_verbs::frontend::realm`, whose sentence becomes
   `Fault::Other`, kind `refused`, as `acq web` makes it. It opens the
   account read-only (a second `Opened`, so no ask of the window waits
   behind a daemon), then calls what `refresh_apply` calls with no plan
   file: `Opened::compile(realm, league, now, None)`, then
   `Opened::apply_to_land`. Never `Opened::plan`, which also asks a
   running daemon for a quote. It drops the connection and keeps the
   `Opened`, the plan, the `Apply` and the `Watermark`. A refusal is
   the verbs' `Fault`, unchanged.
6. **One reading is one function, and `wait` is the loop over it.** It
   returns three things together, in the order `wait` reads them today:
   the `Progress`, where the caller asked for it; the `Outcome`, where
   the job is terminal; the halt `stranded` found, where it is not. A
   terminal reading carries both its progress and its outcome, so
   `wait` still hands its callback the last line before it returns the
   end, which is where the terminal says a job's times. A caller that
   asks for no progress costs what the wait with no callback costs
   today: no tally and no closure query. The function judges nothing
   across readings: `Strand` stays as it is, and its caller feeds it.
7. **A round keeps its own `Strand`, and the instant it last fed it.**
   Two stranded readings mean a halt only a poll apart. A reading that
   comes sooner than `POLL` after the last one fed (a Stop right after
   a reading, a second page) neither counts toward a halt nor clears
   one. The halt's refusal is made by one function `wait` also calls.
8. **What a reading comes to**, `Round::read`, a connection for each
   (`Frontend::observe`, then decision 6's function, progress asked):
   - the job is open: its progress, read again in one second;
   - it ended, by the daemon (`result_live` on that connection) or,
     with none running, by the ledger (`Frontend::result_on_disk`):
     decision 9's `Landed`; the round is over. The daemon's last
     progress line stays, as the terminal leaves it above the report;
   - a halt the wait would end on: its refusal; the round is over;
   - anything else (no daemon and the row unfinished, another daemon, a
     stalled peer): the fault's words, the round still open, read again
     in five seconds. A daemon `acq` is replacing is absent for a
     moment, and that must not lose the line.
   The fault is the last reading's alone: the next reading that
   succeeds clears it. A round that is over, or that submitted nothing,
   contacts no daemon when read: a connection stamps the daemon's
   activity at its start and its end
   (`git grep -n mark_activity -- crates/acquisition-daemon/src/daemon/server.rs`).
9. **The end without a wait.** `Opened::landed` waits on a connection
   it is handed. What follows the wait becomes `Opened::landing(&self,
   plan, submitted, before, result)`; `landed` is the wait,
   `result_live` and it. A round calls `landing` alone. An end read
   from the ledger says no times: the last progress line says them, and
   that reading had none.
10. **Stop cancels by one criterion: a job this round submitted that it
    still holds open.** Then it is `Frontend::cancel` of that job and
    one reading; the daemon's `wrong_state` (the job ended between the
    reading and the cancel) and no daemon running are no faults of the
    click, and the reading says the end, or the ledger's words.
    Anything else (nothing to do, a spent plan, a round that is over)
    contacts nothing and returns the document as it stands: a spent
    plan's note can name another submitter's job, and Stop never
    cancels it.
11. **The round's document**, `Round::document(&dyn Spelling)`, is all
    a page is handed. Keys, each absent where it has nothing to say:
    `job_id`, of a job this round submitted; `open`; `applied`,
    `progress`, `fault`, `report` and `landed`, in the order drawn;
    `again`, the seconds to the next reading (one, five, or absent).
    `applied` is what the terminal prints before it waits, a spent
    plan's note and its line of what is left included. `report` is the
    job's (the report and the way on's line) and `landed` this
    submitter's (the changes, and what is left after a success alone,
    as the terminal prints them), never merged: "changed … since the
    apply started" counts every writer's changes.
12. **A round names no command and offers no way.** The spelling is for
    the fault's words alone (`fault_words`). Every text is made with no
    command given (decision 2), and the result is never offered
    (decision 3), so a failure's line is its reason. A window that
    spells a way on is a later step's, with a `Surface` of its own.

## Find first

Each lists candidates; the report says which are in scope. None of
these is an acceptance command.

- The texts, their callers and helpers (it also finds pricing's and the
  store's, which stay):
  `git grep -n -e progress_line -e job_line -e children_line -e closure_words -e times_said -e job_report -e child_rows -e way_on_line -e changes_line -e remaining_line -e wait_hint -e nothing_to_do -e facts_line -e '"applying ' -- crates/acquisition-cli/src ':!crates/acquisition-cli/src/web'`
- What holds the terminal's bytes, none of which may move (the progress
  line's end and a failure's rows and way on among them):
  `git grep -l -E 'applying [0-9]|more are planned now|since the apply started|next in ~|lists every id|nothing to do|: done; submitted |child jobs failed|own result says why|closed: ' -- crates/acquisition-cli/tests crates/acquisition-mcp/tests`
- The way on, its offers and the surfaces that spell them:
  `git grep -n -e 'fn offered' -e 'fn offer' -e 'struct WayOn' -e 'Surface for' -e "more in" -- crates/acquisition-verbs crates/acquisition-cli/src crates/acquisition-mcp/src`
- The recipe's signatures:
  `git grep -n -E 'pub (async )?fn (open_read_only|compile|apply_to_land|observe|attach|cancel|result_on_disk|result_live|landed|realm|wait)\b' -- crates/acquisition-verbs/src`
- The wait's parts, and every caller of the wait and the end:
  `git grep -n -e 'fn stranded' -e 'fn tally' -e 'fn closures_over' -e 'fn outcome_live' -e 'struct Strand' -e 'const POLL' -- crates/acquisition-verbs/src`
  and `git grep -n -e '\.landed(' -e 'jobs::wait(' -e ' wait(&mut' -e 'apply_to_land(' -- crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-verbs ':!crates/acquisition-cli/src/web'`
- The tests to build beside:
  `git grep -n -e 'fn a_plan_held_whole_by_a_queued_job' -e 'fn a_plan_applied_twice' -e 'fn a_cancel_is_one_document' -e 'async fn world' -- crates/acquisition-verbs/tests`

## Done when

The texts:

- This prints nothing:
  `git grep -n -E 'fn (progress_line|job_line|children_line|closure_words|times_said|job_report|child_rows|changes_line|nothing_to_do|render_nothing_to_do)\b|fn facts_line\(plan|"applying ' -- crates/acquisition-cli/src ':!crates/acquisition-cli/src/web'`
  The CLI keeps `way_on_line`, `remaining_line` and `wait_hint`, each
  a caller that spells a command, and `Progressor`.
- `git show --stat` of each commit names no golden, no `Cargo.toml`,
  and no file under `crates/acquisition-mcp`, `-protocol`, `-daemon`,
  `-client`, `-desktop` or `-window`.
- Verbs unit tests: the progress line of a terminal reading ends with
  its times; each text of decision 2 with its command and with none;
  one failure with several ways on, offered by a surface that spells
  them and never offered: both say the reason, the first says one
  command line and no count, the second none.
- A CLI unit test of `way_on_line` over that failure: the count of the
  rest, which no test and no golden holds today.

The round:

- `git show --stat` of each commit names no file under
  `crates/acquisition-cli/tests/goldens`, no `Cargo.toml`, and no file
  under `crates/acquisition-mcp`, `-protocol`, `-daemon`, `-client`,
  `-desktop` or `-window`.
- A verbs test: `wait` hands its callback a terminal reading before it
  returns the outcome.
- Verbs tests over the mock, in `tests/daemon.rs`. Each asserts its
  stage before the act it sets up, so none passes by a race:
  - a round over a read-only account lands: `report`, and `landed` the
    changes and what is left, no `again`;
  - a first round's job reads open, its requests waiting (the mock
    starts them 200 ms apart), when a second round answers: the second
    is spent, its note names the first's job, it has no `job_id`, and
    Stop on it cancels nothing: the first's job reads open after;
  - a round whose job reads open is stopped and ends cancelled; one
    stopped after its end says its end;
  - the daemon is stopped with the job unfinished: the round stays
    `open`, with the ledger's words and five seconds; a daemon started
    again, the next reading has no `fault`;
  - the job ends, then the daemon is stopped before the round reads:
    the first reading has `report` and `landed` and no `again`;
  - a word that names no realm is refused in the verbs' sentence.
- A unit test: two stranded readings a poll apart end the round with
  the halt's refusal; two closer than a poll do not.
- A daemon whose idle exit is a few seconds exits on time while a round
  that is over is read again and again (staged as
  `crates/acquisition-cli/tests/daemon_idle_exit.rs` stages its daemon).
- One golden in `acquisition-verbs/tests/` holds the document at each
  state, naming the facts a reader must find.
- `tools/gate.sh` exits 0 on the last tree of each brief.

## Not in scope

- The window's door (`desktop-578-door`); its routes, its page, its
  `Spelled` and the measurement of one reading (`desktop-578-window`).
  The list redrawing: #579. A refresh started elsewhere: #580. Sign in:
  #581. The pages: #582.
- Pricing's, the shop's and the store status's lines, `acq refresh
  --plan`'s renderers, `acq web`'s closure words (C191), and the MCP's
  documents.
- A way on a window spells, and a `Surface` for the desktop program.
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
