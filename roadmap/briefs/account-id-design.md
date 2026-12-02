# account-id-design — An account is its id on both sides of the socket

A design for one step building #360 and #443. The owner rules it
before a build (C173, a step's six moves).

## Goal

A frontend's door turns the username a person types into the
account's permanent id once, and from there every request, job,
session, rate-limit key, closed route and dead-login mark holds the
id. A rename at GGG then moves nothing the daemon remembers, and two
accounts sharing a name cannot be confused past the door.

## Inputs

The owner's rulings of 2026-12-02, in his words:

- #438: "follow the id".
- #443, asked whether "people say names, programs pass ids" is his
  ruling, so that `acq` sends the account's id: "Yes, that's my ruling".
- On an index entry with no id: "There are no users of this yet, so
  the first catch is not applicable".
- On `stash@<id>` in the journal and `daemon status`: "we can accept
  that for now and make a change later if we want to see the username
  instead of the id."

Read #360, #443 and #438's option 1.

CI at `7268dbf2`, by `gh run list --branch main --workflow "Gate
(Linux)" --limit 1` and the same for Windows: runs 46891719484 and
46891719522, both `success`.

Drafts, recorded before the code in a commit whose message carries
the owner's words, since an entry takes no quote. `C<a>` and `C<b>`
are the next two ids free (`python3 -I tools/bothy.py list`):

- **C<a> — An account is its id on the socket: every request and job names an account by its profile uuid, and the daemon matches no name.** A frontend's door resolves the username a person types to the id once (C51, the door picks). A string that is no known account's id is refused `unknown_account`, and an id with no session `not_logged_in` (C121, the account's refusals). *Why:* a name can be shared or changed and the id cannot (C50, the stable account key), so a name on the wire lost what the door had resolved. *Pinned:* nothing yet.
- **C<b> — What the daemon remembers about an account is filed under the account's id, never its name.** The limiter's state, a wait GGG asked for, a closed route (C190, a route closes itself) and a dead grant's mark (C24, a rejected grant is dead) are keyed by it, so a rename at GGG moves none of them. A send made before the account's id is known is keyed by its route alone. *Why:* state filed under a name started empty at a rename, and each memory had to be taught to follow one. *Pinned:* nothing yet.

`C<a>` joins `decisions/daemon.md`, `C<b>` `decisions/network.md`;
the commit amends what C51 and C121 say of a name sent to the daemon.
Held with the rulings the drafts name: C85 (versioned requests), C10
(a mismatched daemon is replaced), C201 (one facts file per account),
C116 (no ruling id in user text), invariants 1 and 2.

## Decisions

1. **The wire.** `account` on `submit`, `quote`, `auth_check` and
   `auth_logout` is an account's id, compared whole; absent means what
   it does today. A string that is no id the index holds, a name from
   a hand-driven client included, is `unknown_account`; an id it holds
   with no session is `not_logged_in`. An older client reaches none of
   this: its contract revision, hashed from the protocol's source,
   fails the handshake. In answers a job's and a quote's `account` are
   the id; `username` fields stay names.
2. **One key in the daemon.** Sessions are held by id, and a refresh
   that reports a new username changes that session's `username` and
   the index alone. `keyed_route_for` builds `route@<id>` from
   the job's account as now, so the limiter, the gate, the probes and
   the rails' closures follow unchanged. The dead-grant mark's calls
   take the id, and `FactsBinding` binds it. An index entry with no id
   restores no session.
3. **A login's own profile fetch names no account**, being sent
   before the id is known: its key is `profile`, and
   `staged_profile_token` finds its token by the job alone.
4. **What an earlier build filed under a name is not read** (the
   owner's to confirm). In `rails.json` the two per-account maps take
   new field names, so the old ride with the unknown fields, honoured
   by none, as the first `refresh_failed` does (`RailsState`'s doc).
   A job restored from `daemon.db` whose account is no session's id
   fails at restore, sends nothing and says to submit it again. The
   cost, in the owner's store alone, is at most one refresh sent on a
   dead login or one more run of invalid answers before a route closes
   again. #438's answer translates each through the index once, code
   for one start of one store.
5. **Refusals.** At the door: a name the index does not hold, a
   renamed account's old name among them unless its entry still holds
   it, is `unknown_account`, listing the accounts by name; a name two
   entries match is `ambiguous_account`, each offered by id wherever
   the resolver's own comparison finds their names equal; an entry
   with no id is `not_logged_in`, and its remedy is a login. In the
   daemon: an id with no session (a stale index) is `not_logged_in`,
   saying the id and the live accounts by name.
6. **What goes**, with no name on the socket: the re-keying in
   `Sessions::rename`, `FactsBinding::rename` and `renamed_to`, the
   name match in `Sessions::matching`, the daemon's "the account is
   now" and "names several live sessions" refusals, and
   `job_account`'s selector sent as typed. A test that pins one
   retires naming the journal test or the contract test below (C154,
   the retirement rule).

## Find first

- `git grep -n 'by_account\|endpoint_key\|refresh_failed\|FactsBinding' -- crates/acquisition-daemon/src ':!*/tests/*'`:
  where the daemon keys by account.
- `git grep -n 'account_matches\|renamed_to\|fn matching\|fn no_session\|index_judged\|fn rename' -- crates`:
  name matching and rename following; each goes or compares ids.
- `git grep -n 'Request::\(Submit\|Quote\|AuthCheck\|AuthLogout\)\|job_account' -- crates`:
  the senders of `account`, the tests' fakes among them.
- `git grep -n 'job\.account\|info()\.account' -- crates ':!*/tests/*'`:
  the readers of a job's account; one compares it with a name.
- `git grep -ln '@[A-Za-z]*#[0-9]' -- crates`: tests, fixtures and
  comments filing a route under a name.

## Done when

- Both entries stand in a commit before the code; the close fills
  each *Pinned:*.
- `daemon/tests/refresh.rs` holds #438's journal test, which is
  #360's done-when: a 429 with a wait on the league route, a refresh
  that renames, then a leagues job. The journal shows no second GET
  before the clock passes the wait, and both lines carry one key.
- A closed route and a dead-login mark made before a rename hold
  after it, and after a restart.
- `acquisition-client/tests/contract.rs`: each of the four requests
  naming a live session's username is `unknown_account`; naming its
  id it is served, and the job's `account` reads the id.
- `c51_a_job_names_its_account_picked_at_the_door` sends the id for
  a full name, a name with no discriminator, an id and no selector;
  two entries whose names differ only in case are each offered by id.
- An index replaced under a running daemon, one name under another
  id: the job is `not_logged_in` and the journal is empty.
- A `rails.json` and a queue filed under names: neither is honoured.
- `git grep -n 'account_matches' -- crates/acquisition-daemon` finds
  nothing.
- The gate is green on the step's tree.

## Not in scope

- #373 (a rekeyed waiter's place): its own step.
- A name where the journal, `daemon status`, a job's document or its
  progress line now shows the id: the owner's later word.
- The keyring's entry names, and the index's optional `uuid`.

## Rules

`TEMPLATE.md`. The build changes the protocol and the key each send
is paced under: it takes a cold review (C175, what is reviewed) and
ends with one live refresh under the rails, the owner's to run.

## Report

`TEMPLATE.md`.
