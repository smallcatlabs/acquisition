# desktop-578 — The desktop window's Update, its line, Stop and the refresh's end

Issue #578, step 1 of `roadmap/briefs/desktop-refresh.md` (sections 2.1
to 2.4 and 2.6). Builder: Opus. This is the step written whole. It is
over the cap (C174, what a brief carries) and is built as three briefs:
`desktop-578-round` (decisions 1 to 8), `desktop-578-door` (9 to 11) and
`desktop-578-window` (12 to 16), whose close closes #578.

## Goal

A person at the desktop window clicks Update. The league on screen is
brought up to date under their sync policy, as `acq refresh --apply`
does at a terminal: one round a click, nothing sent without one. A line
under the window's header says how far the refresh is, in the sentence
the terminal prints, and the button is Stop while it runs. At its end
the window says what the job fetched, skipped or failed and why, then
what changed in the account since the click and what is left. A window
left open across an update of Acquisition replaces no daemon and says to
close it and open it again. A window that is not refreshing asks the
daemon nothing, so it never keeps one from its idle exit.

It matters because the window is the first surface a person with no
terminal refreshes from, and because every word it shows is one an
agent already reads at the terminal and the MCP: the window adds a
button, never a meaning.

## Inputs

- C232 (a click in the window is a command typed at the terminal:
  Update is `acq refresh --apply` for the league shown, one round a
  click, nothing sent without a click; a fault it shows is fixed in the
  verbs) and C233 as the owner's session amends it: only a person's
  click opens the use door, which is `acq`'s: it starts `acqd` where
  none runs and replaces one of this world that is not the `acqd` beside
  the window. A window whose sibling `acqd` is no longer the file it was
  at the window's start opens no door: it replaces nothing, and says to
  close it and open it again. The window holds no connection, and asks
  the daemon nothing while it watches no refresh. Each loses `Unbuilt
  (#578)` and gains its *Pinned:* line in the commit whose tests hold
  it.
