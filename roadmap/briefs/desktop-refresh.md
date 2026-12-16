# desktop-refresh — The desktop window refreshes an account

A Fable design for issue #575, slice B of
`roadmap/briefs/desktop-design.md`, revised after its review
(`roadmap/reviews/desktop-refresh-brief-4e98f8f32.md`). Nothing is
built. The first section is for the owner, the rest for the session
that writes the build briefs.

## To the owner, in plain words

**What the window will do.** It gains an Update button. A click
brings the league you are looking at up to date under your sync
policy, as `acq refresh --apply` does. A bar says how far it is, in
the terminal's sentence, and has a Stop. At the end it says what was
fetched, skipped or failed and why and, for a refresh this window
started, what changed in the account since the click and what is
left. The list redraws as each tab lands, and your pick stays. Later
steps add signing in and retire `acq web`'s pages.

**What it will not promise.** A window that knows of no refresh asks
the daemon nothing: any question, even a look, restarts the hour
after which an unused daemon exits. So a refresh your agent or your
terminal starts shows in the bar when its first tab lands, when the
window opens, or when you click Update. One waiting behind a closure
with nothing landed is not shown until then; Update shows it, with
what holds its requests. Once the bar shows one refresh, another is
found within a second.

**Why this is small.** The window starts a refresh with the function
the terminal calls, learns progress by asking once a second as the
terminal's wait and an agent's `job_status` do, and sees new items
because it already checks the store before every answer. No request
on the wire changes, no crate gains an edge, and the window holds no
token and sends nothing to GGG.

**Two things are yours before step 1**: what Update fetches, and
whether the window may replace a daemon of another build.

## 1. What exists that the refresh uses

- **The start.** `Opened::plan` and `Opened::apply_to_land`
  (`crates/acquisition-verbs/src/refresh.rs`) compile the stored
  policy for one realm and league and submit one `apply` job. A
  missing policy and a league it does not cover are refused in shared
  words. C111 (a plan spends each request once): an action is spent
  where its fetch landed after the plan was compiled or the daemon
  already holds the request; the frontend checks before it submits,
  and two applies racing both send.
- **The door.** `Frontend::human("desktop")`, built today: `connect`
  starts the `acqd` beside the program where none runs (C82, one
  installation); `observe` and `attach` never start one (C10).
- **Progress.** `jobs::wait` (`crates/acquisition-verbs/src/jobs.rs`)
  hands its caller a `Progress`: the job, its children counted by
  state, the closures that hold it.
- **The end.** `Frontend::result` answers from the job alone, from
  the daemon or the ledger on disk (C45, the ledger answers).
  `Opened::landed` adds the store's changes and what is left, and
  needs the plan and the store's status at the submit.
- **Stop.** `Frontend::cancel` takes a job's id, of any account, and
  cascades to waiting children.
- **A store that moves.** `Window::ask` checks the corpus before
  every answer and makes the next from the one it holds; every drawn
  answer carries its basis (C98, one basis per answer;
  `crates/acquisition-window/src/document.rs`).

Missing, in the verbs crate and not on the wire: one reading of
progress outside `wait`'s loop, and the sentences, which the CLI
makes. Find first:
`git grep -n 'progress_line\|children_line\|closure_words\|job_report\|changes_line\|remaining_line' -- crates/acquisition-cli/src`.

## 2. The design

### 2.1 Update starts a refresh

Update is `POST /update` under the listener's token (C138, a page
mutates only by POST). The program opens the account read-only a
second time, so no ask waits behind a daemon, compiles the policy for
the window's league, applies it, and keeps the job's id, the plan and
the store's status at the submit. The answer is the verbs' `Apply`
document. Where requests were already spent the bar says
`spent_phrase`'s words (how many were fetched since, how many wait in
which jobs) and watches only a holder the reading finds as an open
refresh of this account. Nothing promises a request is sent once.
One click is one round, as one `--apply` is.

### 2.2 What the window reads, and when

`GET /update` answers two things, named apart: **the refreshes'
status**, each watched refresh as its `Progress` and sentence or its
end's report; and **the store's mark**, the store's present basis.
C16's feed line (it says only that a basis moved) holds for the mark
alone, polled. The answer also says when to ask again: one second
while a watched refresh is open, else five, and that poll reads the
store's revisions and no daemon.

