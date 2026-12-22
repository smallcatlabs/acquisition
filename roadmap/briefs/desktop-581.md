# desktop-581 — Sign in from the desktop window

Issue #581, step 4 of `roadmap/briefs/desktop-refresh.md` (section 2.7;
2.6 and 3 bound it), decision 6 of `desktop-refresh-decisions.md`, taken
as #611. Planner and builder: Opus.

## Goal

A person with no terminal signs in from the window. A click on Sign in
opens GGG's page in their own browser, as `acq auth` does; the window
says it waits on the browser, then stands in the account signed in. With
no account on disk the window opens on Sign in where it refused.

## Inputs

- C13 (who logs in), C233 (when the window asks the daemon), both
  reworded before this brief; C232 (a click is a typed command), C10 (an
  observer starts no daemon), C27 (a client that goes leaves its jobs).
- C46, C208 and C12 (semantics in Rust, the window's edges, two
  surfaces); C143 and C116 (a shared text names no frontend's command
  and no id); C122 and C153 (pinned once, one golden a wording); C187 (a
  script's rule has a browser check); C124 (a reader makes no file).
- Invariants 1 and 5. No answer on the wire carries a token:
  `Response::Auth` in `crates/acquisition-protocol/src/protocol.rs`.
- The rule of #579: the page shows the program's last answer and
  remembers nothing. The table of lost requests in
  `crates/acquisition-desktop/tests/window.rs`.
- CI at 171c71801: Gate (Linux) 51009160377 and Breakers 51009161688
  queued, Gate (Windows) 51009160391 in progress.

## Decisions

1. **One flow, `login` in the verbs**: start (the link), one reading of
   how it stands, the account opened once by the writing door (#480), and
   the sentences. `acq auth` loops over it on its one connection; its
   words and goldens stay. The opener stays the frontend's: the verbs
   link no listener.
2. **The window's login stands beside `Refreshes`, in the verbs**: none,
   pending, or ended with its words. A click connects; each reading of a
   pending one observes; no other reading contacts a daemon for it. A
   daemon gone while it is pending ends it, and none is started.
3. **It ends** as the daemon says, or by the person's giving up: while
   it is pending the button reads Stop waiting (`POST /login/stop`,
   contacting nothing). The wire has no cancel, so the words say the
   page already open still works until the daemon's deadline.
4. **One answer shape, one timer.** `POST /login`, `POST /login/stop` and
   the reading answer the shape the update routes answer, with `login`
   and the account's name in it; `again` is the soonest of either. So
   the reading is `GET /update`, and the design's `GET /login` is not
   built: a second timer would need its own copy of the rules on late
   and lost answers, which took #578 and #579 their reviews to settle.
5. **Sign in is always in the bar.** Whether a session lives is the
   daemon's to know, and C233 forbids asking; a list of the refusals
   that offer it would miss a login that died under a refresh. The
   window's spelling of a login act becomes the button's name.
6. **The link is shown while pending**, as text, since an opener that
   started may have opened nothing. It is a page's address, holding a
   challenge and no secret, and is dropped as the login ends.
7. **`--no-window` opens nothing**, Sign in's page included: the link is
   the way. Every test but the opener's runs so, and no test can open a
   browser by omission. The opener's test runs the program with a
   stand-in `--browser` and a `PATH` holding only stand-ins (unix).
8. **With no account** the page draws Sign in alone: an ask is refused
   in the verbs' words, a reading says no account and a null basis, and
   the login's end brings both, so the list is asked for by the rule
   that already asks. A `--league` is kept in the address. An account
   named that the store does not hold, and several with none named, are
   refused at the start as today.

**Open: the design does not settle these, and a player would notice.**
The build waits on them.

9. **A login as another account than the window's.** Recommended: the
   window stands in it. The address names no account, so the league and
   the searches stay and the list is the new account's; the pick goes
   with its item. The bar lets go of the old account's refreshes, which
   run on (C27), and the line says who is logged in. The other answer
   keeps the window where it is and says the login was another's.
10. **The next launch, with two accounts on disk**, is refused at a
    terminal for want of `--account`, whichever answer 9 has: a person
    with no terminal is shut out by a second login. Recommended: this
    step leaves it, says it at the close, and files it; a chooser is the
    account switcher the design declines, and a remembered account is
    declined in `decisions/frontends.md`.
11. **The deadline's words are the daemon's** and end "run `acq auth`
    again", which a window's reader cannot do. The verbs are handed text
    with no kind, so only the daemon can fix it. Recommended: its words
    become "start the login again", one string, no change to the flow or
    the wire, and the tests that pin them follow. Else the window
    shows them as they are.

## Find first

- The deadline's words: `git grep -n 'did not complete the login' -- crates`
- Who starts or reads a login:
  `git grep -n -e AuthStart -e AuthStatus -e auth_cmd -- crates`
- The login's sentences and their pins: `git grep -n -e 'logged in as'
  -e 'login failed' -e 'did not complete' -- crates`
- Who assumes an account: `git grep -n -e 'held\.' -e no_league_held
  -e 'refresh\.shown' -- crates/acquisition-desktop/src`
- The words made untrue: `git grep -n -i -e 'does not log in' -e
  'writes nothing' -e 'at no other time' -e '#581' -- README.md crates
  decisions`

## Done when

- Verbs tests over the mock (`tests/daemon.rs`): a login started,
  approved and read to its end stands in its account with both files
  made; a refused one, one past the daemon's deadline, one given up and
  one whose daemon went each end, with their words in one golden;
  `a_daemon_exits_idle_while_a_window_whose_login_was_abandoned_is_read`,
  for a deadline met and for a login given up.
- `acq auth`'s tests and goldens pass unchanged but for decision 11.
- Program tests: each route's answer; a window with no account opens,
  reaches no daemon before a click, and stands in the account after; a
  login as the window's own account changes nothing drawn; decision 9;
  no file of the world, and no answer of a route, holds a token the mock
  issued; the opener is handed the link once, and under `--no-window`
  never.
- Browser checks: Sign in alone with no account, then the list with no
  other act; the button and the lines at each stage; rows for a lost
  Sign in and a lost Stop waiting in
  `the_bar_is_the_programs_last_answer_whichever_request_is_lost`.
- Each rule broken once and its test seen to fail.
- C13 and C233 lose `Unbuilt (#581)`, and C233 names its new test.
- README's window paragraph and `acq-desktop --help` say it.
- The build's `git show --stat` names no `Cargo.toml` dependency and
  nothing under the protocol, the client's source or, decision 11's one
  string apart, the daemon.
- `tools/gate.sh` exits 0 on the last tree.

## Not in scope

- A logout, an account switcher, anything that stops a daemon.
- The policy editor (#302): after a first login the window still names
  `acq policy` as the first step.
- Telling this login from one started at a terminal meanwhile: the
  daemon has one login at a time and its status names no starter, as
  `acq auth` meets today.
- The seat, the review and the close.

## Rules

`TEMPLATE.md`, and: work in the step's own worktree; no push, no close
commit, no edit of `roadmap/README.md`; `free -g` before a heavy job;
the full gate is the orchestrator's.

## Report

`TEMPLATE.md`.
