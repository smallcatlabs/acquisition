# desktop-refresh — the owner's decisions

Beside `desktop-refresh.md`, the design of issue #575, revised after
its review. The design asks for no change to the protocol, no new
edge between crates and no move of an invariant's boundary: the
window sends nothing to GGG, links no daemon and holds no token. What
is left for the owner is scope and one boundary. Two questions stand
before the first build step; each is written to be filed as an issue
of its own and read without the brief (C179, what reaches him; C203,
one question in plain words). Eight more follow, one line each.

## 1. When you click Update in the desktop window, what should it fetch?

**The framing.** The desktop window (`acq-desktop`) is to gain an
Update button. Whatever Update means, the daemon paces it and the
rate limit is kept. The question is only what one click asks for.

**A. What your sync policy says is stale, in the league you are
looking at (recommended).** It is `acq refresh --apply` as a button.

- *At the window.* One click, and what is fresh is not fetched again.
  It needs a policy, set once at the terminal (`acq policy set`) or
  by your agent (`set_sync_policy`); with none, or in a league the
  policy does not name, the window says so in the terminal's words
  and prints the command. On a new league the first click fetches the
  tab list, and the window then says how many tabs are left for the
  next click.
- *For an agent.* Update is the act the agent already knows as
  `apply_plan`. Each names what the other has already fetched or has
  waiting and sends only the rest. That check is made before the
  submit, so a click and an agent's apply made in the same moment can
  both ask for the same tab: the daemon paces both, and the cost is
  that tab's request spent twice.

**B. Every tab of the league, however fresh.** It is
`acq refresh --all` as a button.

