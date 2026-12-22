# A look at #581, Sign in from the desktop window

Read at `a3e855da6` in the worktree `.claude/worktrees/window`, with the
brief, the three reviews, the four rounds, the issues 581, 611, 612 and
614, and the rulings C13, C233, C143, C232, C124, C210, C34, C35. Nothing
was changed, built or run. Paths below are under `crates/` unless they
start elsewhere; `verbs/login.rs` is
`acquisition-verbs/src/login.rs`, `desktop/main.rs` is
`acquisition-desktop/src/main.rs`, `daemon/login.rs` is
`acquisition-daemon/src/daemon/login.rs`.

## 1. Recommendation

**Land it after one small round, and that round is mostly deletion.** The
build is sound. The reviews went 10, 5, 3, the last serious fault left
was in a state almost nobody can reach (two accounts on disk under one
name), and nothing I found puts an invariant, a token or a GGG send at
risk. The round I would make before landing has three parts:

1. **#612, as ruled**: a launch over several accounts with none named
   opens on Sign in. It is one arm in `Frontend::window_opens`
   (`verbs/login.rs:132-154`) and one sentence. The "no account" machinery
   already carries it.
2. **The bar names the window's account.** Every answer of the bar
   already carries `account` (`desktop/main.rs:743`), and the page uses it
   only as a yes or no, to hide the panes
   (`acquisition-desktop/src/page/update.js:87`). No part of the page says
   whose items are on screen. With #612 a login becomes the way a person
   picks an account, so the window has to say which one it got, and keep
   saying it after the login's line is cleared by the next accepted Update
   (`desktop/main.rs:595-598`). This is about eight lines of page and one
   assertion in the browser check.
3. **One sentence for a login as another account, in place of six
   shapes.** Once the bar names the account, the login's end only has to
   say who signed in, plus one fixed clause where the ids are known and
   differ ("that is not the account this window shows"), naming no second
   account. The `Shows` enum, the twins wording and the three-way
   `theirs` clause go (`verbs/login.rs:268-274`, `384-391`, `478-505`).
   This is the code the answer round added and no review has read, and it
   is the most intricate part of the step. Deleting it is cheaper and
   safer than reviewing it.

Then one cold review of that round, read from `c1963d50a` so it also
covers the unreviewed answer round, and land.

I would **not** reshape. The two structural changes that would remove
whole roots (the login's answer carrying the account's id on the wire;
one party making an account whole) are both in the owner's classes and
neither is needed to land. They are in section 7.

If the owner wants the least possible: parts 1 and 2 alone are enough to
land. Part 3 is a simplification, not a fix.

## 2. The pattern

**One sentence.** `acq auth` was written for a caller with no state of
its own: it starts a login, waits, prints a name, exits. The window is
the first caller that has state (an account it shows) and outlives the
login. Every finding after the first review is a place where the login's
answer had to be *related* to that state, and the answer was not shaped
to be related to anything.

That shows as four roots. The first was removed by the reversal after
review one. The second is the one that kept coming back.

### Root A. The window's account could move, and was held twice

The first build let a login move the window, with the list in one value
and the bar in another. Fixed for good by the reversal: one
`OnceLock<Stood>` (`desktop/main.rs:324`), set at
`desktop/main.rs:623`, read by the list, the bar and Update. Nothing of
this root is left.

### Root B. Who signed in is read off a noticeboard, by name

The daemon knows the account's id at the moment the login lands
(`daemon/login.rs:286`, the `uuid` argument) and records only the name
as the flow's result (`daemon/login.rs:369`,
`acquisition-daemon/src/daemon.rs:556`). The wire's `login_ok` is that
name (`acquisition-protocol/src/protocol.rs:703`). The `uuid` beside it
on the same answer is a different thing: the account the status is
"headed by", the last to sign in while its session lives, else the sole
session (`acquisition-daemon/src/daemon/server.rs:43-48`). So the verbs
infer the id: if the headline's name equals `login_ok`, take the
headline's id (`verbs/login.rs:51-56`). The same is true of the flow
itself: `AuthStart` returns a link and no handle, and `AuthStatus` says
how "the most recent" login stands (`daemon/login.rs:126-148`), so the
window infers that the login it reads is the one it started.

