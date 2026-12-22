# The last read of #581 before it lands

Read: `02b58c14d..5f49708c2` in `.claude/worktrees/window`, leaving out
the review's commit `ac0c8fb3d`. That is the answer round (`b77f842e4`,
`74215d8c0`) and the fold-in round (`5ac276226`, `248d9532b`,
`f54105f00`, `93a0921a7`, `a59b8412f`, `5f49708c2`). The one commit
above it, `9bdfc0689`, only saves my earlier report. I read the diff and
the files at the tip; I ran no test, no gate and no program, so "the
gate exits 0" is the builder's word, not mine. Paths are under `crates/`;
`verbs/login.rs` is `acquisition-verbs/src/login.rs`.

## Verdict

**Land it.** Every item of the round is done as I meant it, the round
added no mechanism it should not have, and the answer round reads clean.
Nothing I found would stop it. There is one consequence of #612 the
owner should hear in a sentence (section 4), and four nitpicks.

## 1. Each item of the round

| Item | Done | Where |
| --- | --- | --- |
| 1. The ruling for #612 first, the replaced session said | Yes | `decisions/frontends.md`, C202's two added sentences and its reason; C121 names the window as its one exception |
| 2. Several accounts with none named open on Sign in | Yes | the arm, `verbs/login.rs:147-149`; `NoAccount::Several`, `:218`; its words, `:232-237` |
| 2. A name two accounts have stays refused | Yes | asserted, `acquisition-verbs/tests/daemon.rs:1057-1063` |
| 2. One golden row | Yes | `acquisition-verbs/tests/fixtures/login.txt:5-6`, pushed at `tests/daemon.rs:1019` |
| 2. One program test, the other account untouched | Yes, and better than asked: it compares the other account's two files and their write-ahead logs byte for byte | `acquisition-desktop/tests/login.rs:260-300` |
| 2. `--account` help and README | Yes | `acquisition-desktop/src/main.rs:150-152`; README's window paragraph, which also says the login takes the place of the one the account had |
| 3. The bar names the account | Yes | `page/index.html:15`, `page/update.js:89-90`, `page/page.css:50-51` |
| 3. The browser check at three stages | Yes | every `draws_login` compares the bar to the answer, `acquisition-desktop/tests/window.rs:4158-4159`; with none, `:4266`; after a first login, `:4224`; after a login as another, `:4283` |
| 4. `other: bool` for `shows` | Yes | `verbs/login.rs:295`, `:395`, `:482-486` |
| 4. `Shows`, the twins branch, `theirs` deleted | Yes | none of the three is in the file; the store's `same_name` is no longer called from the verbs |
| 4. One fixed clause naming no second account | Yes | `verbs/login.rs:483` |
| 4. One same-name row kept, the id deciding | Yes | `login.txt:65-70`, `tests/daemon.rs:1044-1056`; the table at `:1078-1102` asserts it was told as another and that its files opened by id |
| 5. The denial's two sentences neutral in the daemon | Yes | `acquisition-daemon/src/daemon/login.rs:951`, `:962`; tests `daemon/tests/login.rs:1003-1004`, `:1032`; the brief's decision 11 amended |
| 6. Gate, one review | The gate is the builder's report; this read is the review | |
| 7. File the wire question | Yes, #617 | |
| 7. A note on #302 that a window which writes intent ends decision 12 | Not found on the issue | not blocking |

One difference from my words, which I accept: I suggested "that is not
the account this window shows"; the builder wrote "This window still
shows the account named in its bar". It is the better sentence, because
it points at the thing that answers the question, and the browser check
holds its claim: the bar does name the account wherever the clause can
appear (`tests/window.rs:4283`).

