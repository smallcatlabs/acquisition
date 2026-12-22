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
3. **It ends as the daemon says**: success, refusal, its deadline, or
   the daemon gone. There is no giving up: the wire has no cancel, so
   the words could only warn that the page still works. While it is
   pending the button is disabled and the link stands to be opened
   again; a click that reaches the program starts nothing.
4. **One answer shape, one timer.** `POST /login` and the reading answer
   the shape the update routes answer, with `login` and the account's
   name in it. So the reading is `GET /update`, which departs from the
   design's section 2.7 and its `GET /login`: a second timer would need
   its own copy of the rules on late and lost answers, which took #578
   and #579 their reviews to settle.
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
8. **With no account** the page draws Sign in alone: an ask is
   answered with no content (204), which is no failure on the page; a
   reading says there is no account, in the verbs' words, and no basis;
   the login's end brings both, so the list is asked for by the rule
   that already asks. A `--league` is kept in the address. Several
   accounts with none named open so too, the words naming them (#612,
   the owner's ruling, C202). An account named that the store does not
   hold, an empty store's included, and a name two accounts have, are
   refused at the start.
9. **A window's account is set once**, at its launch or by the first
   login that succeeds in a window that opened with none, and never
   changes. The list and the bar read it from one value, set in one step
   by work no dropped request cuts short. The bar says whose items the
   window shows. A login in a window that shows an account says who
   signed in and changes nothing, with one fixed clause where the two
   ids are known and differ.
10. **How to sign in is a value each surface spells** (C143, reworded
    before the code). The verbs' ways on carry it typed. The daemon's
    refusals are text that names the terminal's command: where a surface
    has a login of its own, one function in the verbs puts its spelling
    in that command's place; every other surface shows the text whole.
11. **The daemon's words**: at the login's deadline "start the login
    again"; on the pages the browser ends at, what is known then (the
    code came, no login yet; the login was denied), naming Acquisition
    and no frontend; and where the browser gave no code, the deadline's
    "start the login again". Those strings alone; the flow and the wire
    stay.
12. **An account whose file of prices and sync policy is missing** (a
    login approved after the window closed, or a file lost: the store
    cannot tell) opens on Sign in as no account does, saying that a
    login starts them empty. Nothing is written at launch, and the
    read-only door refuses every other caller as before.

## Find first

- The deadline's words: `git grep -n 'did not complete the login' -- crates`
- Who starts or reads a login:
  `git grep -n -e AuthStart -e AuthStatus -e auth_cmd -- crates`
- Who assumes an account: `git grep -n -e 'held\.' -e no_league_held
  -e 'refresh\.shown' -- crates/acquisition-desktop/src`

## Done when

- Verbs tests over the mock (`tests/daemon.rs`): a login started,
  approved and read to its end stands in its account with both files
  made; a refused one, one past the daemon's deadline, one as another
  account and one whose daemon went each end, their words in one golden;
  `a_daemon_exits_idle_while_a_window_whose_login_was_abandoned_is_read`;
  each refusal of the daemon's that names the login command, spelled.
- `acq auth`'s tests and goldens pass unchanged but for decision 11.
- An Update refused for no session, a refresh that failed for none and a
  login denied in the browser say Sign in at the window, and the
  terminal's command at the terminal.
- Program tests: each route's answer; a window with no account opens,
  reaches no daemon before a click, and stands in the account after; a
  login as another changes no list, bar or open refresh, and Update
  after it is the window's own account's; a request cut short;
  decision 12;
  no file of the world, and no answer of a route, holds a token the mock
  issued; the opener is handed the link once, and under `--no-window`
  never.
- Browser checks: Sign in alone with no account, then the list with no
  other act; the button and the lines at each stage; rows for a lost
  Sign in and a reading lost as it waits in
  `the_bar_is_the_programs_last_answer_whichever_request_is_lost`.
- Each rule broken once and its test seen to fail.
- C13 and C233 lose `Unbuilt (#581)`, and C233 names its new test.
- README's window paragraph and `acq-desktop --help` say it.
- The build's `git show --stat` names no `Cargo.toml` dependency and
  nothing under the protocol, the client's source or, decision 11's
  strings apart, the daemon.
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

`TEMPLATE.md`; no push, no close commit, no edit of `roadmap/README.md`;
the full gate is the orchestrator's.

## Report

`TEMPLATE.md`.
