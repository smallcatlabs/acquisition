# desktop-refresh — what each issue becomes

Beside `desktop-refresh.md`, the design of issue #575. One line of
verdict for each issue the design read, then where the three things
that waited on it land among the build steps. Nothing here is done:
a session comments on, closes or relabels an issue only after the
brief has had its review, and a close that declines a protocol change
or narrows scope follows the owner's answer where the decisions file
names one.

The one finding under all of them: the window holds no connection and
no subscription. It starts a refresh with the verbs the terminal
calls and reads progress once a second by observation. Eight of the
twelve were filed under "the subscriber and the wire", for a window
that subscribes.

## The twelve

| Issue | Verdict | The reason, in one sentence |
| --- | --- | --- |
| #1, a keeper for frontends that never spawn | **Closed**, in two parts | No frontend that never spawns is left: the window starts a daemon at a person's click, the MCP has since #458, and the window holds no connection, so it is no keeper and needs none. The supervisor contract becomes a "Not doing" line in `decisions/daemon.md` (decision 5, the owner's, since it is scope); the Windows job-object item moves to an issue of its own. |
| #2, correlation ids and multiplexed requests | **Closed** | Each reading is a connection of its own at a measured 2 to 4 ms, one reading a second, as `acq web` already does, so one request in flight on a connection (C85, the protocol's framing) is never the limit. |
| #3, `spawned_by` in `hello` and `daemon status` | **Closed** | Every job names its submitter (`desktop:<pid>`, `cli:<pid>`, `mcp:<pid>`), which answers "who started this refresh" in the bar and in `acq jobs`; nobody has needed "who started the daemon", so the field is declined until a user cannot tell. |
| #13, the queue-management UI | **Built**, smaller, by step 3 | The bar lists this account's open refreshes, each with its progress and its Stop, which is the queue a person at the window has; it does not reorder, and there is no general jobs page. |
| #14, results over a subtree | **Closed** | No frontend reads each child's result: the verbs detail the first ten failed children, and a parent's outcome counts and names the skipped (C231, a job the stored facts made moot ends skipped). What the issue found on 2026-12-15, child counts on a running parent's status, is read as a cost at step 1's close and proposed only if a person can feel it (decision 8). |
| #15, a watch that waits for the daemon to return | **Closed** | The window holds no subscription, so nothing of its waits for a daemon: each reading finds the daemon or the ledger on disk (C45, the ledger answers). The sentence the issue asked for, "this window is older than the daemon", is the guard of decision 2. `acq jobs --watch` keeps its own end. |
| #17, the structured-error taxonomy | **Closed** | The window needs the closed kinds the protocol has (`ErrorKind`, `FailureKind`) and the state `skipped`: it draws the verbs' words and reads a kind only to choose between its two buttons, Update again and Sign in. |
| #25, one change cursor over facts and intent | **Confirmed as it stands** | The window's loop compares the store's two revisions, which the basis already is (C98, one basis per answer), so it neither needs nor builds a "since" stream; the issue keeps its own trigger, an agent that shows two reads where one would do, and loses its wait on this design. |
| #100, the daemon's architecture rows | **Confirmed as it stands** | The design needs none of the five rows: the window reads the verbs' typed documents and matches no kind by its string. The `frame.rs` row is declined in "Not doing" on the grounds the issue already gives; the issue loses its wait on this design. |
| #177, two job answers still whole | **Confirmed as it stands** | The window calls neither the dashboard nor the expanded list. Its readings are one job's status, the pages down to its parent and the daemon's status; the cost that is near it is #503's, the parent's request list on every status, which step 1's close reads. |
| #182, what a finished job brought, and the pages' smaller faults | **Built in part by steps 1 to 3, closed at step 5** | Faults 5, 8 and 10 are answered at the window: the end says what was fetched and what changed in the store, the bar is read again each second, and it shows this account's refreshes alone. Faults 12 and 15 are words of pages that step 5 deletes. The other half of fault 5, a tab said by its name where the stored listing has one and not by its id, is not designed here: step 1's build brief takes it or files it. |
| #397, `set-priority` has no user | **Goes to the owner, then closed** (decision 4) | The window's queue is the consumer the owner named, and it does not reorder: `SetPriority` cannot move a refresh as a whole (a child copies its parent's priority at submit, and a running parent is refused), and a person who wants another order stops one refresh and clicks Update again, losing nothing, since a plan spends each request once (C111). |

Closed: #1, #2, #3, #14, #15, #17, and #397 after the owner's answer.
Built: #13, and #182 in part. Confirmed: #25, #100, #177.

## What else waited on the design

- **The login page** (`decisions/frontends.md`, the "Not doing" line
  that begins "A login page in the desktop window"). Step 4. It needs
  step 1's door and nothing of steps 2 and 3, so it can be pulled
  forward if the owner's sitting asks. It is a route over
  `auth_start` and `auth_status`, with nothing in the daemon's flow
  changed, as the line says. The verbs take the flow the CLI holds in
  `auth_cmd.rs`, the opening of a new account's files included, so
  one flow serves both. C13's sentence that a login is a human's act
  through the CLI gains the window (decision 6). The "Not doing" line
  is removed by the step's rulings commit.
- **A GUI-hosted daemon** (`decisions/daemon.md`, "Not doing"). It
  stays refused. The spawn policy the line asks this design to
  record is the brief's section 2.5, and it is recorded in
  `decisions/daemon.md` before step 1's code, after the owner's
  answer to decision 2: only a person's click opens the use door;
  the window's opening, its timer and its feed observe; the window
  holds no connection. The line then loses its pointer to #575.
- **The pages' retirement.** Step 5, under a brief of its own. It
  waits on the owner's sitting at step 3, where the window refreshes,
  shows the list changing and shows every refresh of the account; it
  does not wait on the login, which the pages never had. The brief
  is written in C154's form (each retirement names what now holds
  it). Its known work: `acq web` leaves the CLI, its help, the
  references and the README's tour; C139 (the web UI is a verb of the
  CLI) and C191 (`acq web` is never reshaped) retire; the listener's
  guard (C138) keeps its pin in `acquisition-loopback/tests/` and the
  browser-driven check (C187) its pin in
  `acquisition-desktop/tests/window.rs`; C168 (a page writes as the
  verbs write) loses its only holder, since no page writes until the
  window's write door is designed, and the brief says whether it
  retires or stands unpinned; #182's rest and #285 close with the
  pages, and #214 loses its items that are theirs. Saved searches and a pasted trade site search stay at the
  terminal and the agent's door, by the owner's word of 2026-12-15.

## Found on the way, and not the window's

- **An agent's one-call wait.** The parked reading list asked for it
  (`roadmap/briefs/4-full-design-prompt.md`, part 2, question 3). It
  needs no wire change either: a `job_status` that waits to a bound
  is a loop in the MCP's own process over today's requests,
  answering at the first change of the reading or at the bound. It
  is agent-facing design, a session's to take, and wants an issue of
  its own.
- **#302, the sync policy page.** Update makes it matter more: a
  person with no policy is sent to the terminal, or to their agent's
  `set_sync_policy`, until it is built. It stays where it is, behind
  the write door.
- **#503, a parent's request list on every status.** The window
  reads a parent's status once a second while it runs. Step 1's
  close gives the figure the issue's "When" asks for.
