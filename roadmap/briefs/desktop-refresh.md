# desktop-refresh — The desktop window refreshes an account

A Fable design for issue #575, slice B of
`roadmap/briefs/desktop-design.md`. Nothing is built. The first
section is for the owner, the rest for the session that writes the
build briefs.

## To the owner, in plain words

**What the window will do.** It gains an Update button. A click
brings the league you are looking at up to date under your sync
policy, as `acq refresh --apply` does at the terminal. A bar says how
far it is, in the sentence the terminal prints, and has a Stop. At
the end it says what was fetched, what was skipped or failed and why,
what changed in the store and what is left. The list redraws as each
tab lands, and the item you picked stays picked. A refresh your agent
or your terminal started shows in the same bar. Later steps add
signing in at the window and retire `acq web`'s pages.

**The framing that makes this small.** The window needs nothing new
from the daemon. It starts a refresh with the function the terminal
calls. It learns progress by asking once a second, as the terminal's
wait and an agent's `job_status` do. It sees new items because it
already checks the store before every answer. So this slice changes
no request on the wire, adds no edge between crates, and puts no
token and no GGG traffic in the window.

**Two things are yours before step 1**: what Update fetches, and
whether the window may replace a daemon of an older build.

## 1. What exists that the refresh uses

- **The start.** `Opened::plan` and `Opened::apply_to_land`
  (`crates/acquisition-verbs/src/refresh.rs`) compile the stored
  policy for one realm and league and submit it as one `apply` job.
  A missing policy and a league it does not cover are refused in
  shared words; "nothing to do" and "held by job N" send nothing
  (C111, a request is spent once).
- **The door.** The window already builds `Frontend::human("desktop")`.
  Its `connect` starts the `acqd` beside the program where none runs
  (C82, one installation); `observe` never starts one (C10, an
  observer never spawns).
- **Progress.** `jobs::wait` (`crates/acquisition-verbs/src/jobs.rs`)
  reads a job every 500 ms and hands its caller a `Progress`: the
  job, its children counted by state, the closures that hold it.
- **The end.** `Opened::landed`: the result, the first ten failed
  children, the way on, the store's changes since the submit, and
  what a plan compiled now would fetch.
- **Stop, and no daemon.** `Frontend::cancel` cascades to waiting
  children. `Frontend::job` and `Frontend::result` answer from the
  ledger on disk where no daemon runs (C45, the ledger answers).
- **A store that moves.** `Window::ask` checks the corpus before every
  answer and makes the next from the one it holds (C98, one basis per
  answer): 5.6 ms a landed tab at 44,000 items, 12.8 ms at 113,000
  (`audits/hindsight-2026-12/ASK-TIMES.md`). The pick is an item's
  id, and a page lets its rows go when the list's key changes.

Three things are missing, all in the verbs crate and none on the
wire: one reading of progress without the wait's loop (`tally` and
`closures_over` are private to `wait`); the end without the wait; and
the sentences. The progress line, the end's report, the store's
changes and what is left are made in the CLI crate (28 sites in
`jobs_cmd.rs`, `plan_cmd.rs` and `daemon_cmd.rs`).

## 2. The design

### 2.1 Update starts a refresh

Update stands in the window's bar where the window stands in a
league. It is `POST /update` under the listener's token (C138, a page
mutates only by POST). The program opens the account read-only a
second time, so no ask waits behind a daemon, compiles the policy for
that league, applies it, and keeps the job's id, the plan and the
store's status at the submit. The answer is the verbs' `Apply`
document: submitted, with its count of requests; nothing to do; or
every request already held, naming the job that holds them, which the
bar then shows. A refusal is the verbs' words. The job's submitter
is `desktop:<pid>`, so `acq jobs` and an agent's `list_jobs` name it.

One click is one round, as one `--apply` is: the end says what is
left, and the next click fetches it.

### 2.2 How the window learns progress

`GET /update` is the window's one feed. It answers the account's
refreshes that are open or just ended, each as a `Progress` and its
sentence; a mark of the store, opaque to the page (the two revisions
a basis is made of); and when to ask again: one second while a
refresh is open, five otherwise. The page
draws the sentences, asks `/ask` again where the mark differs from
the last it saw, and sets one timer. C16's feed line (it says only
that a basis moved) holds as written; the line is polled. Each
reading is its own observation of the job, its children and the
daemon's status, and no connection is held.