- *At the window.* No policy to set. But each tab is one request, and
  GGG allows about 30 stash fetches in five minutes
  (`docs/design/network-ground-truth.md`, N23). Your Standard had
  3,347 tabs on 2026-11-20 (#182): about nine hours a click, and
  every click fetches again what it fetched last time.
- *For an agent.* For those hours its own fetches wait behind yours
  on the same account's limit.

**C. The tabs you tick in the window, as the C++ app's refresh
column.**

- *At the window.* Familiar to a C++ user. But the window has no
  ticks today, so this is new state in the window and a second
  meaning beside the policy, which is already the list of tabs to
  keep fresh.
- *For an agent.* It cannot see your ticks unless they are the
  policy. So the good half of this is "edit the policy from the
  window", which is #302 and comes later.

**Recommended: A.** It costs no new idea and fetches nothing fresh.
Its price is that a person with no policy meets the terminal once,
until the policy page (#302).

**Waits on it:** step 1 of the window's refresh.

## 2. After an update, a daemon of another build is still running when you click Update. May the desktop window replace it?

**The framing.** The daemon is the background program that talks to
GGG for every frontend. After you update Acquisition, the daemon of
the build before may still be alive: it exits by itself an hour after
its last use, later while it works. `acq` at the terminal replaces
such a daemon without asking. Your agent's server never does, because
the daemon it finds may be your run in flight. The window differs
from both: it stays open, so after an update the window itself can be
the old build. An old window that replaces a new daemon stops it,
starts the same one again and still cannot use it.

**What the code can tell.** The client judges a daemon on four things
(`Verdict`, `crates/acquisition-client/src/client.rs`): its world,
its provider, its contract, and whether it runs the `acqd` file
beside this program (`artifact`). Those four cannot tell "the daemon
is old" from "this window is old": in both, the daemon is not the
file beside the window. One comparison more can, and it is the one
new value in every option but C: whether the `acqd` beside the window
is still the file it was when the window opened.

**A. Yes, where the daemon is the old one; never where the window is
(recommended).** The rule a click follows, in order:

| What the window finds | The click | It says |
| --- | --- | --- |
| The `acqd` beside it is not the file it was at the window's start (`FileIdentity::same_file_as`, before any connection) | touches nothing | "Acquisition was updated since this window opened: close it and open it again" |
| A daemon of another world | replaces nothing, as every door today | the existing reason |
| A daemon on another provider | replaces nothing: the environment chooses a provider, a click does not | the client's mismatch sentence, which names both sides |
| The same `acqd` as the one beside the window, and another contract | replaces nothing: starting the same file again changes nothing | the existing words, "build or install them together" |
| Another `acqd` than the one beside the window, the rest matching | replaces it, as `acq` does | nothing; Update goes on |

- *At the window.* After an update, Update works in a window opened
  since. A window left open across the update asks once to be
  reopened and stops nothing. A refresh the old daemon was running
  gets 15 seconds to finish what is on the wire.
- *For an agent.* A click cuts its refresh only where `acq` at the
  terminal would have cut it too, and an old window never does. Its
  own server never replaces a daemon, so after an update your click
  is also what gives it a daemon it can use.
- *The test a build pins.*
  `a_window_from_before_an_update_replaces_nothing`: a window staged
  beside an `acqd` (as `crates/acquisition-cli/tests/daemon_observe.rs`
  stages `acq`), the `acqd` swapped while a daemon holds an open job;
  after the click the daemon has the same pid and the job is still
  open.

**B. Never, as the agent's server.** The window starts a daemon only
where none runs.

- *At the window.* After an update, Update is refused until the old
  daemon exits (an hour idle, longer if it works) or you run
  `acq daemon stop` at a terminal. A person with no terminal waits.
- *For an agent.* No click ever cuts what it started.

**C. Yes, on any mismatch, as `acq` does.** It is what the window's
door does today with no code written.

- *At the window.* A window left open across an update restarts the
  new daemon at every click and is refused each time.
- *For an agent.* Its refresh is cut at each such click, for nothing.

**Recommended: A.** The click is a person saying what they want,
which is why `acq` may replace; the one kept value is what makes that
reason hold for a program that stays open.

**Waits on it:** step 1, whose rulings commit records the window's
spawn policy in `decisions/daemon.md` before its code.

## The rest, one line each

3. **One round a click, or every round?** Keeping a league up to
   date is up to three rounds (the tab list, the tabs, then the pages
   of map and unique tabs). The design sends one round a click and
   says what is left; "one click runs them all" is a send with no
   click of its own, so it is yours. Asked after the first sitting.
4. **Remove `acq set-priority` and the request behind it?** The
   window's queue was to settle it (#397), and it does not reorder.
   Removing both is a change to the protocol; its sites are
   `git grep -n -i 'SetPriority\|set_priority\|set-priority' -- crates README.md CLI-REFERENCE.md MCP-REFERENCE.md`.
   Recommended: remove both.
5. **Decline the supervisor contract of #1?** Running `acqd` under
   launchd or systemd has no user now that every frontend starts a
   daemon. Recommended: a "Not doing" line until someone runs one.
6. **Signing in from the window.** You asked for it on 2026-12-12.
   Step 4 builds it, and the ruling that a login is made through the
   CLI (C13) gains "or the desktop window". Taken under your
   delegation when step 4 is briefed, unless you say otherwise.
7. **The sync policy edited in the window (#302).** You ruled on
   2026-11-20 that it becomes a page. The question left is when: it
   needs the window's first write, which is slice C's design.
8. **Child counts on a running refresh's status.** A change to the
   protocol, asked only if step 1's close reads one look at a
   refresh at over 100 ms on your machine (the brief's section 2.2
   names the inputs). The other answer is a bar that reads every five
   seconds.
9. **Update on a timer.** The C++ app has one. The design sends
   nothing without a click. Asked only if a sitting asks for it.
10. **The rule for a page that writes, once no page writes.** C168
    (a page's form names the revision it replaces) is tested only by
    `acq web`'s pages, and the window writes nothing. When the pages
    retire, keep the rule standing with no test until the window's
    first write (#302), or retire it and rule again then?
    Recommended: keep it standing. Asked before step 5's brief.

Not his, and told at each step's close: the "Not doing" lines and
rulings that the steps would retire or reword (the GUI-hosted
daemon's pointer, the login page's line, and at the pages'
retirement entries 139 and 191), and the issues the design would close.
