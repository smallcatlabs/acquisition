# keyring-id-design — A saved login is filed under its account's id

The design for #447, built once the owner rules the question below.
Read #447 and its comment first.

## Goal

A keyring entry is filed under its account's id alone: two accounts
under one name each keep their own saved login, and a rename at GGG
moves no entry.

## Inputs

- Held: invariant 5; C210 (an account is its id); C135 (both tokens
  in one entry); C144 (no unearned success); C148 (no credential I/O
  under `shared`); C154 (the retirement rule).
- Who holds an entry under a name: `alpha.1` saved the bare refresh
  token under the username, its index holding `persisted` and no name
  (`git show v1.0.0-alpha.1:crates/acquisition-store/src/index.rs`).
  Its downloads: `gh release view v1.0.0-alpha.1 --json assets`. The
  owner's machines: `RUN-LEDGER.md`, the 2026-10-15 rows.
- CI: each gate's last run on `main` (`gh run list`), at the commit.

## The owner's question

> This is one login, once, per account per computer. The fix files a
> saved login under the account's permanent id, not its name. What
> should the new version do with logins an earlier version saved?
>
> **A. Forget (recommended).** At its first start the app deletes each
> old saved login from the keyring, and you run `acq auth` again:
> three accounts on the Mac, one on each VM, and whoever used
> `alpha.1`. Nothing is left behind, and no login is read from under
> a name again. The app keeps a list of old names still to delete; a
> delete the keyring refuses is logged and tried again at each start.
> The list goes in the release after `alpha.2`, and an old login met
> after that stays in the keyring.
>
> **B. Carry.** The app finds each old login under its name, works out
> whose it is, saves it under the id and deletes the old one. Nobody
> logs in again, except where two accounts shared a name. It keeps the
> reading under names, a rule for an `alpha.1` login (which does not
> say whose it is) and the half-moved cases, for as long as an
> `alpha.1` user may still arrive, which we cannot know. It is the
> path this fault came in by.
>
> A without the delete is less code and leaves the old login in the
> keyring for the player to remove by hand. I would not.

## Decisions (under A)

1. **The name.** Service unchanged, user the bare id. The name
   beside the id would move at a rename, the fault. The cost: the
   keyring's own window shows an id. `auth.rs`'s keyring comment is
   rewritten.
2. **The entry names its id, always.** `account` is required, and a
   read is an enum: own, or not this account's (another id, none, a
   bare token). A keyring may fold case, so where an entry is found
   does not say whose it is. `from_secret`'s bare-token arm goes.
3. **The index.** `accounts.json` says it was written by id: a
   top-level field, an enum in memory. Absence cannot say it:
   `alpha.1`'s `persisted: true` is what this build writes for an
   entry under an id. `Index::load` reads an unmarked file's entry as
   not persisted; its names left to delete are its `keyring_names`,
   its `keyring_name` and, if it was persisted, its username. Nothing
   adds a name. `hold_keyring_name` becomes "the index lists the id
   before the save" (C144). `resolve`'s held-name match goes.
4. **The delete** runs in `land_restore` under `credentials`, writes
   through `index_apply`, and never reads the entry it deletes.
5. **No move exists, so none is partial.** `load_reached`, `old_name`
   and the old-name clears go.
6. **The store's seam.** `save` and `load` take the id; a name reaches
   `clear` through the one function that deletes names left.

| At | Meets | The daemon | The person is told |
| --- | --- | --- | --- |
| start | names left | deletes each; a deleted name leaves the list | log: X's earlier login was removed, `acq auth`; refused: the keyring's words; off: none tried |
| start, persisted | under the id: own | restores the session | nothing |
| | none | no session | log as now; verbs: not logged in |
| | not this account's | no session; a login replaces it | log: the entry filed for X is not X's |
| | read fails | no session, keyring `unavailable` | as now |
| start, not persisted | anything | reads nothing | nothing |
| login, refresh, a 401's rewrite | anything under the id | lists the id, saves over it; a rename changes the index's name alone | as now |
| | save fails | clears the id's entry; session in memory | as now |
| logout, forget | the id's entry, names left | clears each; cleared names leave | cleared, off or failed, as now |

A name two accounts both list is deleted once and found gone the
second time.

**If B is ruled** the brief is redrawn: the restore keeps
`load_reached` and gains a save and a delete, six more rows.

Drafts, recorded before the code with his words; `C<n>` is the next
free id:

- **C<n> — A keyring entry is filed under its account's id, names that id, and is read and saved under the id alone.** A restore gives an entry to the account it names. A rename at GGG moves none. An entry an earlier build filed under a name is never read. *Why:* two accounts under one name shared one entry, and one's save or logout took the other's login. *Pinned:* nothing yet.
- C135's third sentence becomes "A keyring secret in any other form
  restores nothing (C<n>, entries filed by id)." In C144, "a rename
  or a failed save clears the entry it leaves behind" becomes "a
  failed save clears the entry it would have replaced".

## Find first

- `git grep -n 'keyring_names\|keyring_reach\|hold_keyring_name\|settle_keyring_names\|old_name\|is_anothers\|held_for' -- crates`: what goes or changes.
- `git grep -n 'credential_store\.\|impl CredentialStore' -- crates/acquisition-daemon/src`: every save, load and clear, and the fakes.

## Done when

- C<n> and both amendments stand in a commit before the code.
- Beside `c210_two_accounts_under_one_name_each_send_as_themselves`,
  for one name and for case aside: after a restart both accounts
  restore and each sends its own bearer; a logout of one leaves the
  other's entry, and after a second restart the other restores.
- An earlier build's world (an unmarked index, `persisted: true`, a
  bare token under the name): the start restores none, the store
  holds no entry under the name, and the index is marked and holds no
  name. A refused delete keeps the name and logs, and the next start
  deletes it.
- An entry under an id that names another id, or none, restores
  nothing. A refresh that renames saves under its id, clears nothing.
- Each retired test's commit carries its `retired X; held by Y` line.
- The README says `alpha.2` asks again for a login `alpha.1` saved.
- The gate is green on the step's tree.

## The owner's first starts

A live run each (the live-run skill) before `alpha.2`'s tag (#477):
the Mac from the release archive and from a signed debug build, the
Windows VM, the Ubuntu VM. First a rehearsal that sends GGG nothing:
`alpha.1`'s login under `ACQ_PROVIDER=mock` with the keyring on, then
the new build.

1. `acq auth`, the first start: the prompts, the seconds the start
   held, one removed line per account in the log; after the login, no
   `acq` item under a name in the keyring's window and one under the
   id.
2. `acq daemon stop`, then a verb: restored, no prompt.
3. `acq auth logout`: the item is gone.

Known from the tree: macOS reads an item's secret before deleting it
(`keyring-3.6.3/src/macos.rs`, `delete_credential`), so a delete
should prompt as a read does (the ledger's step 5). Only a start
shows that, and whether each store deletes another build's item.

## Not in scope

- An index entry with no `uuid`: no session, as now.
- Not handled: `alpha.1` run again after `alpha.2` (a login there); a
  roaming profile whose second machine holds old items once the first
  marked the index (they stay).

## Rules

`TEMPLATE.md`, and a cold review (C175, what is reviewed).

## Report

`TEMPLATE.md`.