- C46 (shared semantics live in Rust), C12 (a frontend consumes the
  protocol and the store's read API), C16 and C202 (the page draws the
  verbs' documents and decides nothing), C138 and C207 (a route stands
  under the listener's one guard and mutates only by POST), C208 (the
  window's rules link the search and the store alone), C143 (a shared
  text names no frontend's flag), C116 (no id in user-facing text), C122
  (pinned once, at the lowest crate), C153 (a finding joins a surface
  that exists), C187 (a script's rule is held by a browser-driven check),
  C3 (the daemon exits an hour after its last connection), C10 and C84
  (an observer never spawns or replaces; the identity is the contract
  and the artifact), C82 (a frontend spawns only its sibling `acqd`),
  C27 (a client that disappears leaves its jobs running), C111 (a plan
  spends each request once, checked before the submit).
- `roadmap/briefs/desktop-refresh.md` and its review
  `roadmap/reviews/desktop-refresh-brief-4e98f8f32.md`. Where this brief
  and the design differ, this brief was read against the code.
- `crates/acquisition-desktop/Cargo.toml`: the program links the verbs,
  the window's rules, the listener, the search and the store. It links
  neither the client, the protocol nor the planner, and gains no edge.
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

## Decisions

### The shared layer

1. **One round, held by the verbs** (C46, C232). The program can name
   no `RefreshPlan`, `Realm`, `Client` or `FileIdentity`, so what a
   frontend keeps of a refresh it does not wait for is a verbs type,
   `refresh::Round`, and each route is one call on it. `Account::round(realm,
   league)` opens the account read-only (a second `Opened`, so no ask of
   the window waits behind a daemon), then calls what `refresh_apply`
   calls with no plan file: `Opened::compile(realm, league, now, None)`,
   then `Opened::apply_to_land`. It never calls `Opened::plan`, which
   also asks a running daemon for a quote. It drops the connection and
   keeps the `Opened`, the plan, the `Apply` and the `Watermark`. A
   refusal (no policy, a league it does not cover, no session) is the
   verbs' `Fault`, as at the terminal.
2. **The wait's loop body is one function, and a round calls it.**
   `jobs::wait` reads the status, the tally, the closures and the halt
   inline. That body becomes one function of a connection, a job and the
   wait's `Strand`, answering the `Progress`, the end, or the halt's
   `upstream` refusal; `wait` is the loop over it. So a halt ends a round
   in the words it ends the terminal's wait, and no second tally exists.
3. **What a reading comes to**, `Round::read`, a connection for each
   (`Frontend::observe`, then decision 2's function):
   - the job is open: its `Progress`, read again in one second;
   - the job ended, by the daemon or, with none running, by the ledger
     (`Frontend::result_on_disk`): decision 4's `Landed`, and the round
     is over;
   - a halt the wait would end on: its refusal, and the round is over;
   - anything else (no daemon and the ledger's row unfinished, another
     daemon, a stalled peer): the fault's words, the round still open,
     read again in five seconds. A daemon that `acq` is replacing is
     absent for a moment, and that must not lose the line.
   A round that is over, or that submitted nothing, contacts no daemon
   when read (C233; C3: a connection stamps the daemon's activity at its
   start and its end, `git grep -n mark_activity -- crates/acquisition-daemon/src/daemon/server.rs`).
4. **The end without a wait.** `Opened::landed` waits on a connection it
   is handed, then reads the result, the store's changes and what is
   left. What follows the wait becomes `Opened::landing(&self, plan,
   submitted, before, result)`, and `landed` is the wait, `result_live`
   and it. A round holds no connection, so it calls `landing` alone.
5. **Stop is `acq cancel`** (C232): `Round::stop` is `Frontend::cancel`
   of the round's own job, then one reading. The daemon's `wrong_state`
   (the job had ended) and no daemon running are not faults of the
   click: the reading says the end, or the ledger's words. `cancel`
   attaches, so Stop starts no daemon.
6. **The terminal's three texts of an apply are verbs functions, and
   the CLI prints what they return.** What the click's apply said (the
   `applying N requests as job J` line, the nothing-to-do text, a spent
   plan's note with its wait hint and what is left); the progress line
   with its closures; the end (`job_report` and `way_on_line`, then the
   lines `apply_plan` prints after them: the changes, and what is left
   where it prints that, which is after a success alone). They move as
   they are, with the unit tests that hold them (C122), and no golden of
   the CLI moves. The window draws the terminal's sentence whole: `job
   12 (<account id>): 30/112 done, 2 running, 80 waiting, next in ~343s
   (stash waits)`, where the design quotes it without its head.
7. **A command in a sentence is spelled by the caller** (C143). The
   CLI's speller (`terminal::way_words`) is the CLI's, so a moved
   function takes each command it names: `ways::Spelling::way` where a
   `Way` spells it to the byte (`Way::RefreshPlan` in the line of what is
   left, `Way::Result` in the wait hint), an argument where none does
   (`acq result <id> --json` in the report, `acq store events` in the
   changes). A clause whose command is not spelled is left out, as
   `fault_words` leaves one out. The window's `Spelled` answers
   `Way::RefreshPlan` and `Way::RefreshApply` with its button's name,
   `Update`, and no other new way.
8. **The round's document**, `Round::document(&dyn Spelling)`, is all a
   page is handed (C16; C138: a route carries the verbs' document). Its
   keys, each absent where it has nothing to say: `job_id`; `open`;
   `applied`, `progress`, `fault`, `report` and `landed`, the texts of
   decision 6 in the order drawn; `again`, the seconds until the next
   reading (one, five, or absent). Two reports, never merged: `report`
   is the job's, and `landed` is this submitter's, whose "changed …
   since the apply started" counts every writer's changes, as at the
   terminal. One golden in `acquisition-verbs/tests/`, a round at each
   state.

### The door

9. **`Frontend::window(via)`**, a third door beside `human` and `agent`
   (C233). `Door` gains `Window { sibling: Option<FileIdentity> }`: the
   `acqd` beside the program as `acquisition_client::artifact::sibling()`
   identifies it at the call, none where it finds none. The program
   links no client crate and gains no edge, so the value is the verbs'.
   `Door` stops being `Copy`. It has one reader, `Frontend::connect`,
   where a `Window` takes `ConnectOptions::interactive`, the terminal's
   rights whole: it starts `acqd` where none runs and replaces one of
   this world that is not its sibling. A field on `Frontend` instead
   would break the six tests that build one by literal
   (`git grep -n 'door: ' -- crates`). No file of the client crate
   changes: its door has no third policy.
10. **A window from before an update opens no door.**
    `Frontend::connect` (an apply's) and `Frontend::observe` (a
    reading's and, through `attach`, a cancel's) begin a `Window`'s call
    by identifying the sibling again. The same file (`same_file_as`), or
    none at either look (the door then says its own words, as `acq`'s
    does): the call goes on. Otherwise it is `Fault::Updated`:
    "Acquisition was updated since this window opened: close it and open
    it again". No daemon is contacted first: an observer that met the
    newer daemon would say to stop it, the wrong act for an old window.
    The identity alone decides, never a hash: a reinstall of the same
    bytes costs one reopen and stops nothing. Its kind is the existing
    `incompatible` (this program and the `acqd` beside it are no longer
    one build), since a new kind is a word every frontend's reader
    learns for a fault only a window meets. Its sentence carries its
    remedy: `fault_words` says it as it stands, in the arm that says a
    fault's own words, with no `Way`, no `Act` and no `next`, because a
    `next` is a command run from a terminal and this act has none. So
    the terminal's and the MCP's spellers gain no arm.
11. **A window watching a refresh when its sibling changes says the
    same sentence, and its round is over.** `Round::read` and
    `Round::stop` meet `Updated` at their door: the document's `fault`
    is the sentence, `open` is false and `again` is absent, because the
    file the window started beside does not come back, so no later
    reading could differ. The refresh goes on untouched: the round holds
    no connection, the check stands before any contact, and a job
    outlives its client (C27). Its end is the terminal's to say (`acq
    result`), and a reopened window's once #580 shows a refresh it did
    not start.

### The program

12. **Three routes under the token**, each one call of the round's.
    - `POST /update`, body `{"address"}` as an ask's. The league is
      `State::read(address).league()`, the window's one codec; with none
      it is refused: "Update refreshes the league the window stands in:
      choose a league first". With a round open it starts nothing and
      answers that round: one refresh a window, as one command a
      terminal. Else `Account::round`. It answers as submitted, with no
      reading, so its answer is always `open` where a job was submitted.
    - `GET /update`: one `Round::read`, then the document.
    - `POST /update/stop`, body `{"job_id"}`: refused, nothing
      cancelled, unless it names the open round's job ("this window is
      not refreshing as job N: nothing was stopped"), so no page stops a
      job the window did not start, another account's included. Else
      `Round::stop`.
    Each answers the round's document, `{}` before any click. A refusal
    is `{"kind","words"}` with a failing status, as `/ask`'s, its words
    `fault_words` with the program's `Spelled`. The round stands behind
    a `tokio::sync::Mutex` of its own, never the lock an ask takes.
13. **No mark, no idle poll and no fourth route yet.** The design's
    store's mark has no reader until #579 redraws the list, and without
    it a page has nothing to ask while no round is open, so it asks
    nothing. `POST /update/dismiss` is left out: the issue names three
    routes, and an ended round's lines stand until the next Update
    replaces them.
14. **The page**: one more script, `update.js`, owning the refresh's
    lines, its one button (Update, or Stop while `open`) and the one
    timer the page holds. It draws by `textContent` and sends through
    the asker, which alone names `fetch(`
    (`each_served_script_owns_one_thing`). It reads `GET /update` once
    as it starts, so a reload shows the round the program holds. It
    decides nothing: the lines in the document's order, the button by
    `open`, the next read by `again`.
15. **The program is `Frontend::window("desktop")`**, kept with its
    `Account` beside the round. The module doc, `Cargo.toml`'s comment,
    `--help`'s first sentence ("sending nothing to Path of Exile") and
    the README's paragraph say what is now true: only a click reaches a
    daemon, and closing the window stops nothing (C27).

### The measurement

16. **One reading's cost is read at the close.** An
    ignored test in `crates/acquisition-verbs/tests/daemon.rs`, printed
    and run by hand as `generated_completion.rs`'s measurement is, over
    the mock: a parent of 1,000 children, one of 3,000, and a parent of
    one child under 5,000 newer jobs, each submitted by hand as
    `audits/simpler-daemon-2026-12/memory-run.py` submits its applies.
    For each, twenty readings of decision 2's function on a connection
    of their own: the median and the largest in milliseconds, and the
    bytes of the parent's status and of the list's rows read, as JSON.
    Run on a release build with nothing else on the machine (C185).
    Whatever it reads, this step builds nothing more: it ships the
    reading it has. Where a median passes 100 ms for any input, the
    close files the owner's question as an issue (C179, what reaches
    him: children's counts on a parent's status, or a line that reads
    every five seconds, the design's decision 8) and says so. Three open
    parents is #580's input: this step watches one.

## Find first

Each lists candidates; the report says which are in scope.

- The sentences, their callers, their helpers and their unit tests:
  `git grep -n -e progress_line -e job_line -e children_line -e closure_words -e job_report -e child_rows -e way_on_line -e changes_line -e remaining_line -e wait_hint -e nothing_to_do -e facts_line -e '"applying ' -- crates/acquisition-cli/src ':!crates/acquisition-cli/src/web'`
- The goldens and tests that hold the terminal's bytes, none of which
  may move:
  `git grep -l -E 'applying [0-9]|more are planned now|since the apply started|next in ~|lists every id|nothing to do' -- crates/acquisition-cli/tests crates/acquisition-mcp/tests`
- The wait's body and the end's callers:
  `git grep -n -e 'fn wait' -e 'fn stranded' -e 'fn tally' -e 'fn closures_over' -e 'struct Strand' -e '\.landed(' -e 'apply_to_land' -- crates`
- Every door the verbs open, to see which pass `connect` and `observe`:
  `git grep -n -e 'Client::connect' -e 'Client::observe' -e '\.connect()' -e '\.observe()' -e '\.attach()' -- crates/acquisition-verbs/src`
- The door's readers and the literals:
  `git grep -n -e 'door: ' -e 'Door::Human' -e 'Door::Agent' -e 'self\.door' -- crates ':!crates/acquisition-client'`
- The sibling's identity, and the faults that say their own words:
  `git grep -n -e 'fn sibling' -e same_file_as -e 'fault.to_string()' -e '"incompatible"' -- crates/acquisition-client/src crates/acquisition-protocol/src crates/acquisition-verbs/src`
- The page's one sender, and the harness's knobs, login and staging:
  `git grep -n -e 'fetch(' -e 'ASKER' -e 'ACQ_NO_SPAWN' -- crates/acquisition-desktop`
  and `git grep -n -e 'fn login' -e 'fn start_daemon' -e 'fn stage' -e 'stop_on_drop' -- crates/acquisition-client/tests/harness crates/acquisition-cli/tests`
- The texts to make true:
  `git grep -n -i -e 'connects to no daemon' -e 'sending nothing' -e 'Unbuilt (#578)' -- crates/acquisition-desktop decisions AGENTS.md README.md`

## Done when

- `git show --stat` of the shared layer's commits names no file under
  `crates/acquisition-cli/tests/goldens`, `crates/acquisition-mcp`,
  `crates/acquisition-protocol` or `crates/acquisition-daemon`, and no
  `Cargo.toml`.
- The first "Find first" command prints no definition under
  `crates/acquisition-cli/src`: each is a call into the verbs.
- Verbs tests over the mock (`tests/daemon.rs`, beside
  `a_plan_applied_twice_is_spent_the_second_time`): a round over a
  read-only account lands, its `landed` the changes and what is left;
  a second round at once is spent and names the first's job; a round
  stopped as it is submitted ends cancelled, and one stopped after its
  end says its end; a round read with no daemon and its job unfinished
  keeps `open`, says the ledger's words and five seconds; and a daemon
  whose idle exit is a few seconds exits on time while a round that is
  over is read again and again, since one connection would restart its
  clock (C3; staged as `crates/acquisition-cli/tests/daemon_idle_exit.rs`
  stages its daemon).
- One golden holds the round's document at each state, and names the
  facts a reader must find (C122).
- Verbs tests in `tests/daemon.rs`: a `Window` door whose kept
  identity is not the sibling's refuses `connect` and `observe` as
  `Updated`, in the sentence, and a daemon with an open job keeps its
  pid and its job; one whose kept identity is the sibling's connects as
  `human` does; an open round read or stopped through the first says
  the sentence, is over, and its job is still open in the daemon.
- `git diff --stat` over the door's commits names no file under
  `crates/acquisition-client`.
- `a_window_from_before_an_update_replaces_nothing`
  (`crates/acquisition-desktop/tests/`): the program staged beside an
  `acqd` as `daemon_observe.rs` stages `acq`, the `acqd` swapped while
  a daemon holds an open job; `POST /update` answers the sentence, and
  the daemon has the same pid and the job is still open.
- Desktop tests, no browser: Update in a logged-in mock world answers
  `open` and its job, and `GET /update` comes to the end the verbs'
  golden shape has; with no policy, with no league and with no session
  each is refused in words that name no id (C116);
  `stop_refuses_a_refresh_of_another_account` (two accounts, the
  other's job still open after);
  `stop_of_a_refresh_that_just_ended_answers_its_end`; a program never
  clicked answers `{}` to `GET /update`, and no daemon appears
  (`no_daemon_appeared`).
- A browser-driven check in `tests/window.rs` (C187): after a click on
  Update the lines the page draws are those of `GET /update`'s
  document, compared as the list's checks compare with `POST /ask`; the
  button is Stop exactly while the document says `open`; a reload draws
  the same lines.
- `each_served_script_owns_one_thing` passes with `update.js` listed.
- C232 and C233 name their tests, and `python3 -I tools/bothy.py check`
  passes.
- The commit that adds decision 16's test carries its printed table,
  from `cargo test --release -p acquisition-verbs --test main <its name> -- --ignored --nocapture`
  after `cargo build --workspace --release`.
- Where a median passed 100 ms, the report's first line says so, for
  the close to file the owner's question.
- `tools/gate.sh` exits 0 on the last tree.

## Not in scope

- The list redrawing as tabs land, the store's mark and the idle poll:
  #579. A refresh started elsewhere, several refreshes in the line, and
  children's counts on `job_status` and `acq status`: #580. Sign in:
  #581. The pages' retirement: #582. The policy page: #302.
- Any request or answer on the wire, and any crate edge. Stop and say
  so if one is needed.
- A meter drawn from the tally, a dismiss, a timer that updates, a
  second round by itself: the design sends one round a click.
- A tab said by its name in a report's rows (#182, fault 5's other
  half): the rows are the terminal's; file it.
- `acq`'s own door and the client crate: a `human` door replaces as it
  does today.
- `acq web`'s own closure words and pages (C191).
- The seat and the owner's sitting: the close's.

## Rules

`TEMPLATE.md`, and:
- One heavy job at a time on this machine: `free -g` before each.
- Do not push, write no close commit, and do not touch
  `roadmap/README.md`.

## Report

`TEMPLATE.md`.