`acq auth` never noticed, because it only prints the name. The window
*compares* (is this the account I show?) and *opens by it*, and then
words a sentence from the comparison, the file outcome and whether two
names collide. That is a table of cells, and reviews two and three each
found one more cell: identity lost when the files do not open, identity
decided by name when two accounts share one. The builder's "known and
left" list is three more cells of the same table.

### Root C. Sentences that carry a command, or claim more than is known

The daemon's and the store's texts were written for the terminal: they
name `acq auth` (eleven places in the daemon's source, among them
`acquisition-daemon/src/daemon.rs:576`, `632`, `1686` and
`daemon/login.rs:952`, `964`) or say "run the command again", and the
browser page said "Logged in" before the daemon had exchanged the code.
The step answered this two ways at once: three daemon strings were made
neutral at the source (`daemon/login.rs:110`, `930-937`), and the rest
are rewritten downstream by finding the command in the text
(`acquisition-verbs/src/ways.rs:166-196`). A replacement over prose
cannot be shown complete, which is exactly what review two said of its
test.

### Root D. An account is made by two parties, so it can be half made

The daemon records the account: the index, the keyring, the facts file.
It is blind to intent (C34), so the file of prices and policy is made by
the frontend that waited, at the login's end
(`Frontend::open_once`, `verbs/login.rs:116-120`). A frontend that has
gone by then leaves an account a reader cannot open
(`acquisition-verbs/src/frontend.rs:869-884`). And "no account to stand
in" at launch has several causes that were met one at a time: an empty
store, an empty store with a name given, a half-made account, and now
several accounts.

### Every finding, sorted

| Finding | Root |
| --- | --- |
| R1.1 a cut reading leaves list and bar on different accounts | A |
| R1.2 Update from Alice's list runs for Bob | A |
| R1.6 the switch test holds no refresh open | A (its test) |
| R2.3 the cut-request test establishes no interleaving | A (its test) |
| R2.2 a login as another loses its sentence when the files do not open | B |
| R3.1 two accounts under one name, decided by name | B |
| Left: one of two namesakes logged out within a second | B |
| Left: `acq auth` opens the account by name (`acquisition-cli/src/auth_cmd.rs:59`) | B |
| Left: a terminal's login while the window waits is taken for the window's | B (the flow, not the account) |
| R1.4 the browser page names the terminal and says "Logged in" early | C |
| R2.4 every OAuth error called a denial | C |
| R2.5 the source scan cannot show every spelling caught | C |
| Left: an Update refused for an unopenable file says "run the command again" | C |
| R1.5 a first login finished after its window gave up blocks the next launch | D |
| R1.3 `--account` dropped over an empty store | D (the launch table) |
| Left: a launch over a missing intent file opens on Sign in | D |
| #612, several accounts and none named | D (the launch table) |
| R1.7 token scan reads errors as empty | one-off |
| R1.8 the deadline's words outside the golden | one-off |
| R1.9 README's five minutes | one-off |
| R1.10 a comment cites a test that is not there | one-off |
| R2.1 a test's daemon is not cleaned up | one-off |
| R3.2 a test's name claims too much | one-off |
| R3.3 a browser test repeats a golden's sentence | one-off |

Seven of eighteen are one-offs of the kind any step of 2,800 lines has.
Four were root A and are gone. The rest are B, C and D, and B is why the
third review still found something: it is the only root where each fix
added cells instead of removing them (`Shows::Another`, `Shows::Unknown`,
the twins wording).

## 3. A framing that removes cases

### The model

> A window is of one account or of none, and says which in its bar.
> A login's end is one fact: who signed in. A window of none stands in
> them. A window of one says it, and nothing else about it.

Under this model the login knows nothing about the window's account
beyond one question: do you have one? The relation between "who signed
in" and "whose items are these" is shown by two things on the screen
(the bar's name, the login's line) and is not computed, or is computed as
one bit from two ids. The table of root B does not exist, because no
sentence is assembled from the comparison, the file outcome and the
names together.

It also answers the brief's questions directly:

