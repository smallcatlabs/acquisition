# window-refused — a window that cannot open says why, in the window

## Goal
A person who starts `acq-desktop` from an icon and whose account does not
open reads why in the window, and in the case most likely met, an older
release's daemon still running after an update, gets to their items with
one click and no terminal. Today the program says it on stderr and ends,
and they see nothing (#654). It holds the next release.

## Inputs
- Issue #654. Its two waits are met: #658 is closed, and the owner's own
  account is not needed.
- Rulings: C242 (a window whose account does not open says why), entered
  in this brief's commit, its pins to be named by the build; C202 (the
  desktop window); C233 (a click opens the use door, which
  replaces another build's daemon); C193 (the facts door refuses to
  migrate under a holder not known to be this build's daemon); C232 (a
  click is a typed command); C143 (a text names its frontend's own way);
  C116 (no id in user-facing text); C153 (one golden per wording).
- `crates/acquisition-verbs/src/login.rs`: `Frontend::window_opens`,
  `Opens`, `NoAccount` and its `words`, `WindowAccount::of`.
- `crates/acquisition-verbs/src/facts_door.rs`, module doc: under this
  build's own daemon a migration goes on. So after the use door
  (`Frontend::connect`) has replaced the older daemon, `window_opens`
  succeeds.
- `crates/acquisition-desktop/src/main.rs`: `run`, `Spelled`, `Bar`,
  `answered`, `read` (how a login's success stands a window in its
  account), `login`. `src/page/update.js`: `draw`, `clickable`, the click
  handlers.
- CI at the last push, ee25cc3bc: Linux 52230160107 and Windows
  52230160245 in progress at this commit, watched by the orchestrating
  session; Breakers 52192838293 success at ed6aa6c66.

## Decisions
1. **A refused account is one more reason no account stands.**
   `NoAccount` gains a variant holding the `Fault`, and `window_opens`
   answers `OnSignIn` with it where it now returns `Err` for an account:
   one named that the store does not hold or holds twice, one with no id,
   facts or prices that do not open, a store held. The page already draws
   `nobody` with no account, so no second screen is made. What is no
   account's refusal (an index that does not load, say) is taken the same
   way if it reaches `window_opens`; sort by where it arises, not by a
   list of kinds.
2. **One button, Try again**, shown while such a refusal stands and
   hidden otherwise. Its click is a POST of its own under the token. It
   runs the start again, `window_opens` with the same `--account`; where
   that answers `Fault::Held`, `Frontend::connect`, whose client is
   dropped at once, and `window_opens` once more. It reads the store at
   each click and never the refusal shown, which may be a door's that
   failed a moment ago. Success stands the window as
   a login's success does, by the same code. Failure replaces the reason
   shown, a door's failure included: where a command and no daemon holds
   the store, the new daemon cannot start, nothing is ended, and the words
   say so. No other refusal contacts a daemon. This rules out ending a
   daemon at the start with no click (C233), and a loop that waits.
3. **Sign in stays beside it.** It is the way on for an account the store
   does not hold or that has no id, and changes nothing else.
4. **The words name the window's way.** In the window a held store's way
   on is Try again, never `acq daemon stop`; a text names the button only
   where it is on the page. Keep what the fault says of its holder: a
   daemon or a command, not known which. A player reads this, so the way
   on says in plain words that an older Acquisition may still be running
   in the background and that the click replaces it.
5. **The terminal is told too.** The same reason is printed on stderr as
   the window opens, so a start from a terminal, or `--no-window`, still
   hears it; the program then runs on, where it ended with status 1.
6. **Flags stay refusals on the terminal**: `--browser` that is no file,
   `--league` with no such realm. Only a terminal gives them. A `--league`
   beside a refused account goes on as it does with no account.
7. Migration and the door may take seconds: the click runs off the async
   threads as `ask` does, and the page's buttons wait on its answer as on
   any click's. A second click while one runs waits for the bar's lock and
   does nothing to a window that already stands.

## Find first
- `git grep -n "window_opens\|NoAccount::" -- crates`: every caller and
  test of what changes.
- `git grep -nE "FreeStore|Fault::Held|Spelled::Start" -- crates`: the
  words' makers, and whether `Start` still has a use.
- `git grep -nE "another build|other_build|contract.*ffff" -- crates/acquisition-verbs/tests crates/acquisition-client/tests`:
  how a test runs a daemon of another build.
- `git grep -n "status().code\|exit.*1\|FAILURE" -- crates/acquisition-desktop/tests`:
  tests that hold a refused start's exit.

## Done when
- A test in the verbs runs a daemon of another build over a store in the
  older format: `window_opens` answers the held refusal with that daemon
  untouched, and the try-again verb replaces it and opens the account,
  the file migrated.
- A test holds the store by a lock and no daemon: the try-again click ends
  nothing, leaves the facts and the prices as they were (the daemon that
  could not start may log that), says the refusal, and opens once the lock is
  let go.
- A click whose door failed (a daemon that does not answer) shows that,
  and the next click, the daemon answering, replaces it and opens.
- One row each for a facts file a newer build wrote, a file of prices that
  does not open, and an account not held: the window opens and says it,
  and no daemon is contacted, before or after a click.
- A browser test: the refusal and the button are on the page and fit a
  700 by 600 window, the click opens the account, and the button is then
  gone. The words are held by one golden.
- The README's window section says what a person sees after an update.
- Module docs and `tools/arch-check.sh` agree with the new route;
  `tools/gate.sh` exits 0.

## Not in scope
- A refusal before any page can be served (no loopback port, a named
  browser that does not start): no page exists to say it on. No browser
  found already opens the system's own.
- The protocol, the daemon, and what `acq` or the MCP says.
- Telling a daemon from a command in the lock's words (C193).

## Rules
`TEMPLATE.md`. Mock worlds only.

## Report
`TEMPLATE.md`. Add the refusal's words as a player reads them in the
older daemon's case, and a screenshot's path of that page.
