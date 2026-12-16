# desktop-refresh — the owner's decisions

Beside `desktop-refresh.md`, the design of issue #575. The design
asks for no change to the protocol, no new edge between crates and no
move of an invariant's boundary: the window sends nothing to GGG,
links no daemon and holds no token. What is left for the owner is
scope and one boundary. Two questions stand before the first build
step; each would reach him as an issue of its own, singly (C179, what
reaches him; C203, one question in plain words). Seven more follow,
one line each, in the order they will come up.

## 1. When you click Update, what should the window fetch?

**The framing.** Whatever Update means, the daemon paces it and the
rate limit is safe. The question is only what one click asks for.

**A. What your sync policy says is stale, in the league you are
looking at (recommended).** It is `acq refresh --apply` as a button.

- *At the window.* One click, and nothing fresh is fetched again. It
  needs a policy, set once at the terminal (`acq policy set`) or by
  your agent (`set_sync_policy`); with none, or in a league the
  policy does not name, the window says so in the terminal's words
  and prints the command. On a new league the first click fetches the
  tab list, and the window then says how many tabs are left for the
  next click.
- *For an agent.* Update is the act the agent already knows. Its
  `apply_plan` and your click never send the same request twice (a
  plan spends each request once), and it reads your refresh with the
  tools it has.

**B. Every tab of the league, however fresh.** It is
`acq refresh --all` as a button.

- *At the window.* No policy to set. But each tab is one request, and
  GGG allows about 30 stash fetches in five minutes (ground truth
  N23). Your Standard had 3,347 tabs on 2026-11-20 (#182): about nine
  hours a click, and every click fetches again what it fetched last
  time.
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

**Recommended: A.** It is the only one that costs no new idea and no
wasted fetch. Its price is that a person with no policy meets the
terminal once, until the policy page (#302).

**Waits on it:** step 1.

## 2. A daemon from an older build is still running when you click Update. May the window replace it?

**The framing.** This comes up only after an upgrade or a rebuild,
while the daemon of the build before is still alive: it exits by
itself an hour after its last work. Today `acq` replaces such a
daemon without asking, and your agent's server never does, because
the daemon it finds may be your run in flight.

**A. Yes, as `acq` does, with one guard (recommended).** A click
replaces an older build's daemon. The guard: a window that is itself
the older one, left open across an upgrade, replaces nothing. It says
"this window is older than the installed build; close it and open it
again".

- *At the window.* After an upgrade Update works. A refresh the old
  daemon was running gets 15 seconds to finish what is on the wire,
  and the new daemon takes up what was waiting.
- *For an agent.* A server of the older build that your harness still
  runs is refused by the new daemon until it is restarted, as when
  `acq` replaces one today.

**B. Never, as the agent's server.** The window starts a daemon only
where none runs.

- *At the window.* After an upgrade, Update is refused until the old
  daemon exits (up to an hour idle, longer if it is working) or you
  run `acq daemon stop` at a terminal. A person with no terminal
  waits.
- *For an agent.* Nothing it started is ever cut by a click.

**C. Yes, with no guard.** It is what the window's door does today
with no code written.

- *At the window.* A window left open across an upgrade restarts the
  new daemon at every click and still cannot use it.
- *For an agent.* Its run is cut each time, for nothing.

**Recommended: A.** The click is a person saying what they want,
which is the reason `acq` may replace; and the guard costs a few
lines, since the client already tells "the daemon is older" from "I
am older". `decisions/daemon.md` already says the window "spawns
`acqd` as the CLI does"; this is what that sentence means for a
program that stays open.

**Waits on it:** step 1, whose rulings commit records the spawn
policy before its code.

## The rest, one line each

3. **One round a click, or every round?** Keeping a league up to
   date is up to three rounds (the tab list, the tabs, then the pages
   of map and unique tabs). The design sends one round a click and
   says what is left; "one click runs them all" is a send with no
   click of its own, so it is yours. Asked after the first sitting.
4. **Remove `acq set-priority` and the request behind it?** The
   window's queue was to settle it (#397), and it does not reorder.
   Removing both touches 30 sites in 15 files, a wire fixture among
   them, and is a change to the protocol. Recommended: remove both.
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
   protocol, asked only if step 1's reading shows a person can feel
   the cost of counting the children by reading the job list.
9. **Update on a timer.** The C++ app has one. The design sends
   nothing without a click. Asked only if a sitting asks for it.

Not his, and told at each step's close: the "Not doing" lines and
rulings that the steps retire or reword (the GUI-hosted daemon's
pointer, the login page's line, and at the pages' retirement C139
and C191), and the issues the design closes.