- *Does the window need to say anything about a login as another
  account?* It cannot refuse one: the browser decides who signs in, and
  the daemon has registered the session before anyone knows. So it can
  only report. What it must report is who signed in. That the window did
  not move is best said by the bar still reading the same name. One fixed
  clause where the ids differ is worth its one bit, because the person
  most likely to meet this (two accounts, the browser signed in to the
  other one, the shown account's session dead) would otherwise click
  Sign in twice before seeing why Update still refuses.
- *May a window always start with no account?* It already may. #612 is
  one more reason, not a new mechanism.
- *Is the missing-intent-file launch a special case of "no account
  yet"?* As built it is treated as one, and that is where it leaks (see
  blind spot 2). It is really a special case of root D. I would leave it
  as built for now; section 5 says why.

### Option T (recommended): the bar's name, and one fixed clause

What changes:

- `index.html` gains a text node in the bar, and `update.js` writes
  `said.account` into it (the value is already answered).
- `End::Done` holds `other: bool`, true only where the window shows an
  account, the daemon's answer gave an id, and the two ids differ
  (`verbs/login.rs:386-390` becomes one expression).
- The ended sentence is "the login succeeded: bob signed in", plus one
  clause when `other`, which names no second account, so two accounts of
  one name need no wording of their own.

What it deletes:

- the `Shows` enum and its two variants (`verbs/login.rs:268-274`);
- the twins branch and the store call it makes (`verbs/login.rs:482-488`);
- the three-way `theirs` clause, which ties the sentence to whether the
  files opened (`verbs/login.rs:491-499`), the coupling review two found;
- the `Unknown` sentence (`verbs/login.rs:479`);
- ended-sentence shapes: six today (plain; unknown; another with and
  without the "items of bob" clause; the two twins forms), two after;
- two or three of the golden's nine "signed in" rows
  (`acquisition-verbs/tests/fixtures/login.txt`: "one of two of its
  name" becomes the plain row, "logged out before the reading" becomes
  the plain row, and one twins row stays to pin that the id decides), and
  the three sentence assertions the answer round added
  (`acquisition-verbs/tests/daemon.rs`, the block after the golden's
  states are gathered).

About 30 lines of source and 15 to 25 of test go; about 10 of page come.
It costs no ruling: it is wording and presentation, the session's.

### Option Z (the floor): the bar's name, and no clause at all

`SignIn::read` takes a yes or no (does the window show an account) and
never an account. The login's document depends on the login alone. This
deletes everything T deletes, plus the comparison, the `other` bit and
the "signed in as another" row. A person who signs in as the wrong
account sees "bob signed in" under a bar that reads "alice", and no
sentence joins the two. It is the purest form of the model. I recommend
T over Z only because the one clause prevents a real moment of confusion
for the one kind of person who meets this.

### Option W (the owner's, not needed to land): the id on the wire

The daemon's flow result keeps the id it already has
(`acquisition-daemon/src/daemon.rs:556`, `daemon/login.rs:369`), and
`Response::Auth` gains one optional field beside `login_ok`
(`acquisition-protocol/src/protocol.rs:703`). It is additive; the
contract revision moves by itself (C84).

It deletes `signed_in_id` and its caveat (`verbs/login.rs:44-56`), the
fallback to the name when opening (`verbs/login.rs:392`), the "logged
out within a second" leftover and its golden row and test block, and it
lets `acq auth` open by id (`acquisition-cli/src/auth_cmd.rs:59`), which
closes that leftover too. Root B's account half is then gone at the
source: the identity is given, not inferred.

A second field, the flow's number on `AuthUrl` and `Auth`, would remove
root B's other half (a login started elsewhere taken for the window's
own): a window whose flow was superseded would say so instead of waiting
on another's result. That is perhaps 25 more lines across the daemon,
the protocol and the verbs.

Both are small and both are the protocol, so they are his. Neither
blocks landing: under T, a login with no id simply says who signed in
and adds no clause, which is true.

### Option M (the owner's, not recommended now): one party makes the account whole

If recording an account in the index also made its empty intent file
(inside the store crate, which owns both; the daemon would still name no
intent API), root D would go: no half-made account, no
`NoAccount::Unmade`, no `open_once` for an account the window does not
show. But it touches the daemon's login landing, the most carefully
ordered code in the step's neighbourhood (C148), and it bends C34's
"blind to intent" in spirit if not in the check. And #302 will probably
dissolve the case anyway: a window that edits a policy must open the
intent file through the writing door, which makes a missing one, as
every `acq` command already does. Decide it there.

## 4. #612 folded in

With the model above, #612 is small:

- `window_opens`: `(Err(AmbiguousAccount), None)` returns
  `Opens::OnSignIn`, beside the empty store's arm
  (`verbs/login.rs:134-136`). A selector that itself names two accounts
  stays refused.
- The words need their own arm in `NoAccount::words`
  (`verbs/login.rs:208-226`): the fault's own words under the window's
  spelling would say "name one with --account" on a page
  (`acquisition-verbs/src/ways.rs:223-226`,
  `desktop/main.rs:239`). They should say that several accounts are on
  this computer, and that the window opens in the one that signs in.
- One golden row ("opened over several accounts"), one program test
  (two accounts on disk, no `--account`: opens on Sign in, stands in
  the one that signs in, the other untouched), and the `--account` help
  line, which today says it is "needed where more than one account has
  signed in" (`desktop/main.rs:147-150`).
- The bar's name (part 2 of the recommendation) is what makes this
  usable: the person has just picked an account by signing in and must
  be able to see which.

One thing to know about its cost, not a fault: each such launch is a
full login, so one token exchange and one profile request, and it
replaces a session that was probably already live
(`daemon/login.rs:356-368`). The owner accepted the login; the
replacement of a live session is the part worth one sentence in the
ruling.

## 5. The leftovers, and which I would accept

Weighed by how likely a person is to meet them.

| Leftover | Who meets it | Verdict |
| --- | --- | --- |
| A terminal's login while the window waits is taken for the window's own | One person at two surfaces of one machine inside five minutes. What the window then says is true: someone signed in. | Accept. Option W's flow number ends it. |
| Two accounts under one name, one logged out within a second of signing in | Needs a GGG rename onto a name another of the person's accounts held, both on this disk, and a logout inside one reading. | Accept. Under T it says who signed in and no more. |
| `acq auth` opens the account by name | The same namesakes. The login stands and a note says the files were not opened. | Accept until option W, which fixes it in one line. |
| An Update refused for an unopenable intent file says "run the command again" | A damaged or busy file. In a window "the command" reads as the click. | Accept. |
| A launch over a missing intent file opens on Sign in with words about a backup | A person who closed the window between clicking Sign in and approving in the browser. | Accept as built, with the hole in blind spot 2 named. It asks for a GGG login to make an empty local file, which is odd, but it serves the person who launched from an icon, and #302 is where it dissolves. |

One weight under all of these: after a first login the window's own
notice sends the person to a terminal for `acq policy`
(`acquisition-verbs/src/frontend.rs:509-519`). Until #302 nobody
completes a first use without a terminal, so the cases built for "a
person with no terminal" protect someone who cannot yet finish anyway.
That is a reason to accept leftovers, and a reason not to add machinery
for them now.

## 6. Blind spots

What the three reviews and the builders did not raise.

1. **The window never says whose items it shows.** Covered above
   (`desktop/main.rs:743`, `update.js:87`; the page's title is the fixed
   word "Acquisition", `acquisition-desktop/src/page/index.html:5`). The
   only place a name appears is the notice for a store with no league
   (`acquisition-verbs/src/frontend.rs:509-519`). Every review argued
   about a sentence whose whole job was to make up for this.

2. **`--account alice` can end in Bob's window.** A window opened over a
   half-made Alice stands in none (`verbs/login.rs:146-151`), and a
   window of none stands in whoever signs in
   (`verbs/login.rs:392-396`). So a launch that named Alice, and a bar
   that said Alice's prices would be started empty, can come to show Bob
   after a login as Bob, with Alice's file still not made and nothing
   said of it. The program test for this path signs in as the same
   account (`acquisition-desktop/tests/login.rs:266-312`). It needs two
   rare things at once, and with the bar's name the window at least says
   it is Bob's. Accept, or make the test's comment say so.

3. **An account recorded before ids is refused at launch with the
   terminal's command, though Sign in is its cure.** `window_opens`
   turns only a missing intent file into Sign in
   (`verbs/login.rs:148-152`); an index entry with no id fails earlier,
   in `Account::uuid` (`acquisition-verbs/src/frontend.rs:766-771`), and
   is refused at the start in the words that name a login as the way on
   (`acquisition-verbs/src/ways.rs:227-229`). The clean rule would be "a
   launch refusal whose way on is a login opens on Sign in". Probably no
   real store holds such an entry. Note it, do not build it.

