# first-run — from Sign in to a league's items, with no terminal

## Goal
A new player signs in, clicks a league, and the window keeps it and
downloads all of it, with no terminal. The owner accepted the shape and
asked for "the simplest thing that works", with few details held in
tests or rulings. This step closes #658.

## Inputs
- #658: the shape and the owner's words.
- The ruling commit 602c7bb81: C232 (a click is a command), C168 (a page
  writes intent as the verbs do), C233 (when a window asks the daemon).
- The commands' step, found by
  `git log --grep='^Step: first-run-commands'`. Of it this step assumes:
  a keep adds one league whole at the revision it read, or answers that a
  league already named stands, or refuses and writes nothing; a refresh begun to go to the end
  advances as it is read, sends each request once, and is stopped whole
  by the job of any of its rounds; one not begun so never advances.
- `proto/first-run` is evidence of the shape and a place to read how a
  thing was done, never accepted code: what is built is the properties
  below, and each one the prototype breaks is marked. Read its verbs
  `first.rs`, the desktop's `main.rs`, `page/` and `tests/first.rs`;
  `git log proto/first-run..main -- <path>` shows what moved since.
- On `main`: `Refreshes` (`refreshes.rs`), `SignIn::read` (`login.rs`)
  and `leagues.rs`, the league list as it is read now.
- Rulings to hold: C46 (shared semantics in Rust), C35 and C52 (intent
  under compare-and-swap, no blind replace), C138 (the listener's token),
  C78 (a write returns its prior), C11 (the failure document), C38 (an
  apply is never added to), C27 (a client that goes leaves its jobs
  running), C187 (a page's script is held by a browser test), C116 (no id
  in user-facing text), C122 (pin once, at the lowest crate), C153 (a
  finding joins an existing surface), C154 (the retirement line).
- CI at the brief: for 189ec9e9d, the last push, Gate (Linux)
  51373664469 success and Gate (Windows) 51373664122 in progress;
  Breakers 51299178321 success. None is red.

## Decisions
**The look-up**
- It is three jobs, as `acq leagues` and `acq characters` submit them:
  the leagues, and the characters of pc and of poe2. The console realms
  are left out: each list is a request against the tightest limit.
- **It follows a Sign in only for the account the window stands in**,
  while the first run stands: its store holds no tab and no fetched
  character. The prototype looks up the account shown when another signs
  in. An empty account signed in before gets a button.
- **A look-up job that fails or is cancelled is said until the next
  look-up**, beside what is known and the button. The prototype forgets
  it at the next reading while another job is open.
- **A league with a character of the player's is offered, whether or not
  GGG's list names it**, with what the player has there; the other listed
  leagues are folded away. The prototype folds an unlisted one as no
  longer open, which the list does not say.

**The click on a league**
- It posts the league, its realm and the revision it was offered at. The
  first run, in the verbs, checks that it still stands and then keeps the
  league, in one call, so no route writes without the check. **A second
  click, or one after facts arrived another way, is refused**, with no
  write and no Update. The prototype's route never checks.
- **It is answered by the write's receipt, by the answer that the league
  stands as it was, or by the one refusal.** A narrower entry stays
  narrower. Update follows the first two and never a refusal.

**Update**
- **Every Update runs to the end.** No reading opens the use door, and a
  closed window starts no other round. Stop ends the whole refresh.
- **Only a refresh this window's own Update began goes on.** One found,
  or taken up again by a later daemon, is read and never advanced: it may
  be a terminal's one bounded apply. Update goes on after it.

**What is shown**
- A tab not fetched reads "not updated yet" in place of its count, and a
  league with nothing fetched says so in place of "No item matches this
  search". The window says that a download can take a while.
- The sentence that sends a player to a terminal goes (`no_league_held`,
  `Act::ShowPolicy`, their test), a plain one in its place.

**No change to the protocol crate.** If one proves needed, stop: it is
the owner's to answer.

## Find first
- `git grep -n 'no_league_held\|ShowPolicy' -- crates`: what goes.
- `git grep -n 'in_world' -- crates tools .claude`: `tools/docs-check.sh`
  may know the skill's word only from a test helper that goes.
- `git grep -nE 'one round a|refresh --apply|Update again' -- README.md crates/acquisition-desktop crates/acquisition-verbs/src/refresh.rs`:
  the texts of one round a click.
- `git grep -nE 'read-only|writes no intent|nothing else to the store' -- AGENTS.md crates/acquisition-desktop/Cargo.toml crates/acquisition-desktop/src`:
  what is said of the window's rights.
- `python3 -I tools/bothy.py show C232`, and `C168`, `C233`: where each
  is named.

## Done when
- One browser test takes a new mock account from Sign in, by one click on
  a league, to all of its items in the window. It asserts that the stored
  policy names the league with every tab and every character, that a
  known mock item of a tab and one of a character are on the page in that
  league, and that `acq refresh --plan` has nothing to send.
- Verbs tests hold: a click once the first run is over, by a click or by
  facts that arrived, writes nothing; a click on a league already named
  leaves its narrower entry; a look-up job cancelled while others wait is
  still said at a later reading.
- A desktop test holds that a refused click starts no Update.
- `a_window_never_clicked_reaches_no_daemon` also covers an empty account
  that signed in before.
- C232, C168 and C233 say what is built: "unbuilt" gone, each *Pinned:*
  naming its tests.
- The window's rights are described as built, the one policy write among
  them: `AGENTS.md`'s workspace table, the desktop crate's manifest and
  module doc. So is the README's "The window".
- The message has a `retired X; held by Y` line for each test, act or
  sentence that went.
- `git diff 602c7bb81 -- crates/acquisition-protocol` is empty.
- The gate is green on the step's tree.

## Not in scope
- Going on with a refresh found or resumed, without a new click.
- A choice of kinds (#635), a page for the policy (#302), a guide.
- A refusal at the window's start, and the words of Sign in (#654).
- The seat, a blind agent as a new player: the ordering session runs it
  after the build, before the close.
- Tests of the prototype's wording: the owner expects it to change.

## Rules
`TEMPLATE.md`.

## Report
`TEMPLATE.md`, and what of the prototype was not taken, with the reason.
