`74f6ec0b9..0ff551b35` (`99e70227c`, `0ff551b35`) — the brief’s done-when does not fully hold.

**Findings**

- **P1** — `crates/acquisition-desktop/src/page/update.js:66`. Update can submit a refresh for the wrong league. On a real account with two leagues, select B while A is displayed, then click Update before the league-change `/ask` returns. The selector shows B, but `Asker.address()` still returns A, so the client authorizes A’s refresh. Order Update after the pending league selection, or disable it until that selection succeeds. Pin the case by holding the `/ask` response across the click.
- **P2** — `crates/acquisition-desktop/src/page/update.js:57`. A poll already in flight can redraw stale state after Stop because both responses call `answered` unconditionally. An open GET response delivered after the terminal Stop response restores the Stop button and starts another timer. A GET delivered while Stop is pending can also re-enable the button early. This can meet an ordinary user who stops during a slow poll. Give the mutation precedence over outstanding reads and pin both response orders in the browser check.
- **P2** — `crates/acquisition-desktop/src/main.rs:484`. Stop accepts a matching job ID even after the window has observed the round’s end. A delayed client POST after a terminal GET receives 200 for an already closed round, contrary to decision 1. Require the held round to be open as well as matching. A job that ended *in the daemon* since the last reading still passes that guard and can return its end as required. This distinction matters for an occasional delayed or repeated Stop.
- **P3, shape 1** — `crates/acquisition-verbs/tests/daemon.rs:841`. The timing uses the agent frontend from `world`, so each observation skips the sibling executable identity check that the desktop performs on every reading. This affects all sixty benchmark samples. Time the observations through `Frontend::window` before using their median to decide the brief’s 100 ms question.
- **P3, shapes 1 and 3** — `README.md:124`. “Only a click reaches the daemon” also appears in `crates/acquisition-desktop/src/main.rs:22`, but every ordinary open-round poll, including a reload, observes the daemon without a click. Say that a click starts a refresh, the window contacts the daemon to follow it, and an idle window makes no contact.
- **P3, shape 3** — `decisions/frontends.md:32` and `decisions/daemon.md:31`. Both entries still say `Unbuilt (#578)`, and the frontend entry still says `Pinned: nothing yet`. This affects every agent reading those rulings. The brief explicitly assigns the registry update to the build. Record the landed tests in both entries.
- **P3, shape 10** — `crates/acquisition-desktop/tests/update.rs:101`. The route test duplicates the verbs fixture’s ordered keys and retry interval, then repeats the field-order check for the ended round. An additive document field can break the desktop test even though the adapter forwards it correctly. Keep the route assertions for job identity, repeat clicks and terminal state, and leave the document layout and timing to the verbs pin. This affects maintainers changing the document.

**Cases the brief accepts**

- The item list can remain stale after a refresh. List redrawing and the store mark belong to #579.
- The window follows only the round it started. Closing the window leaves the daemon’s job running.
- Reading cost grows with newer jobs. The brief asks for measurement and accepts the existing paging algorithm.

**What I did not check**

- Gate, tests, browser behavior and reported timings — **not verified**. The requested review was read-only.

**Nitpicks**

- The README wording, stale registry entries and duplicated fixture assertions are documentation or maintenance findings. The benchmark omission affects a decision threshold whose margin cannot be established by inspection.

**Brief changes**

- The stale-window done-when literally requests a desktop test that swaps `acqd` with a live job outstanding. The desktop test instead introduces a previously absent sibling, while the verbs test covers replacement, daemon PID and job survival. Name that division explicitly to preserve the lowest-layer pin.
- The measurement command should name `--test daemon`, as the measurement commit does.
