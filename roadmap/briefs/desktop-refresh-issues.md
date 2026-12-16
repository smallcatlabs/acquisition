# desktop-refresh — what each issue becomes

Beside `desktop-refresh.md`, the design of issue #575, revised after
its review. One line of verdict for each issue the design read, then
where the three things that waited on it land among the build steps.
Nothing here is done. Three words say the stage: an issue *would
close* (a session closes it after the review, and after the owner's
answer where the decisions file names one), a step *builds* what is
not built, and an issue *stays open* with what it loses.

The one finding under all of them: the window holds no connection and
no subscription. It starts a refresh with the verbs the terminal
calls, reads progress once a second by observation while a refresh is
open, and asks the daemon nothing while none is. Eight of the twelve
were filed under "the subscriber and the wire", for a window that
subscribes.

## The twelve

| Issue | Verdict | The reason, in one sentence |
| --- | --- | --- |
| #1, a keeper for frontends that never spawn | **Would close**, in two parts | No frontend that never spawns is left: the window starts a daemon at a person's click, the MCP has since #458, and the window holds no connection and makes none while it watches no refresh, so it is no keeper and needs none. The supervisor contract becomes a "Not doing" line in `decisions/daemon.md` (decision 5, the owner's, since it is scope); the Windows job-object item moves to an issue of its own. |
| #2, correlation ids and multiplexed requests | **Would close** | Each reading is a connection of its own at a measured 2 to 4 ms, one a second while a refresh is open, so one request in flight on a connection (C85, the protocol's framing) is never the limit. |
| #3, `spawned_by` in `hello` and `daemon status` | **Would close** | Every job names its submitter (`desktop:<pid>`, `cli:<pid>`, `mcp:<pid>`), which answers "who started this refresh" in the bar and in `acq jobs`; nobody has needed "who started the daemon", so the field is declined until a user cannot tell. |
| #13, the queue-management UI | **Step 3 builds it**, smaller; it would close at that step's close | The bar lists the refreshes of this account that the window watches, each with its progress and its Stop, which is the queue a person at the window has; it does not reorder, there is no general jobs page, and a refresh started elsewhere joins the bar at the moments the brief's section 2.2 names, not at once. |
| #14, results over a subtree | **Would close** | No frontend reads each child's result: the verbs detail the first ten failed children, and a parent's outcome counts and names the skipped (C231, a job the stored facts made moot ends skipped). What the issue found on 2026-12-15, child counts on a running parent's status, is read as a cost at step 1's close and put to the owner only if one reading passes 100 ms (decision 8). |
| #15, a watch that waits for the daemon to return | **Would close** | The window holds no subscription, so nothing of its waits for a daemon: each reading finds the daemon or the ledger on disk (C45, the ledger answers). The sentence the issue asked for, "this window is older than the daemon", is the first row of decision 2's rule: the window is from before an update where the `acqd` beside it is no longer the file it was at the window's start. `acq jobs --watch` keeps its own end. |
| #17, the structured-error taxonomy | **Would close** | The window needs the closed kinds the protocol has (`ErrorKind`, `FailureKind`) and the state `skipped`: it draws the verbs' words and reads a kind only to choose between its two buttons, Update again and Sign in. |
| #25, one change cursor over facts and intent | **Stays open** | The page compares the store's mark with the basis of the answer it displays (C98, one basis per answer), so it neither needs nor builds a "since" stream; the issue keeps its own trigger, an agent that shows two reads where one would do, and loses its wait on this design. |
| #100, the daemon's architecture rows | **Stays open** | The design needs none of the five rows: the window reads the verbs' typed documents and matches no kind by its string. The `frame.rs` row is declined in "Not doing" on the grounds the issue already gives; the issue loses its wait on this design. |
| #177, two job answers still whole | **Stays open** | The window calls neither the dashboard nor the expanded list. A reading is the watched jobs' status, the daemon's status and the list's pages down to the oldest watched parent, which is every job submitted since it and not its children alone (`tally` in `crates/acquisition-verbs/src/jobs.rs`); step 1's close reads that cost on named inputs, #503's among them (the parent's request list on every status). |
| #182, what a finished job brought, and the pages' smaller faults | **Steps 1 to 3 build part of it; it would close at step 5** | Faults 5, 8 and 10 are answered at the window: the end says what the job fetched, skipped and failed, and for a refresh the window itself submitted what changed in the account since the click; the bar is read again each second; and it shows this account's refreshes alone. Faults 12 and 15 are words of pages that step 5 deletes. The other half of fault 5, a tab said by its name where the stored listing has one and not by its id, is not designed here: step 1's build brief takes it or files it. |
| #397, `set-priority` has no user | **Goes to the owner, then would close** (decision 4) | The window's queue is the consumer the owner named, and it does not reorder: `SetPriority` cannot move a refresh as a whole (a child copies its parent's priority at submit, and a running parent is refused), and a person who wants another order stops one refresh and clicks Update again; that click names what has been fetched since and sends the rest (C111, a plan spends each request once, checked before the submit). |