The blind spot I called "accept, or make the test's comment say so" (a
launch that named a half-made Alice can end in Bob's window) got its
comment: `acquisition-desktop/tests/login.rs:344`.

## 2. Did the round add a mechanism or a claim it should not have?

By the pattern I named (an identity inferred where it could be given; a
sentence assembled from several facts; words that carry a command; a
case with its own variant).

- **`NoAccount::Several(Vec<AccountRow>)`** (`verbs/login.rs:218`). A
  third reason with its own sentence. It is the smallest honest form:
  the fault's own words end "one is to be picked" and its way on is
  `--account`, both wrong on a page. It reuses the one maker of a list of
  names (`fault::named`, made `pub(crate)`, `acquisition-verbs/src/fault.rs:358`),
  so the list is bounded and counted as everywhere else. No objection.
- **The words "This window shows the one that signs in"**. True in every
  case, including a third account not on the list. No claim too many.
- **The clause "the account named in its bar"**. It ties a sentence made
  in the verbs to an element of the desktop's page. `SignIn` is the
  window's login and nothing else's, and the check holds the tie, so it
  is sound. It is the one place a change to the page could make a
  sentence false, and the check at `tests/window.rs:4158-4159` is what
  would catch it.
- **The unit test inside `login.rs`** (`verbs/login.rs:525-550`). It
  tests two private functions, which is a mechanism test by this
  repository's rule. Three of its four `is_another` cells are already
  held at the boundary: none shown (the golden's "signed in"), the same
  id (`tests/daemon.rs:1009-1010`, which asserts the answer equals the
  plain row), and differing ids (two golden rows). Its only content of
  its own is the login with no id. That case could otherwise be reached
  only by racing a logout against a reading, which is what the deleted
  golden row did. Keeping a 27-line unit test in place of that race is
  the right trade for one step, and #617 deletes its subject. Accept, and
  delete it there.
- **`login_spelled` kept at a failed login** (`verbs/login.rs:494-495`).
  Right: a login can fail at its profile fetch with a job's error
  (`daemon/login.rs`, "profile fetch failed: {error}"), and a job's error
  can name the command. It is a no-op otherwise.
- **C202 carrying the launch rule.** A ruling about what the desktop
  program is now also says what it opens on. It is one sentence, the
  registry's form is the session's, and C121 points at it. A nitpick at
  most.

Nothing here repeats the pattern. The round removed the only sentence
that was assembled from a comparison, a file outcome and a name, and
what it added is one variant and one label.

## 3. The answer round, read as a review

`b77f842e4` (who signed in is told by the id) and `74215d8c0` (a test's
name and a repeated sentence). Most of the first was rewritten by the
fold-in; what is left of it at the tip is `signed_in_id`
(`verbs/login.rs:46-58`), opening by the id (`:396`), the removal of the
name lookup, and the same-name golden row.

No finding at P1 or P2.

- The inference is sound for as long as it has to live. The daemon sets
  the session and the flow's result under one hold
  (`acquisition-daemon/src/daemon/login.rs:356-369`), and only a login or
  a restore moves the "most recent" account
  (`acquisition-daemon/src/daemon.rs:688`), so the first status that says
  the login succeeded is headed by the account that signed in, unless it
  was logged out in between. That exception is what the doc comment says
  and what the unit test holds.
- Opening by id works where the name is ambiguous: the same-name row
  asserts the files opened (`tests/daemon.rs:1088-1092`, `opened` true).
- Where there is no id, the open falls back to the name (`:396`). With
  two accounts of one name that is refused as ambiguous and said in the
  note, which is true. #617 removes the fallback.
- `74215d8c0` does what the third review asked: the test's name and
  comment now except a reading that completes a login
  (`acquisition-desktop/tests/window.rs:3847-3852`), and the browser
  test asserts the outcome and not the golden's sentence
  (`:4098-4104`).

## 4. What would stop it, weighed by likelihood

**Nothing stops it.**

**One thing for the owner, not a fault of the build.** The index never
drops an account. `Index::resolve` with no name counts every entry, a
logged-out one included (`acquisition-store/src/index.rs:577-584`), a
logout only marks an entry not persisted (`:554-562`), and no verb
removes one. So after #612, a person who has *ever* signed in as a
second account on this computer, once, by mistake, or since logged out,
gets Sign in at every launch with no `--account`, for good, and the
window has no way back. Before #612 the same person was refused at
launch, so this is strictly better than it was. But the ruling's
sentence ("each such launch is a full login") reads as a cost paid by
people with two accounts in use, and it is paid by anyone with two
entries. The most likely way to get there is the very case the new
clause handles: signing in from Alice's window while the browser is on
Bob. Likelihood: low for most, certain for whoever does that once. I
would land, tell him, and file a way to forget an account as the remedy.

**Nitpicks, apart.**

1. With two accounts of one name the list reads "carol, carol"
   (`verbs/login.rs:232-237`, through `fault::named`). True and useless;
   near-unreachable.
2. The bar's name is the name the account had when the window opened
   (`acquisition-desktop/src/main.rs:747`). After a rename at GGG the
   login's line says the new name and the bar the old, with no clause,
   because the ids match. Correct, and briefly odd.
3. In a window, a denied login now ends "start the login again" where it
   said "click Sign in to try again" (`login.txt`, "denied in the
   browser"). Neutral and consistent with the deadline's sentence; a
   little less direct. This is the trade item 5 chose.
4. The note for #302 (item 7) is not on the issue.

## 5. For the #617 step: what it deletes from this tip

The id only, as the owner ruled. With the id given by the daemon:

**Deleted, by name.**

- `signed_in_id` and its doc comment, whole: `verbs/login.rs:46-58`.
- `is_another`: `verbs/login.rs:60-65`. Its `Option` on the signed-in
  side has no case left; what remains is one comparison of the shown
  account's id with the given one, which fits on the line that calls it
  (`:395`).
- The fallback to the name when opening: `id.as_deref().unwrap_or(&user)`
  at `verbs/login.rs:396` becomes the id.
- The unit test `an_account_is_another_only_where_both_ids_are_known_and_differ`,
  whole: `verbs/login.rs:525-550`. Its one case of its own (no id) no
  longer exists; the others are held at the boundary as listed in
  section 2.
- The words "known to be" in three places, since nothing is unknown any
  more: the module doc (`verbs/login.rs:22-24`), `End::Done.other`'s doc
  (`:294`), and the brief's decision 9 ("where the two ids are known and
  differ").
- "by the name or the id" in `open_once`'s doc (`verbs/login.rs:118-124`):
  it is by the id, and its parameter is no longer `user`.
- `acq auth` opening by name: `acquisition-cli/src/auth_cmd.rs:58`
  passes the id.
- Two lines of #614's "known and left": the namesake logged out within a
  second, and `acq auth` opening by name.

**Changed, not deleted.**

- `Standing::Done` gains the id (`verbs/login.rs:76-80`), read in
  `Standing::of` (`:107`). A `login_ok` with no id from a daemon of the
  same contract is a broken answer, not a case to word.
- The daemon's flow result keeps the id beside the name:
  `acquisition-daemon/src/daemon.rs:556`, set at
  `daemon/login.rs:369`, answered at `daemon/server.rs:89-93`.
- `Response::Auth` gains the optional field beside `login_ok`
  (`acquisition-protocol/src/protocol.rs:703`), with its pinned wire
  shape; four struct literals of the answer outside the protocol and the
  daemon's server name `login_ok` and need the field.

**Stays.** The headline `uuid` on the answer (the status still uses it),
`login_spelled`, `NoAccount`, the clause, and every row of the login's
golden. A good done-when for the step: **`fixtures/login.txt` is
unchanged, byte for byte.**