The program reads the daemon at three moments and no other:

1. a click: Stop attaches; Update opens the use door and lists the
   account's open `apply` jobs, whatever it submits;
2. as it opens, and when the mark moves while it watches no open
   refresh: one observation that lists them;
3. each second while it watches an open refresh; that reading pages
   every job newer than the oldest it watches, so a later `apply` of
   the account is in it.

C3's clock, as coded: a connection stamps the daemon's activity at
its start and its end, and the exit wants an hour since the stamp
(`git grep -n mark_activity -- crates/acquisition-daemon/src`). A
timer that looked would hold a daemon up for as long as a window is
open.

A refresh that ended stays in the bar with its report until the
person dismisses it (`POST /update/dismiss`) or clicks Update. No
timer removes it. A restarted program watches what is open then.

*A subscription is not proposed.* A person would gain under a second;
the window would hold a connection, which keeps a daemon up, and owe
a reconnect when one is replaced (#15).

*What a reading costs.* `tally` cannot ask for one parent's children:
it pages the daemon's whole list, every state and account, newest
first, 1,000 a page, until a page reaches below the parent. A reading
is every job submitted since the oldest watched parent, about 339
bytes a row (#177), and that parent's request list on its status,
about 0.5 kB a tab (#503). Step 1's close reads, on the mock at the
window's server, the time and bytes of one reading for: a parent of
1,000 children and of 3,000; a parent with one child under 5,000
newer jobs; three open parents. Over 100 ms for any, on the owner's
machine, the owner is asked for child counts on a parent's status
(decision 8). Why 100 ms: read each second it is a tenth of a core
for the hours GGG's pace makes a large refresh last (N23), and it is
the bar already set for a search (C229).

### 2.3 What it shows

Running: the terminal's sentence,
`30/112 done, 2 running, 80 waiting, next in ~343s (stash waits)`,
then each closure in the daemon status's words, so a wait reads as
GGG's pace or a closure, never a hang.

Ended: two reports, never merged.

- *What the job says*, for every refresh in the bar: its state as the
  protocol names it; how many were fetched; the skipped, counted, the
  first ten with their reason (C231, a job the stored facts made moot
  ends skipped and is no failure); the first ten failed children with
  target and error; the way on in words. The window offers Update
  again and Sign in, any other way stays words, and a Cloudflare
  block offers nothing that sends (invariant 3, the daemon's).
- *What only the window that submitted it adds*: "changed in the
  account since your click", which counts every writer's changes and
  is never called the refresh's, and what is left. A refresh started
  elsewhere, or before the program restarted, gets the first report
  and "Update shows what is left". No other frontend's submit is
  captured.

### 2.4 Stop

`POST /update/stop` names a job. The program reads it and cancels
only an open `apply` of the window's account; anything else is
refused and nothing is cancelled. A job that ended between the
drawing and the click answers its end's report, not a fault. With no
daemon, Stop starts none: the bar says so and shows what the ledger
holds. Tests: `stop_refuses_a_refresh_of_another_account` (two
accounts, the other's job still open after) and
`stop_of_a_refresh_that_just_ended_answers_its_end`.

### 2.5 The list changes under the reader

The page asks again, with no act, when the mark differs from the
basis of the answer it displays, and compares it with nothing else:
an ask that failed or was overtaken is asked again at the next poll.
One ask is in flight at a time. Step 2 builds the mark into a body
that has no basis (no league, a refused form). Rows are drawn at
the same scroll offset; the pick and its card stay. A row under the
reader's eyes moves when a tab above it changes; the first build
leaves that to a sitting.

Step 2 owes no reading of memory: the window's 40 landings at a
million items are read (`audits/corpus-layout-2026-12/STEPS.md`, "The
resident programs"). It owes one of time, with that driver
(`audits/corpus-memory-2026-12/resident.py desktop landing`) at the
owner's size: the table reads an ask after a landing at 1,072 and
2,842 ms at a million, and N23 lets 15 tabs land in ten seconds.

### 2.6 Reaching a daemon

- Only a click (Update, Sign in) starts `acqd`, in 58 ms
  (`audits/hindsight-2026-12/README.md`). No connection is held.
- A daemon of another build is decision 2. Recommended: before any
  door, the program compares the `acqd` beside it with the
  `FileIdentity` it took at its start (`same_file_as`). Changed, this
  window is from before an update: it says to close and reopen it and
  touches nothing. Unchanged, it opens the door that never replaces
  and, on a mismatch, the replacing door only where the client's
  `Verdict` has `world` and `provider` true and an `artifact` that
  does not match. Another world or provider, or a contract that
  differs over a matching artifact, is refused in the mismatch's own
  words. `Verdict` alone cannot tell an old window from an old
  daemon (both read `artifact: Different`), so the kept identity is
  the one new value. Test:
  `a_window_from_before_an_update_replaces_nothing`, staged as
  `crates/acquisition-cli/tests/daemon_observe.rs` stages `acq`: the
  sibling swapped, a daemon with an open job keeps its pid and job.
- A GUI-hosted daemon stays refused. A tree build opens the mock
  (C88). Closing the window stops nothing (C27, a client that
  disappears leaves its jobs).

### 2.7 With no login

With no account on disk the program refuses at its start, as today,
until step 4, then opens on Sign in. With an account and no session,
reading works and Update is refused `not_logged_in` in the verbs'
words. Sign in is `POST /login` over `auth_start`: the program opens
the URL in the person's own browser, as `acq auth` does; `GET /login`
reads `auth_status`; at success the verbs open the account's files
and the window stands in it. The daemon's flow does not change, the
window holds no token (invariant 5) and the navigation is the
browser's (invariant 1).

## 3. What it deliberately does not do

- No subscription, pushed feed, correlation ids or shared "resident"
  unit (C206, what a resident may keep).
- No change to the protocol, no new crate edge (C208).
- No send without a click: no timer that updates, no loop of rounds.
- No reordering, no jobs page, no logout, no account switcher,
  nothing that stops a daemon.
- No policy editor (#302), no ticked tabs.
- No league the store does not hold: a new one is `--league` at the
  launch.

## 4. The build steps

Each has a brief of its own (C174, a brief carries commands) and ends
with a seat, then the owner's sitting, in the mock world.

1. **Update, its bar, Stop and its end**, for a refresh the window
   starts. Step 1 builds the verbs' reading and sentences (the CLI
   then calls them), three routes, the bar and one script; the status
   document is a golden, the bar a browser-driven check (C187).
2. **The list changes** while a person scrolls and types.
3. **Refreshes started elsewhere**: moments 2 and 3 of section 2.2
   and the first report alone. `job_status` and `acq status` gain the
   children's counts from the same reading.
4. **Sign in**: the login's flow moves from `auth_cmd.rs` to the
   verbs, and C13's sentence that a login is made through the CLI
   gains the window.
5. **The pages retire**, after a sitting at step 3. Its brief names,
   for each test or check it deletes, what holds the property in the
   gate at that commit, or keeps it and files an issue (C154). Find
   first: `git ls-files 'crates/acquisition-cli/*web*'
   crates/acquisition-cli/tests/browser.rs`. C168 (a page
   writes intent as the verbs write it) is pinned by the pages' four
   `c168_` tests alone, and the window writes nothing: the write's
   rules stay held at the verbs; the page's half (the form names the
   revision it replaces) would stand with no page and no pin
   (decision 10).

## 5. Done when

The design is done when each disposition in
`desktop-refresh-issues.md` is acted on, and each decision is
answered before the brief that needs it: 1 and 2 before step 1's; 8
before step 3's, asked only past the threshold; 6 before step 4's; 10
before step 5's. Decisions 3, 4, 5, 7 and 9 hold up no step.

## 6. Not checked

- Nothing was run: that `apply_to_land` works over handles opened
  read-only is read from the code.
- The reading's cost is two recorded sizes, not a measurement; the
  daemon's locks around a list page were not read.
- Whether a replaced daemon's queue is taken up across a changed
  contract.
- Windows: a daemon started by a program with no console. macOS: one
  started from a window opened in the Finder, and the keychain.
- How moving rows feel; the owner's sitting at the read-only window.
