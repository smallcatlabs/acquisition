# account-id-design — An account is its id on both sides of the socket

One step builds #360 and #443, and the owner rules this design
before it (C173, a step's six moves).

## Goal

A frontend's door turns the username a person types into the
account's permanent id once, and every request, job, session,
rate-limit key, closed route and dead-login mark holds the id. A
rename at GGG then moves nothing the daemon remembers, and two
accounts sharing a name cannot be confused.

## Inputs

The owner's rulings of 2026-12-02, in his words:

- #438: "follow the id".
- #443, on "people say names, programs pass ids": "Yes, that's my
  ruling".
- An index entry with no id: "There are no users of this yet, so the
  first catch is not applicable".
- `stash@<id>` in the journal and `daemon status`: "we can accept
  that for now and make a change later if we want to see the username
  instead of the id."

Read #360, #443 and #438. CI at `7268dbf2`, by `gh run
list --branch main --workflow "Gate (Linux)" --limit 1` and the same
for Windows: runs 46891719484 and 46891719522, both `success`.

Drafts, recorded before the code in a commit whose message carries
his words (an entry takes no quote); `C<a>` and `C<b>` are the next
ids `python3 -I tools/bothy.py list` leaves free:

- **C<a> — An account is its id on the socket: every request and job names an account by its profile uuid, and the daemon matches no name.** A frontend's door resolves the username a person types to the id once (C51, the door picks). A string that is no known account's id is refused `unknown_account`, and an id with no session `not_logged_in` (C121, the account's refusals). *Why:* a name can be shared or changed, and the id cannot (C50, the stable account key). *Pinned:* nothing yet.
- **C<b> — What the daemon remembers about an account is filed under the account's id, never its name.** The limiter's state, a wait GGG asked for, a closed route (C190, a route closes itself) and a dead grant's mark (C24, a rejected grant is dead) are keyed by it, so a rename at GGG moves none of them. A send made before the account's id is known is keyed by its route alone. *Why:* state filed under a name started empty at a rename. *Pinned:* nothing yet.

`C<a>` joins `decisions/daemon.md`, `C<b>` `decisions/network.md`;
the commit amends what C51 and C121 say of a name sent to the daemon.
Also held: C201 (one facts file per account), C116 (no ruling id in
user text), invariants 1 and 2.

## Decisions

1. **The wire.** `account` on `submit`, `quote`, `auth_check` and
   `auth_logout` is an account's id, compared whole; absent means what
   it does today. A string that is no id the index holds, a
   hand-driven client's name included, is `unknown_account`. An id it
   holds with no session is `not_logged_in`, except that `auth_logout`
   clears that account's keyring entries as now. An older client fails
   the handshake: its contract revision is hashed from the protocol's
   source. In answers a job's and a quote's `account` are the id;
   `username` fields stay names.
2. **One key in the daemon.** Sessions are held by id; a refresh that
   reports a new username changes the session's `username` and the
   index alone. `keyed_route_for` builds `route@<id>` from the job's
   account as now, so the limiter, the gate, the probes and the rails'
   closures follow unchanged. The dead-grant mark's calls take the id,
   and `FactsBinding` binds it.
3. **A login's own profile fetch names no account**, no id existing
   yet: its key is `profile`, `staged_profile_token` finds its token
   by the job alone, and its landing records under the uuid its answer
   carries (`Index::facts_for`) before `complete_login`.
4. **A plan names its account by its `account_uuid`** in its quote,
   that quote's check (`check_quote_matches`), its unspent work and
   its submits. The plan's shape does not change.
5. **What an earlier build filed under a name is not read.** The
   owner rules this, and the build waits on him: it excepts one start
   from what C24 and C190 keep across a restart, so the entries'
   commit records his words. In `rails.json` the dead-grant marks and
   the closures take new field names; the old ride with the unknown
   fields, honoured by none. A job restored from `daemon.db` under no
   session's id fails at restore and says to submit it again. The
   cost, in his store alone: at most one refresh sent on a dead login,
   or one more run of invalid answers before a route closes again.
   #438's answer translates each through the index once.
6. **Refusals.** At the door a name the index no longer holds, a
   renamed account's old one among them, is `unknown_account`, listing
   the accounts by name; a name two entries match is
   `ambiguous_account`, each offered by id where the resolver's
   comparison finds their names equal; an entry with no id restores no
   session and is `not_logged_in`, its remedy a login. In the daemon
   an id with no session (a stale index) is `not_logged_in`, saying
   the id and the live accounts by name.
7. **What goes**: the re-keying in `Sessions::rename`,
   `FactsBinding::rename` and `renamed_to`, the name match and the
   refusal it alone reaches in `Sessions::matching` and
   `Sessions::no_session`, and `job_account`'s selector sent as typed.
   A test pinning one retires naming the journal or the contract test
   below (C154, the retirement rule).

## Find first

- `git grep -n 'by_account\|endpoint_key\|refresh_failed\|FactsBinding' -- crates/acquisition-daemon/src ':!*/tests/*'`:
  where the daemon keys by account.
- `git grep -n 'account_matches\|renamed_to\|fn matching\|fn no_session\|index_judged\|fn rename' -- crates ':!crates/acquisition-search'`:
  name matching and rename following.
- `git grep -n 'Request::\(Submit\|Quote\|AuthCheck\|AuthLogout\)\|job_account\|account_name' -- crates`:
  what sends `account` or a plan's name.
- `git grep -n 'job\.account\|info()\.account' -- crates ':!*/tests/*'`:
  the readers of a job's account.
- `git grep -ln '[a-z]@[A-Za-z]' -- crates`: routes filed under a
  name, among other `@`s.

## Done when

- Both entries stand in a commit before the code; the close fills
  each *Pinned:*.
- `daemon/tests/refresh.rs` holds #438's journal test, #360's
  done-when: a 429 with a wait on the league route, a refresh that
  renames, then a leagues job. The journal shows no second GET before
  the clock passes the wait, and both lines carry one key.
- A route closed before a rename is closed after it and after a
  restart. A dead-login mark is cleared by the login that brings its
  account back under a new name.
- `acquisition-client/tests/contract.rs`: each of the four requests
  naming a live session's username is `unknown_account`; by id each
  is served, and the job's `account` reads the id.
  `c144_a_logout_whose_keyring_clear_fails_says_so_on_the_wire`
  passes by id.
- `c51_a_job_names_its_account_picked_at_the_door` sends the id for
  a full name, a name with no discriminator, an id and no selector.
- Two accounts under one name, differing at most in case, are each
  offered by id; a job under each sends its own bearer under its
  own key into its own facts file.
- An apply's quote and submits carry the plan's id
  (`acquisition-cli/tests/apply_loop.rs`).
- An index replaced under a running daemon, its one name under
  another id: the job is `not_logged_in`, the journal empty.
- A `rails.json` and a queue filed under names end as decision 5 is
  ruled.
- The gate is green on the step's tree.

## Not in scope

- #373, its own step.
- A name where the journal, `daemon status` or a job's line shows
  the id: the owner's later word.
- The keyring's entry names and the index's optional `uuid`.

## Rules

`TEMPLATE.md`. The build changes the protocol and the key each send
is paced under: it takes a cold review (C175, what is reviewed) and
ends with one live refresh under the rails, the owner's to run.

## Report

`TEMPLATE.md`.
