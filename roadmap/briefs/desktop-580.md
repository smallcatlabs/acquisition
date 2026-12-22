# desktop-580 — A refresh started elsewhere shows in the window's bar

Issue #580, step 3 of `roadmap/briefs/desktop-refresh.md` (sections 2.2,
moments 2 and 3, 2.3 and 2.4). Planner and builder: Opus.

## Goal

A person at the window sees each refresh of the account that an agent or
a terminal started, how far it is, what holds it and how it ended, with
a Stop of its own: as the window opens, once its first tab lands, at a
click of Update, and within a second while the window watches another. An
agent asking `job_status` for its apply, and a person asking `acq
status`, read how many of its requests are done, failed and waiting. A
window that watches no refresh still never keeps a daemon from its idle
exit.

## Inputs

- C232 (nothing is sent without a click), C233 (when the window asks the
  daemon), C3 (the daemon exits an hour after its last connection), C10
  (an observer never starts one), C27 (a client that goes leaves its jobs
  running), C210 (a job names its account by id).
- C46, C202 and C208 (the page draws and decides nothing; semantics live
  in Rust), C12 (a frontend's two surfaces), C53 (JSON changes are
  additive), C116 and C143 (no id, and no frontend's command, in a shared
  text), C122 and C153 (pinned once, one golden a wording), C187 (a
  script's rule is held by a browser-driven check).
- `desktop-579.md`'s decision 7: the bar shows the program's last answer
  and nothing the page remembers.
- `desktop-refresh-issues.md`, the row of #13: each refresh with its
  progress and its Stop.
- One reading's cost, in the close of `desktop-578-window` (`cc7541aba`):
  no median over 100 ms, so the design's decision 8 (counts on the wire)
  is not asked, and section 3's "no change to the protocol" stands.
- CI, `TEMPLATE.md`'s commands, at 275687d96: Gate (Linux) 50994582266,
  Gate (Windows) 50994582134 and Breakers 50994176175, each in progress.

## Decisions

1. **No request on the wire changes.** The counts are the tally the
   verbs' `reading` already makes from the job list, taken for `acq
   status` and `job_status` by the same function and the same rule (an
   `apply` past waiting whose children the daemon lists). The job's
   document gains `children`: `total`, `done`, `failed`, `cancelled`,
   `skipped`, `running`, `waiting`, and `next`, the soonest predicted
   start among them as `kind` and `starts_in_seconds`. The counts are
   flat, as a result's `children` are, under the same words. Text gains
   one line, the progress line's own.
2. **`Refreshes`, in the verbs, is every refresh a window shows**: its
   own `Round`, and those it found. A found one is a `Round` with no
   submitter's part, so its reading, end, halt and Stop are the round's.
   The program keeps the last refusal and nothing else.
3. **A look is one observation that lists the account's open `apply`
   jobs** and adds each the window does not hold. It never starts a
   daemon, and one that meets a fault adds nothing and says nothing.
   `Refreshes::read` looks where it watched an open refresh, or where the
   facts moved since it last read them; its first reading, the page's as
   the window opens, is the second case. A click on Update looks,
   whatever came of it.
4. **The facts, not the basis, are what must have moved.** The design
   says the mark. The mark also moves with a price or a policy written,
   which no daemon had a part in, so an agent pricing for an hour would
   keep an idle daemon up through an open window.
   The look is not made again after a fault, for the same reason.
5. **C233 is reworded before the code**: it says "nothing while it
   watches no refresh", and the approved design's second moment is two
   looks made while it watches none.
   Held by, in the verbs' `daemon.rs`,
   `a_daemon_exits_idle_while_a_window_that_watches_nothing_is_read` (no
   contact at any other reading, so at no idle pace), and in the desktop's
   `update.rs`, `a_window_never_clicked_reaches_no_daemon` (a look starts
   none).
6. **What only the submitter knows, and a found refresh leaves out**:
   what of the plan was already spent; what changed since the click; what
   is left. In place of "applying N requests as job J" it says "job J:
   N requests in <league>, submitted by <submitter>", which is true too
   of this window's own from before it restarted. Its progress, closures,
   faults and report are the round's sentences. After a success it says
   "left: Update says what is left in <league>", the way spelled by the
   surface, where all of it is in one league. `round.txt` holds the
   words.
7. **One answer shape**: `round` and `refused` as they are, `others`, the
   found ones' documents in the order found, and `again`, the soonest any
   open one is read, absent where none is.
8. **Stop names any refresh the window shows**; a job it does not show is
   refused and nothing is cancelled, so none of another account's.
   `POST /update/dismiss` takes an ended found one out of the bar and
   contacts nothing. Without it the one way to clear a report would send.
   An accepted Update clears them too. No timer does.
9. **The page**: the window's own round, its lines and its one button
   stay as they are. The found ones stand in a pane under them, each its
   lines and one button, Stop while open and Dismiss after, a node kept
   while its refresh is in the answer: a button rebuilt each second
   would lose the click and the focus.

## Find first

- Who reads a job's document: `git grep -n -e 'Job::Live' -e 'frontend.job(' -e ChildTally -- crates`
- What names a round or its routes: `git grep -n -e 'Round\b' -e 'update/stop' -e "said\.round" -- crates/acquisition-desktop crates/acquisition-verbs`
- The words made untrue: `git grep -n -i -e 'refresh it started' -e 'follows none' -e 'did not start' -e 'watches no refresh' -- crates/acquisition-desktop crates/acquisition-verbs README.md decisions`

## Done when

- Verbs tests over the mock (`tests/daemon.rs`): an apply submitted
  elsewhere is found at the first reading, at a click, once the facts
  move, and at the next reading while another is open, and at no reading
  otherwise; another account's never is; Stop ends it, and a job not
  shown stops nothing; dismissed or cleared by an accepted click, it is
  gone, and an open one is not dismissed.
- A daemon whose idle exit is a few seconds exits on time while a window
  that watches nothing is read again and again and intent is written.
- `round.txt` gains a found refresh open, landed and cancelled.
- A verbs test: a parent's document carries its counts, a lone job's has
  none; `CLI-REFERENCE.md` and `MCP-REFERENCE.md` regenerated, the
  first turn's bound held.
- Program tests: the answer's shape; `/update/dismiss`; a window never
  clicked starts no daemon.
- Browser checks: a found refresh's lines and button drawn, its Stop and
  Dismiss sent, its button's node kept across readings; two rows more in
  `the_bar_is_the_programs_last_answer_whichever_request_is_lost`, a lost
  Stop of a found refresh and a lost Dismiss.
- `git show --stat` of the build names no `Cargo.toml` dependency change
  and nothing under `crates/acquisition-protocol`, `-daemon`, `-client`.
- `tools/gate.sh` exits 0 on the last tree.

## Not in scope

- Sign in: #581. The pages of `acq web`: #582. #608's two failures.
- A refresh that begins and ends between two looks: the list shows what
  it landed, the bar does not show it.
- Reordering, a jobs page, a subscription, counts read from the ledger.
- The seat, the review and the close.

## Rules

`TEMPLATE.md`, and: work in the step's own worktree; no push, no close
commit, no edit of `roadmap/README.md`; `free -g` before a heavy job;
the full gate is the orchestrator's.

## Report

`TEMPLATE.md`.