Would close: #1, #2, #3, #14, #15, #17, and #397 after the owner's
answer. A step builds: #13 (step 3), and #182 in part (steps 1 to 3).
Stays open: #25, #100, #177.

## Closed before this design

Issue #575 names two more, and both are closed.

- **#32, the incremental corpus.** Closed 2026-12-03 as built: a
  holder makes its next corpus from the one it holds, 5.6 ms a landed
  tab against 814 (`audits/hindsight-2026-12/ASK-TIMES.md`). The
  window's holder is that one, so the list changing under the reader
  (step 2) builds no corpus work.
- **#95, `acq-mcp`'s size growing with each corpus reload.** Closed 2026-12-13
  with its cause found and the fix measured
  (`audits/corpus-layout-2026-12/README.md`). What it left for this
  design, the window's memory under repeated landings, has since
  been read on the window itself: 40 landings at a million items
  (`audits/corpus-layout-2026-12/STEPS.md`, "The resident programs").
  So step 2 owes no reading of memory. It owes one of time at the
  owner's size with the same driver
  (`audits/corpus-memory-2026-12/resident.py`, `desktop landing`),
  because that table reads the
  window's ask after a landing at 1,072 and 2,842 ms at a million and
  GGG's limit lets 15 tabs land in ten seconds (N23).

Of the parked reading lists, `roadmap/GUI-NOTES.md` section 5 (the
live results loop) proposed a subscription beside a one-second poll
of the store's revision; the design keeps the poll alone, and the
whole reload per landed tab that section feared is what #32 removed.
`roadmap/briefs/p82-held-corpus.md` is the holder the window already
uses, keyed on the store's revisions and never on time.

## What else waited on the design

- **The login page** (`decisions/frontends.md`, the "Not doing" line
  that begins "A login page in the desktop window"). Step 4. It needs
  step 1's door and nothing of steps 2 and 3, so it can be pulled
  forward if the owner's sitting asks. It is a route over
  `auth_start` and `auth_status`, with nothing in the daemon's flow
  changed, as the line says. The verbs take the flow the CLI holds in
  `auth_cmd.rs`, the opening of a new account's files included, so
  one flow serves both. C13's sentence that a login is a human's act
  through the CLI gains the window (decision 6). The step's rulings
  commit would remove the "Not doing" line.
- **A GUI-hosted daemon** (`decisions/daemon.md`, "Not doing"). It
  stays refused. The spawn policy the line asks this design to
  record is the brief's sections 2.2 and 2.6, and it is recorded in
  `decisions/daemon.md` before step 1's code, after the owner's
  answer to decision 2: only a person's click opens the use door;
  the window's opening and a moved mark observe once; a window that
  watches no open refresh makes no connection, so it never keeps a
  daemon from its idle exit (C3: any connection restarts the hour).
  The line then loses its pointer to #575.
- **The pages' retirement.** Step 5, under a brief of its own. It
  waits on the owner's sitting at step 3, where the window refreshes,
  shows the list changing and shows every refresh of the account; it
  does not wait on the login, which the pages never had. The brief
  is written in C154's form: for each test or check it deletes it
  names what holds the property in the gate at that commit, or it
  keeps the check and files an issue. Its known work: `acq web` leaves the CLI, its help, the
  references and the README's tour; C139 (the web UI is a verb of the
  CLI) and C191 (`acq web` is never reshaped) retire; the listener's
  guard (C138) keeps its pin in `acquisition-loopback/tests/` and the
  browser-driven check (C187) its pin in
  `acquisition-desktop/tests/window.rs`; C168 (a page writes as the
  verbs write) is pinned by the pages' four `c168_` tests alone and
  the window writes nothing, so the write's own rules stay held at
  the verbs (`crates/acquisition-verbs/tests/documents.rs`) and the
  page's half, a form that names the revision it replaces, would
  stand with no page and no pin: whether it stands or retires is the
  owner's (decision 10); #182's rest and #285 close with the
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
- **A refresh held behind a closure, started elsewhere.** The window
  does not show it until its first tab lands, the window opens or a
  person clicks Update (the brief's "What it will not promise"). If a
  sitting finds that a fault, it is an issue of its own: the answers
  are a wire change or a connection that keeps a daemon up, both the
  owner's.