4. **A superseded login leaves a dead link on screen and a browser page
   that says its part is done.** If a second login starts (a terminal, or
   a second window), the first flow's listener still answers its own
   state with "The browser's part is done ... return to Acquisition"
   (`daemon/login.rs:930-937`), and the daemon then drops the code as
   stale (`daemon/login.rs:72-97`). The first window still shows its
   link and waits on the other login's result until that one ends. Two
   windows that both click Sign in do this to each other. It is harmless
   and self-inflicted. The flow number of option W is the fix.

5. **One problem, two techniques.** The deadline's sentence was made
   neutral in the daemon (`daemon/login.rs:110`); the denial's two
   sentences still name `acq auth` (`daemon/login.rs:952`, `964`) and are
   rewritten in the verbs (`verbs/login.rs:517`). Making those two
   neutral the same way ("start the login again") would mean no text of
   the login's own needs rewriting, and `login_spelled` would be left
   for what it cannot avoid: refusals and job reports that say there is
   no session. It is two strings and a golden. Optional, and in the
   spirit of the step's own decision 11.

6. **A retry of a local file costs a GGG login.** Where the files of the
   account that signed in do not open (a busy or damaged file), the note
   says to click Sign in again (`verbs/login.rs:510-512`,
   `acquisition-verbs/src/ways.rs:191-196`). That is a whole new login to
   repeat one local open. Rare enough to accept; it is root D showing
   through.

7. **The login's end does file work on the request's task, under the
   bar's lock.** `open_once`, the read-only open and the notice
   (`verbs/login.rs:392-395`, `desktop/main.rs:621-623`) run inline,
   where an ask goes to a blocking thread (`desktop/main.rs:469`). It is
   a few small opens once per login, so it is not worth a change, but it
   is the one place the bar's lock is held across disk work.

8. **A launch that is refused says so on stderr only.** After #612 the
   refusals left are rare (a name the store does not hold, an unreadable
   file), but a person who starts the window from an icon sees nothing
   happen. Outside this step; an issue for the packaged shell.

What I checked and found sound: the window makes no HTTP request and
holds no token (the daemon's flow is untouched, and no answer on the
wire carries a token, `protocol.rs:691-722`); the account is set once
and under the bar's lock; a click that is cut is still done whole
(`desktop/main.rs:542-550`); a login that is over contacts no daemon
(`verbs/login.rs:359-361`); an Update for the shown account after a
login as another is refused by id in the daemon, not sent as the other
(`acquisition-daemon/src/daemon.rs:573-579`).

## 7. What needs the owner

1. **Option W: may the login's answer carry the account's id** (and,
   separately, the flow's number)? It is the protocol. It is not needed
   to land. I would file it as a follow-up with `trigger:ruling`.
2. **Decision 12 (a half-made account opens on Sign in)**: keep as
   built (my recommendation), cut it back to the old refusal until #302,
   or let the window make the file at launch. The third changes what
   C124 means for the window, which is his to say.
3. **How many reviews the fold-in round gets.** I suggest one, read from
   `c1963d50a`, so the unreviewed answer round is covered by it.
4. For his information only: #612 makes each launch by a person with
   several accounts replace a live session with a new one. It is within
   every limit; it should be in the ruling's words.

## 8. The round, as a builder could take it

1. Record #612's ruling in `decisions/frontends.md` (its replacement of
   a live session said).
2. `Frontend::window_opens`: several accounts and none named opens on
   Sign in; its words; one golden row; one program test; the `--account`
   help and the README's window paragraph.
3. The page: the account's name in the bar from `said.account`, absent
   with none; the browser check asserts it with no account, after a
   first login, and after a login as another.
4. `verbs/login.rs`: `End::Done` holds `other: bool` in place of
   `shows`; delete `Shows`, the twins branch and `theirs`; one fixed
   clause that names no second account; regenerate the golden and read
   its diff; keep one row with two accounts under one name to pin that
   the id decides.
5. Optional, same round: the two denial sentences neutral at the source
   (blind spot 5).
6. Gate, one cold review from `c1963d50a`, land.
7. File: the id (and the flow's number) on the wire, `trigger:ruling`;
   a note on #302 that a window which writes intent ends decision 12.

## 9. What I did not do

No cargo command, no test, no `acq`. Every claim above is from reading
the code at the cited lines. The line counts for what each option
deletes are estimates from those lines, not from a build of the change.
