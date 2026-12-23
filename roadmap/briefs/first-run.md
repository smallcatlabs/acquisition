# first-run — from Sign in to a league's items, with no terminal

## Goal
A new player signs in, clicks a league, and the window keeps it and
downloads all of it. Each click is an `acq` command first. The owner
accepted the shape and asked for "the simplest thing that works", with
few details held in tests or rulings.

## Inputs
- #658: the shape and the owner's words.
- The ruling commit 602c7bb81: C232 (a click is a command), C168 (a page
  writes intent as the verbs do), C233 (when a window asks the daemon).
- `proto/first-run`, a source to take from, never to merge: it predates
  #366, #588, #639, #641, #644. `git diff main...proto/first-run --
  <path>` shows its change, `git log proto/first-run..main -- <path>`
  what moved since. Take from it:
  - verbs `first.rs`: `keep_league`, `FirstRun`;
  - verbs `refresh.rs`: `Sent`, `apply_next`, `Round::next`, `is_of`;
  - CLI `plan_cmd.rs`: `apply_round`, `refresh_to_end`;
  - desktop `main.rs`, `page/`, `tests/first.rs`: the routes, the page
    and the browser test.
- On `main`: `Account::set_policy` (`frontend.rs`), the one policy
  writer; `Round::reading`, `absent` and `ended` (`refresh.rs`) and
  `Refreshes::look` (`refreshes.rs`), a daemon gone under a refresh;
  `onward.rs` and `receipt.rs`, where offers are made; `leagues.rs`, the
  league list as read now; `SignIn::read` (`login.rs`).
- Rulings to hold: C46 (shared semantics in Rust), C35 and C52 (the
  policy's one writer, no blind replace), C36 (a write replaces a realm
  whole), C38 and C111 (an apply sends a subset of its plan, each
  request once), C44 (a policy edited since refuses the plan), C238 (a
  next step has one home, and an offer runs as printed), C149 (one JSON
  object an answer), C116 (no id in user-facing text), C122 (pin once, at
  the lowest crate), C153 (a finding joins an existing surface), C154
  (the retirement line).
- CI at the brief, for 189ec9e9d: Gate (Linux) 51373664469 success, Gate
  (Windows) 51373664122 in progress; Breakers 51299178321 success.

## Decisions
**The commands**
- **`acq policy keep --realm R --league L [--if-revision N]`** adds one
  league through `set_policy`, at the revision it read; the realm's other
  leagues are written back as they stand. Both places are required: a
  league being added is held nowhere to be settled from.
- **It keeps everything**: every tab where `Family::Stashes.accepts` the
  realm, every character, fetched again past one day. A league already
  named stands as it is, no write, and the answer says so: an entry
  narrower than all is somebody's choice.
- **A keep refused for its revision offers the keep again, never a
  `policy set`.** `set_policy` offers its own value over the new
  revision, and a keep's value is the realm as read before, so that offer
  would drop a league written meanwhile. Over a policy this build cannot
  read, a keep writes nothing and offers no whole write.
- **`acq refresh --apply --to-end`** plans again as each apply lands and
  sends each request once in its run, so it ends however short the
  policy's age is. It stops where a plan holds nothing unsent, or at the
  first apply that submits nothing (another job holds its requests) or
  does not succeed. It refuses a plan file, a selection and
  `--max-requests`. `--json` is one object, each apply's document in
  `rounds`; only the last offers what is left; the exit is the last's.
- **What is sent and what is left is one rule in the verbs**, called by
  the CLI, which waits, and by the window's `Round`, which is read.
- **The MCP gets neither.** `set_sync_policy` calls the same writer and
  names the revision; the MCP has no bare apply, only `refresh_plan` then
  `apply_plan`, whose review between rounds `--to-end` would remove.

**The window**
- **The look-up is three jobs**, as `acq leagues` and `acq characters`
  submit them: the leagues, and the characters of pc and of poe2. The
  console realms are left out: each list is a request against the
  tightest limit.
- **It follows a Sign in only for the account the window stands in**,
  while its store holds no tab and no fetched character. A login as
  another account looks nothing up. An empty account signed in before
  gets a button. After a failed job, what is known is offered beside the
  failure and the button.
- **A league with a character of the player's is offered, whether or not
  GGG's list names it**; the other listed leagues are folded away. The
  prototype folded an unlisted one as no longer open, which the list does
  not say. No other claim is made of it.
- **The click** posts the league, its realm and the revision it was
  offered at, and is taken only while the first run stands. The answer
  carries the write's receipt or the one refusal; then Update runs.
- **Every Update runs to the end.** The reading that finds a round's
  success submits the next on the connection it read on, so no reading
  opens the use door, and a closed window starts no other round. Stop,
  by any round's job, ends the whole refresh. A daemon gone under it ends
  it as today, and Update goes on with it.
- **A tab not fetched reads "not updated yet"** in place of its count,
  and a league with nothing fetched says so in place of "No item matches
  this search". The window says that a download can take a while.
- **The sentence that sends a player to a terminal goes**
  (`no_league_held`, `Act::ShowPolicy`, their test), a plain one in its
  place.
- **No change to the protocol crate.** If one proves needed, stop: it is
  the owner's to answer.

## Find first
- `git grep -n 'no_league_held\|ShowPolicy' -- crates`: what goes.
- `git grep -n 'in_world' -- crates tools .claude`: `tools/docs-check.sh`
  may know the skill's word only from a test helper that goes.
- `git grep -n 'Way::PolicySet' -- crates`: each place a new offer needs
  an arm.
- `git grep -n 'one round\|\.round(' -- crates README.md`: callers and
  texts of one round a click.
- `grep -n 'SPELLED' crates/acquisition-cli/tests/offered.rs`: the class
  each command spelled by hand needs.
- `python3 -I tools/bothy.py show C232`, and `C168`, `C233`: where each
  is named.

## Done when
- One browser test takes a new mock account from Sign in, by one click on
  a league, to all of that league's items in the window, with no
  terminal. "All" is that `acq refresh --plan` then has nothing to send.
- Verbs tests hold: a keep leaves the realm's other leagues and a league
  already named as they stood, and keeps no tabs in poe2; a keep refused
  for its revision offers one that runs and loses nothing; a refresh to
  the end under a `max_age_seconds` of 0 ends. The CLI's tests hold only
  parsing, the JSON's shape and the exit.
- `a_window_never_clicked_reaches_no_daemon` also covers an empty account
  that signed in before.
- C232, C168 and C233 say what is built: "unbuilt" gone, each *Pinned:*
  naming its tests.
- `CLI-REFERENCE.md` is regenerated. The README has a tour line for each
  command, and "The window" says what is built. So do the module docs of
  the files changed.
- The message has a `retired X; held by Y` line for each test, act or
  sentence that went.
- `git diff 602c7bb81 -- crates/acquisition-protocol` is empty.
- The gate is green on the step's tree.

## Not in scope
- A choice of kinds (#635), a page for the policy (#302), a guide.
- A refusal at the window's start, and the words of Sign in (#654).
- The seat, a blind agent as a new player: the ordering session runs it
  after the build.
- Tests of the prototype's wording: the owner expects it to change.

## Rules
`TEMPLATE.md`. The two commands are a commit of their own, before the
window's.

## Report
`TEMPLATE.md`, and what of the prototype was not taken, with the reason.