*A subscription is not proposed.* The protocol has one (C8, job
events on the socket). A person would gain at most a second. The
window would take on a held connection, which keeps a daemon from
its idle exit, and a reconnect when the daemon is replaced (#15).

*What may be real.* A reading of a parent with N children pages N
rows of the list (about 339 bytes a row, #177), and the parent's
status carries its request list whole (about 0.5 kB a tab, #503): at
3,000 tabs, about 2.5 MB of JSON a second. The terminal reads twice
as often today. Step 1 reads the cost on the mock. If a person can
feel it, the one addition is child counts on a parent's status, a
change to the protocol and the owner's.

### 2.3 What it shows

While a refresh runs: the terminal's sentence, and Stop.
`30/112 done, 2 running, 80 waiting, next in ~343s (stash waits)`,
then each closure in the daemon status's words, so a long wait reads
as GGG's pace or a closure, never as a hang.

At its end, in the states the protocol names. *Done*: how many were
fetched; how many were skipped and which, with the reason (C231, a
job the stored facts made moot ends skipped and is no failure); what
changed in the store; what is left, with Update again. *Failed*: the
failure's kind in its shared words, the first ten failed children
each with its target and error, and the way on in words. The window
offers the two ways it has, Update again and Sign in; any other stays
words. A Cloudflare block offers nothing that sends (invariant 3,
the daemon's to hold). *Cancelled*: what landed before the stop.

### 2.4 The list changes under the reader

When the mark moves, the page asks again with no act. The window
answers at the new basis, the page draws the new rows at the same
scroll offset, and the pick and its card stay. An agent's price write
moves the mark too, so the window shows it within five seconds.

A display must judge one thing: a row under the reader's eyes moves
when a tab above it gains or loses items. The first build leaves it.
If a sitting finds it bad, the choices are a line that says "3 tabs
changed" with a Show, or a view anchored on its first row.

As it opens, and the first time the mark moves with no refresh
known, the program observes the daemon once and adopts the account's
open `apply` jobs: a refresh the terminal or an agent started shows
from its first landed tab.

### 2.5 Reaching a daemon, and what starts one

- Only a person's click (Update, Sign in) opens the use door, which
  starts `acqd` where none runs. The window's opening, its timer and
  its feed never start one.
- The window holds no connection, so an open window keeps no daemon
  from its idle exit (C3: an hour after its last connection or job).
  The next click starts one in 58 ms
  (`audits/hindsight-2026-12/README.md`).
- A daemon of another build is the second decision. Recommended:
  replaced at a click, as `acq` replaces one, with one guard. Where
  the daemon running is the file beside the window and still not the
  window's, the window is the older one: it says to close and reopen
  it, and touches nothing. The client's `Verdict` already tells the
  two apart (`artifact`, `contract`).
- A GUI-hosted daemon stays refused. A build from the tree opens the
  mock (C88); a live Update from a tree build is a live run.
- Closing the window stops nothing (C27, a client that disappears
  leaves its jobs); reopening adopts the job.

### 2.6 With no login

- *No account on disk.* Until step 4 the program refuses at its
  start, as today, with the terminal's command. After it, the window
  opens on Sign in.
- *An account, and no session.* Reading works. Update is refused
  `not_logged_in` in the verbs' words: the terminal's command until
  step 4, then the Sign in button.
- *Sign in.* `POST /login` opens the use door and asks `auth_start`.
  The program opens the URL it answers in the person's own browser,
  as `acq auth` does, never in the app window's throwaway profile.
  `GET /login` reads `auth_status`. At success the verbs open the
  account's files once, and a window that had no account stands in
  it; a window's account changes in no other way. The daemon's flow
  does not change, the window holds no token (invariant 5), and the
  navigation is the browser's (invariant 1).

## 3. What it deliberately does not do

- No subscription, no pushed feed, no correlation ids, no shared
  "resident" unit in the verbs: the window keeps its corpus by its
  own rules (C206, what a resident may keep).
- No change to the protocol and no new crate edge: the window's
  rules still link the search and the store alone (C208).
- No send without a click: no timer that updates, no loop of rounds.
- No reordering of the queue, no general jobs page, no logout, no
  account switcher, nothing that stops a daemon.
- No policy editor (#302 holds it), no ticked tabs: `acq policy set`
  or the agent's `set_sync_policy`.
- No league in the window's list that the store does not hold: a new
  league is stood in with `--league` at the launch.

## 4. The build steps, in order

Each ends with a seat at the window, then the owner's sitting, in the
mock world.

1. **Update, its progress, Stop and its end.** A person clicks
   Update, watches the bar, stops it or reads its end. Touches the
   verbs (the progress reading, the end without the wait, the
   sentences moved from the CLI, which then calls them) and the
   desktop program (two routes, the bar, one script); the feed's
   document is a golden, the bar a browser-driven check (C187). Its
   close gives a reading's cost at 1,000 and 3,000 tabs.
2. **The list changes.** A person watches items arrive while
   scrolling and typing. Touches the desktop program alone.
3. **Every refresh of the account.** A person sees a refresh the
   terminal or an agent started, and one that outlived the window. An
   agent's `job_status` and `acq status` gain the children's counts
   from the same reading. Touches the verbs and the three adapters.
4. **Sign in.** A person with no terminal signs in from the window.
   Touches the verbs (the login's flow, moved from `auth_cmd.rs`),
   the desktop program (its account from none to one) and C13's
   sentence that a login is made through the CLI.
5. **The pages retire.** `acq web` is gone, under a brief of its own
   in C154's form (each retirement names what now holds it): 12,349
   lines under `crates/acquisition-cli/src/web/`, 10,821 of tests and
   864 KB of goldens. It waits on a sitting at step 3, not on step 4.

## 5. Not checked

- Nothing was run: that `apply_to_land` works over handles opened
  read-only is read from the code.
- The reading's cost is computed from two recorded sizes, not
  measured; the daemon's locks around a list page were not read.
- The `skipped` build (#559) is uncommitted: C231 was read, its new
  fields were not.
- Windows: a daemon started by a program with no console. macOS: a
  daemon started from a window opened in the Finder, and the keychain.
- How moving rows feel; the owner's sitting at the read-only window.
- Of the parked reading lists, `GUI-NOTES.md` and
  `p82-held-corpus.md` were not read.
