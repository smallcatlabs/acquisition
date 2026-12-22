# daemon-618 — Forget an account

Issue #618. Decision 1 is a wire change, and the owner's yes to it
stands on #618 (C170, who decides). Builder: Opus.

## Goal

One command, `acq accounts forget`, stops this computer listing an
account. It is logged out and leaves the index, so a verb or a window
that names no account no longer has to choose it. No file of the
account is deleted, and signing in as it again lists it over what it
held.

## Inputs

- C237 (forgetting an account), recorded before this brief with C121's
  reworded parenthesis. Its `Unbuilt (#618)` is this step's to remove.
- C35 and C201 (intent is irreplaceable; the facts' history is kept):
  no file is deleted, moved or rewritten.
- C144 and C148 (no unearned success; no credential or index I/O under
  the shared lock): a forget is a landing as a logout is.
- C210, C121, C51, C3 (an account is its id on the socket; its
  refusals; the door picks before any daemon; a refusal there spawns
  none).
- C46, C116, C143, C149, C53 (semantics in the verbs; no id in a text;
  a person's act named as one; one JSON object; text from JSON).
- C122, C153, C158 (pinned once; a row before a file; a daemon test
  enters by the protocol).
- Invariants 3 and 5: a forget ends no closure and writes no token.
- CI on `main` at `9c0d0cd08` (`gh run list --commit <full sha>`):
  Gate (Linux), Gate (Windows) and Committer success.

## Decisions

1. **One request, `Request::AuthForget { account: String }`**
   (`auth_forget`): the account by its id, answered `Response::Ack`
   with `keyring` as a logout's. Not a field on `AuthLogout`, which
   would give one request two meanings. Its fixture is regenerated as
   `tests/wire.rs` says, his answer being on #618.
2. **The daemon forgets as it logs out.** `Daemon::logout`
   (`daemon/login.rs`) takes whether to forget, and one branch differs:
   after the clears, where the keyring did not refuse, `index_apply`
   removes the entry (`Index::forget`) where a logout marks it. Where
   the keyring refused the clear, the entry is marked not persisted and
   kept, so the retry can name it. The rest is the logout's, its lock
   and its blocking thread included. A forgotten account's jobs fail as
   a logged-out account's do.
3. **A forget that did not remove the entry is a logout, and says so.**
   `settle` heads `forgot NAME` only where the entry went. Otherwise
   the logout's sentence stands, with the clause `it is still listed`
   and `acq accounts forget --account <id>` as its retry.
4. **The daemon's older use of the word goes.** A logout of an account
   with no live session heads its log line and its failure `NAME had no
   session` where it said `forgot account NAME`; its tests and the
   comments that call that logout a forget are renamed. A list of
   landings that names a forget stands: it is now true of this one.
   Nothing else of that logout changes.
5. **`Index::forget(&mut self, uuid: &str) -> Result<()>`**, beside
   `mark_not_persisted`: removes the entry that carries the id and
   saves; where none carries it, no write.
6. **The verbs make the answer**: one async function beside
   `Frontend::open_once` (`login.rs`), taking the picked `Account` and
   a connected `Client`. It sends the request with `Account::id` and
   answers a document: `forgot` (`username`, `uuid`), `keyring` (the
   outcome's word) and `kept` (`facts`: `Account::facts_path`;
   `intent`: `annotations_path`; each the path unless `file_stands`
   says absent, then null). A daemon's refusal is `Fault::Daemon`.
7. **The CLI adapts.** `Accounts` gains an optional subcommand,
   `forget`, as `Auth` has one; bare, it lists as before. The handler
   picks the account at the door (`Ctx::account`) before `connect`, the
   use door, as `auth check` does. Text:
   ```
   forgot bob#1234 (keyring entry cleared): no longer listed on this computer, and nothing it held was deleted
     its items and their history: <path>
     its prices and sync policy: <path>
   it is listed again when it signs in again: its prices and sync policy are found by its id, its items by its name
   ```
   A null path reads `none in this store`; the parenthesis is the
   logout's for each outcome. The help says the same and names the
   `--json` keys. No prompt, no flag.
8. **The window's opening over several accounts gains a line.** A new
   `Act::Forget` in `Frontend::act`: lead `to stop listing an account
   that is not used here, `, who `forgets it`, command `acq accounts
   forget`, after `, which prints the line for each account`.
   `NoAccount::Several` carries it, made in `window_opens`, and `words`
   adds it as a line of its own. The bare command over several is
   refused with a ready line for each account, as every verb is.
9. **The unknown account's words become true.** `Fault::UnknownAccount`
   says ``no account listed here is named `X` `` where it said ``no
   login made a store for `X` ``: a forgotten account's store stands.
10. **README**: a tour line under `acq accounts`; and in the window's
    paragraph, after the sentence on several accounts, "`acq accounts
    forget` stops listing an account that is not used here."

## Find first

- Each site that names the logout request, for its twin:
  `git grep -n AuthLogout -- crates`
- The older sense of the word: `git grep -n -i 'forg[eo]t' --
  crates/acquisition-daemon crates/acquisition-protocol
  crates/acquisition-store/src crates/acquisition-cli`
- The holders of two wordings: `git grep -n -e 'no login made a store
  for' -e 'shows the one that signs in' -- crates`
- The table of acts: `git grep -n 'frontend::Act::' -- crates`

## Done when

- Protocol: the request has its sampled wire shape.
- Store, `unit/tests/index.rs`, one `c237_` test: forget removes the
  one entry by its id, and writes nothing where none carries it;
  `resolve(None)` then picks the one left; `facts_for` gives the
  returning account the file it had; `record_login` lists it again.
- Daemon, `daemon/tests/login.rs`, one `c237_` test through the door:
  an account with a live session and one with none are unlisted, their
  keyring entry cleared; a refused clear keeps the entry, not
  persisted, and is the answer; with the keyring off the account is
  unlisted; a request naming the id afterwards is `unknown_account`.
- Client, `tests/contract.rs`: the table of requests that take an
  account holds the forget.
- Verbs, `tests/daemon.rs`, `a_windows_login_at_each_state` and its
  golden: the opening's new line; the forget's document; both files
  stand; `window_opens(None)` over two accounts with one forgotten is
  `Opens::In` the other; the account signs in again and its intent rows
  read as before. The act joins the table of acts.
- CLI, `tests/store_answers.rs`, one test and one golden: the text, the
  `--json` object, the bare command's ready lines, the forgotten name's
  refusal. `CLI-REFERENCE.md` is regenerated and the tour runs.
- Each broken once and its test seen to fail: the entry kept; a file
  removed; the entry removed after a refused clear.
- C237 loses `Unbuilt (#618)` and names its tests.
- The build's `git show --stat` names no `Cargo.toml` and nothing under
  `acquisition-mcp`, `acquisition-pacing` or `acquisition-desktop/src`.
- `tools/gate.sh` exits 0 on the last tree.

## Not in scope

- Deleting or moving an account's files, a backup made by the forget, a
  prompt, a flag.
- An MCP tool, a window button.
- `acq auth logout` starting a daemon where none runs; the words
  "accounts this machine has logged into".
- Finding a renamed account's older facts file at a later login.
- The seat, the review and the close.

## Rules

`TEMPLATE.md`; no push, no close commit, no edit of `roadmap/README.md`;
the full gate is the orchestrator's.

## Report

`TEMPLATE.md`.
