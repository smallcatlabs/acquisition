# keyring-id — A saved login is filed under its account's id

Builds #447. The design's question is #496, ruled; its review is
`roadmap/reviews/keyring-id-design-brief-46451979.md`.

## Goal

A keyring entry is filed under its account's id alone: two accounts
under one name each keep their own saved login, and a rename at GGG
moves no entry. Nothing is built for a login an earlier build saved
under a name.

## Inputs

- The owner, 2026-12-08 (#496): "we can disregard old saved
  logins--those only existing on my development computer." So no mark
  in the index, no pass at the start and no note for other users.
- Held: invariant 5; C210 (an account is its id); C135 (both tokens in
  one entry); C144 (no unearned success); C148 (no credential I/O
  under `shared`); C154 (the retirement rule).
- What an earlier build left: `git show
  v1.0.0-alpha.1:crates/acquisition-store/src/index.rs` (the index:
  `persisted`, no name) and `git show
  v1.0.0-alpha.1:crates/acquisition-daemon/src/auth.rs` (`keyring_save`:
  the bare refresh token under the username).
- CI at `a60771cd`, by `gh run list --branch main --workflow "Gate
  (Linux)" --commit a60771cd --limit 1` and the same for `Gate
  (Windows)`: 48129547470 and 48129547870, both `success`.

Drafts, recorded before the code in a commit that carries his words;
`C<n>` is the next id `python3 -I tools/bothy.py list` leaves free:

- **C<n> — A keyring entry is filed under its account's id, names that id, and is read and saved under the id alone.** A restore gives an entry to the account it names and to no other. A rename at GGG moves none. An entry an earlier build filed under a name is never read, moved or deleted. *Why:* two accounts under one name shared one entry, and one's save or logout took the other's login. *Pinned:* nothing yet.
- C135's third sentence, both its clauses, becomes: "An entry that
  does not name its account restores nothing (C<n>, entries filed by
  id)."
- In C144, "and a rename or a failed save clears the entry it leaves
  behind" becomes: "a login's or a refresh's failed save clears the
  entry it would have replaced, and a rejected bearer's failed rewrite
  leaves its entry, whose refresh token is still the grant".

## Decisions

1. **The name.** The user is the bare id, the service unchanged. A
   service of its own for id-filed entries was weighed. With nothing
   deleted by name, the two kinds meet only where a username equals
   an id; the item there does not name the account, so the restore
   refuses it (decision 2), and a save or a clear over it costs an
   item nothing reads. A second service buys no more.
2. **The entry names its id, always.** `KeyringEntry`'s `account` is
   required, and a read of a secret is an enum: own, or not this
   account's (another id, none, a bare token, no object). `held_for`,
   `is_anothers` and `from_secret`'s bare-token arm go.
3. **The start** loads under the id alone. `load_reached` goes.
4. **A rename** changes the index's username and nothing in the
   keyring. `old_name` and the old-name clears go.
5. **The index.** `keyring_names`, `keyring_name`, `StoredEntry`,
   `keyring_reach` and `record_login`'s `hold` go. A file that holds
   either field is read with it ignored, and the next write drops it.
   Of `hold_keyring_name` the order stays: an account the index does
   not list is listed, not persisted, before its entry is saved, and
   an index that cannot be read or cannot list it means no save. A
   listed account is saved though the index cannot be written: its
   entry is in reach by its id. Of `settle_keyring_names` the
   logout's mark stays.
6. **A rejected bearer's rewrite keeps its own rule**
   (`persist_rejection`): no index read, and a failed save leaves the
   entry and warns. Only its key becomes the id.
7. **`Index::resolve`'s held-name match goes**: the logout's retry
   it served names the id now. `retired
   a_selector_matches_a_held_keyring_name; held by
   the_printed_retry_runs_after_a_rename_whose_index_write_failed`.
8. **The seam.** `CredentialStore`'s three calls take the id, the
   fakes key by it, and the comments that say username are rewritten.

| At | Under the id | The daemon | The person is told |
| --- | --- | --- | --- |
| start, persisted | own | restores the session | nothing |
| | none; an earlier build's world is this row | no session; an item under a name is not touched | log as now; verbs: not logged in, `acq auth` |
| | not this account's | no session; a login saves over it | log: the entry filed for X does not name X |
| | read fails | no session, keyring `unavailable` | as now |
| start, not persisted | anything | reads nothing | nothing |
| login, refresh's save | anything | lists an unlisted account, saves over it, records | as now |
| | save fails | clears the id's entry; session in memory | as now |
| a rejected bearer's rewrite | its session's entry | saves the refresh token alone | nothing |
| | save fails | leaves the entry; keyring `unavailable` | as now |
| rename | anything | the index's name alone | nothing |
| logout, forget | anything | clears it; marks not persisted | cleared, off or failed, as now |

## Find first

- `git grep -nwE 'load_reached|restore_sessions|persist_rejection|persist_credentials|from_secret|keyring_name|keyring_names|keyring_reach|hold_keyring_name|settle_keyring_names|record_login|old_name|is_anothers|held_for' -- crates`: what goes or changes, and its callers.
- `git grep -nE '\.(save|load|clear)\((service|self\.provider)' -- crates/acquisition-daemon/src/daemon`: every credential-store call. `git grep -n 'impl CredentialStore for' -- crates`: the fakes.
- `git grep -n 'fn .*\(rename\|held_\(keyring_\)\?name\|no_account\|bare_secret\|a_name_leaves\)' -- crates/acquisition-daemon/src crates/acquisition-store/unit/tests`: the tests of what goes, each retired by C154's line or turned to the new rule.

## Done when

- C<n> and both amendments stand in a commit before the code.
- `c210_two_accounts_under_one_name_each_send_as_themselves` is
  extended, its restart half rewritten: for one name and for case
  aside, both accounts restore and each sends its own bearer; a logout
  of one leaves the other's entry in the store, and after a second
  restart the other restores and the first is not logged in.
- An earlier build's world (the index says persisted, with and
  without `keyring_names`; a bare token under the name): the start
  restores none, and the store records no save and no clear. After a
  login the entry under the name still stands, beside the id's, and
  the index holds no name.
- An entry under an id that names another id, or none, restores
  nothing. A refresh that renames saves under its id, clears nothing.
- `a_token_rejected_is_not_restored_after_a_restart` passes, its
  frozen-index row among them, changed only in the key.
- The gate is green on the step's tree.

## The owner's first starts

Not this build's: the close adds the list to #477's pre-tag work. A
live run each (the live-run skill): the Mac, the Windows VM, the
Ubuntu VM, from the release archive.

1. `acq auth`: the keyring's window shows one `acq` item whose user
   is the account's id.
2. `acq daemon stop`, then `acq profile --account <name>`: it answers
   with no prompt and no login, and `acq auth status` names the
   account.
3. `acq auth logout`: the item is gone.

## Not in scope

- Carrying, deleting or marking an entry under a name.
- An index entry with no `uuid`: no session, as now.
- Two real worlds of one OS user share an account's entry, as now.

## Rules

`TEMPLATE.md`, and a cold review (C175, what is reviewed).

## Report

`TEMPLATE.md`.
