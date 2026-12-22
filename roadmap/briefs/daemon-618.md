# daemon-618 — Forget an account

Issue #618. Decision 1 is a wire change; the owner's yes to it stands
on #618 (C170). Builder: Opus.

## Goal

`acq accounts forget` stops this computer listing an account: it is
logged out and leaves the list, so a verb or a window that names no
account no longer has to choose it. No file of the account is deleted,
and signing in as it again lists it over the files it had.

## Inputs

- C237 (forgetting an account), recorded before this brief. Its
  `Unbuilt (#618)` is this step's to remove.
- C35 and C201: no file is deleted, moved or rewritten, and no account
  is ever given another's facts file.
- C144 and C148: a forget is a landing as a logout is.
- C210, C121, C51, C3: the id on the socket; the door picks before any
  daemon, and a refusal there spawns none.
- C46, C116, C143, C149, C53, C122, C153, C158.
- Invariants 3 and 5: it ends no closure and writes no token.
- CI on `main` at `9c0d0cd08`: Gate (Linux) 51102425577 and Gate
  (Windows) 51102425586 success; Breakers 51086015510 success, at
  `96be56d24`.

## Decisions

1. **One request, `Request::AuthForget { account: String }`**
   (`auth_forget`): the account by its id, answered `Response::Ack`
   with `keyring` as a logout's. Its fixture is regenerated as
   `tests/wire.rs` says.
2. **The daemon forgets as it logs out.** `Daemon::logout`
   (`daemon/login.rs`) takes whether to forget, and one branch differs:
   after the clears, where the keyring did not refuse, `index_apply`
   calls `Index::forget` where a logout marks. Where the keyring
   refused the clear, the entry is marked not persisted and kept, so
   the retry can name it.
3. **A forget that left the account listed is a logout, and says so.**
   `settle` heads `forgot NAME` only where `Index::forget` returned.
   After a refused clear whose mark was written, the logout's sentence
   stands with the clause `it is still listed` and `acq accounts forget
   --account <id>` as its retry. An index that could not be written
   claims neither: its clause says so and that `acq accounts` shows
   whether the account is still listed.
4. **The daemon's older use of the word goes.** A logout of an account
   with no live session heads its log line and its failure `NAME had no
   session` where it said `forgot account NAME`; its tests and the
   comments that call that logout a forget are renamed.
5. **The index keeps which file a forgotten account has.**
   `Index::forget(&mut self, uuid: &str) -> Result<()>` moves the entry
   that carries the id off `accounts` onto a second list of the file,
   `forgotten` (each the id and its `facts_name()`; not written while
   empty), and saves; no entry, no write. Nothing reads the second list
   but `facts_for`, which gives a forgotten id its file and gives no
   other account a name a forgotten file has, and `record_login`, which
   takes the id off it. So no reader of the accounts learns of it.
6. **The verbs make the answer**: one async function beside
   `Frontend::open_once` (`login.rs`), taking the picked `Account` and
   a connected `Client`. It sends the request and answers a document:
   `forgot` (`username`, `uuid`), `keyring` (the outcome's word) and
   `kept` (`facts`: `Account::facts_path`; `intent`:
   `annotations_path`; each the path unless `file_stands` says absent,
   then null).
7. **The CLI adapts.** `Accounts` gains an optional subcommand,
   `forget`, as `Auth` has one; bare, it lists as before. The handler
   picks the account at the door and reads its id (`Account::id`)
   before `connect`, the use door, so an entry with no id is refused
   with no daemon started. Text:
   ```
   forgot bob#1234 (keyring entry cleared): no longer listed on this computer, and nothing it held was deleted
     its items and their history: <path>
     its prices and sync policy: <path>
   it is listed again, over these files, when it signs in again
   ```
   A null path reads `none in this store`; the parenthesis is the
   logout's for each outcome. The help says the same and names the
   `--json` keys. No prompt, no flag.
8. **The window's opening over several accounts gains a line.** A new
   `Act::Forget` in `Frontend::act`: lead `to stop listing an account
   that is not used here, `, who `forgets it`, command `acq accounts
   forget`, after `, which lists the accounts and the line for each one
   a name or an id picks`. `NoAccount::Several` carries it, made in
   `window_opens`, and `words` adds it as a line of its own. The golden
   holds the line with `<forget>` where the test replaced the act's
   command, whose spelling the table of acts holds; the tests that end
   on `click Sign in` assert the two lines apart.
9. **The unknown account's words become true.** `Fault::UnknownAccount`
   says ``no account listed here is named `X` `` where it said ``no
   login made a store for `X` ``.
10. **README**: a tour line under `acq accounts`; and after the
    window's sentence on several accounts, "`acq accounts forget` stops
    listing an account that is not used here."

## Find first

- The logout's sites, for its twin: `git grep -nE
  'AuthLogout|auth_logout|\.logout\(' -- crates`
- The word's older sense, each hit to be read: `git
  grep -n -i 'forg[eo]t' -- crates/acquisition-daemon
  crates/acquisition-protocol crates/acquisition-store/src`
- The wordings: `git grep -nE 'no login made a store
  for|click Sign in|NoAccount::Several' -- crates`
- The acts: `git grep -nE 'enum Act|Act::LogIn|fn act\(' -- crates`

## Done when

- Protocol: the request's sampled wire shape.
- Store, `unit/tests/index.rs`: one `c237_` test (forget moves the one
  entry by its id and writes nothing where none carries it;
  `resolve(None)` then picks the one left; a file an older build wrote
  reads; `record_login` lists the account again with the file it had,
  renamed or not), and `c201_two_accounts_never_share_a_facts_file…`
  taken through a forget and a login of another id under the name.
- Daemon, `daemon/tests/login.rs`, one `c237_` test through the door:
  an account with a live session and one with none are unlisted, their
  keyring entry cleared; a refused clear keeps the entry, not
  persisted, and is the answer; an index that cannot be written is the
  answer, in its own words; with the keyring off the account is
  unlisted; the forgotten id asked again is `unknown_account` while
  another is listed and `not_logged_in` once none is.
- Client, `tests/contract.rs`: the table of requests that take an
  account holds the forget.
- Verbs, `tests/daemon.rs`, `a_windows_login_at_each_state` and its
  golden: the opening's new line; the forget's document;
  `window_opens(None)` over two accounts with one forgotten is
  `Opens::In` the other; the account signs in again, and an item its
  listing no longer holds and a price it set read as before.
- CLI, `tests/store_answers.rs`, one test and one golden: the text, the
  `--json` object, the bare command's ready lines, the forgotten name's
  refusal, an entry with no id refused with no daemon started.
  `CLI-REFERENCE.md` is regenerated and the tour runs.
- Each broken once, its test seen to fail, the commit message naming
  both: the entry kept; a file removed; the entry taken after a refused
  clear; the second list unread by `facts_for`.
- C237 loses `Unbuilt (#618)` and names its tests.
- The build's `git show --stat` names no `Cargo.toml` and nothing under
  `acquisition-mcp`, `acquisition-pacing` or `acquisition-desktop/src`.
- `tools/gate.sh` exits 0 on the last tree.

## Not in scope

- Deleting or moving an account's files; a backup made by the forget.
- An MCP tool, a window button.
- Forgetting an entry that has no id; a widened account match.
- `acq auth logout` starting a daemon where none runs (#621); the words
  "accounts this machine has logged into".
- The seat, the review and the close.

## Rules

`TEMPLATE.md`; no push, no close commit, no edit of `roadmap/README.md`.

## Report

`TEMPLATE.md`.
