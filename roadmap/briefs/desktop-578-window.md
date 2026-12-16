# desktop-578-window — The desktop window's Update, its line, Stop and the refresh's end

Issue #578, the last of its four briefs, after `desktop-578-round` and
`desktop-578-door`. Builder: Opus. Its close closes #578.

## Goal

A person at the desktop window clicks Update, and the league on screen
is brought up to date under their sync policy, as `acq refresh --apply`
does. A line under the window's header says how far it is in the
terminal's sentence, and the button is Stop while it runs. At its end
the window says what the job fetched, skipped or failed and why, then
what changed in the account since the click and what is left. A window
left open across an update of Acquisition says to close it and open it
again. A window that is not refreshing asks the daemon nothing, so it
never keeps one from its idle exit.

## Inputs

- C232 (a click is a command typed at the terminal, one round a click;
  nothing is sent without one) and C233 (a click opens `acq`'s use
  door; a window from before an update opens none; no connection is
  held). Each loses `Unbuilt (#578)` and names its tests in the commit
  that holds them.
- C46 and C12 (the program is an adapter over the verbs and the store's
  read API), C16 and C202 (the page draws and decides nothing), C138 and
  C207 (routes under the listener's one guard; a mutation is a POST),
  C208 (the window's rules link no verbs), C116 (no id in user-facing
  text), C122 (pinned once, at the lowest crate), C153 (a finding joins
  a surface that exists), C187 (a script's rule is held by a
  browser-driven check), C3 (the daemon exits an hour after its last
  connection), C27 (closing the window stops nothing), C185 (a
  measurement runs alone).
- `refresh::Round`, its document and `Frontend::window`, as the two
  briefs before this one left them.
- `roadmap/briefs/desktop-refresh.md`, sections 2.1 to 2.4 and 2.6.
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

## Decisions

1. **Three routes under the token**, each one call of the round's.
   - `POST /update`, body `{"address"}` as an ask's. The league is
     `State::read(address).league()`; with none it is refused: "Update
     refreshes the league the window stands in: choose a league first".
     With a round open it starts nothing and answers that round: one
     refresh a window, as one command a terminal. Else `Account::round`.
     It answers as submitted, with no reading.
   - `GET /update`: one `Round::read`, then the document.
   - `POST /update/stop`, body `{"job_id"}`: refused, nothing
     cancelled, unless it names the open round's job ("this window is
     not refreshing as job N: nothing was stopped"), so no page stops a
     job the window did not start. Else `Round::stop`.
   Each answers the round's document, `{}` before any click. A refusal
   is `{"kind","words"}` with a failing status, as `/ask`'s, its words
   `fault_words` with the program's `Spelled`. The round stands behind
   a `tokio::sync::Mutex` of its own, never the lock an ask takes.
2. **No mark, no idle poll and no fourth route yet.** The design's
   store's mark has no reader until #579 redraws the list, and without
   it a page has nothing to ask while no round is open, so it asks
   nothing. `POST /update/dismiss` is left out: the issue names three
   routes, and an ended round's lines stand until the next Update.
3. **The page**: one more script, `update.js`, owning the refresh's
   lines, its one button (Update, or Stop while `open`) and the one
   timer the page holds. It draws by `textContent` and sends through
   the asker, which alone names `fetch(`. It reads `GET /update` once
   as it starts, so a reload shows the round the program holds. It
   decides nothing: the lines in the document's order, the button by
   `open`, the next read by `again`.
4. **The program is `Frontend::window("desktop")`**, kept with its
   `Account` beside the round. Its `Spelled` answers `Way::RefreshPlan`
   and `Way::RefreshApply` with its button's name, `Update`. The module
   doc, `Cargo.toml`'s comment, `--help`'s first sentence and the
   README's paragraph say what is now true: only a click reaches a
   daemon.
5. **One reading's cost is read at the close.** An ignored test in
   `crates/acquisition-verbs/tests/daemon.rs`, printed and run by hand
   as `generated_completion.rs`'s measurement is, over the mock: a
   parent of 1,000 children, one of 3,000, and a parent of one child
   under 5,000 newer jobs, each submitted as
   `audits/simpler-daemon-2026-12/memory-run.py` submits its applies.
   For each, twenty readings as `Round::read` makes one, a connection
   each: the median and the largest in milliseconds, and the bytes of
   the parent's status and of the list's rows read, as JSON. Whatever
   it reads, this step builds nothing more. Where a median passes
   100 ms, the close files the owner's question as an issue (C179, what
   reaches him) and says so.

## Find first

Each lists candidates; the report says which are in scope.

- The page's one sender, and what the harness sets that a click must
  not meet:
  `git grep -n -e 'fetch(' -e ASKER -e ACQ_NO_SPAWN -- crates/acquisition-desktop`
- A logged-in mock world, a daemon and a staged copy, as tests have
  them:
  `git grep -n -e 'fn login' -e 'fn start_daemon' -e 'fn stage' -e stop_on_drop -e no_daemon_appeared -- crates/acquisition-client/tests/harness crates/acquisition-cli/tests crates/acquisition-desktop/tests`
- The texts to make true:
  `git grep -n -i -e 'connects to no daemon' -e 'sending nothing' -e 'Unbuilt (#578)' -- crates/acquisition-desktop decisions AGENTS.md README.md`

## Done when

- `a_window_from_before_an_update_replaces_nothing`
  (`crates/acquisition-desktop/tests/`): the program staged beside an
  `acqd` as `daemon_observe.rs` stages `acq`, the `acqd` swapped while
  a daemon holds an open job; `POST /update` answers C233's sentence,
  and the daemon has the same pid and the job is still open.
- Desktop tests, no browser: Update in a logged-in mock world answers
  `open` and its job, and `GET /update` comes to the end the round's
  golden has; with no policy, with no league and with no session each
  is refused in words that name no id;
  `stop_refuses_a_refresh_of_another_account` (two accounts, the
  other's job still open after);
  `stop_of_a_refresh_that_just_ended_answers_its_end`; a program never
  clicked answers `{}` to `GET /update`, and no daemon appears.
- A browser-driven check in `tests/window.rs`: after a click on Update
  the lines the page draws are those of `GET /update`'s document,
  compared as the list's checks compare with `POST /ask`; the button is
  Stop exactly while the document says `open`; a reload draws the same
  lines.
- `each_served_script_owns_one_thing` passes with `update.js` listed.
- C232 and C233 name their tests, and `python3 -I tools/bothy.py check`
  passes.
- The commit that adds decision 5's test carries its printed table,
  from `cargo test --release -p acquisition-verbs --test main <its name> -- --ignored --nocapture`
  after `cargo build --workspace --release`, alone on the machine; a
  median over 100 ms is the report's first line.
- `git show --stat` names no file under `crates/acquisition-protocol`,
  `-daemon`, `-client` or `-window`.
- `tools/gate.sh` exits 0 on the last tree.

## Not in scope

- The list redrawing, the mark and the idle poll: #579. A refresh
  started elsewhere, and several in the line: #580. Sign in: #581. The
  pages: #582. The policy page: #302.
- The texts, the round and the door's check: the briefs before this.
- Any request or answer on the wire, and any crate edge. Stop and say
  so if one is needed.
- A meter drawn from the tally, a timer that updates.
- The seat and the owner's sitting: the close's.

## Rules

`TEMPLATE.md`, and:
- One heavy job at a time on this machine: `free -g` before each.
- Do not push, write no close commit, and do not touch
  `roadmap/README.md`.

## Report

`TEMPLATE.md`.
