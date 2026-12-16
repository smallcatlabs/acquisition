`255b91e1f` — The round and golden requirements are present, and the diff stays within the permitted crates. The stale-window guarantee does not fully hold.

**Findings**

- **P2 · [frontend.rs:367](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-verbs/src/frontend.rs:367) · Shape 7.** A click checks the installed `acqd` twice: `same_build()` can see file A, then the client can see file B when it judges the running daemon’s `hello`. If an installer replaces A with B between those reads while daemon A has a job open, the interactive client can stop A as a mismatch. The replacement decision must use a sibling identity that also passed the window’s check. This affects a real account when a click overlaps an update in that short interval.
- **P3 · [frontend.rs:76](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-verbs/src/frontend.rs:76).** `.ok()` treats an unreadable executable as absent. On Unix, a window opened beside an execute-only `acqd` records `None`. Replacing it with another execute-only build yields `None` again, so the stale window proceeds to contact the daemon. Permit the double-absence exception only for a genuinely missing sibling, and preserve identification errors. This requires unusual local installation permissions.
- **P3 · [daemon.rs:1415](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-verbs/tests/daemon.rs:1415) · Shape 2.** The fresh-window test connects to an already compatible daemon, so changing the window to the agent policy would leave it green. Exercise a fresh window against a same-world daemon that requires replacement, where the two policies give different answers. The gap is in the test for an ordinary post-update click.
- **P3 · [daemon.rs:1248](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-verbs/tests/daemon.rs:1248).** An inherited `ACQUISITION_TEST_OWN_INSTALLATION` value, even an empty one, skips the scratch copy and lets `Update::made()` rename the shared build’s sibling. A panic before `undo()` leaves later tests looking at the placeholder. Verify that the running executable is inside the specific scratch installation before renaming anything. This requires a hand-set test environment.

**Cases the brief accepts**

- Reinstalling identical bytes as a different file costs one reopen.
- A genuinely missing sibling at both checks delegates to the ordinary door.
- After an update, the round ends locally and the daemon keeps its job. The stale window does not consult the ledger for the outcome.
- Desktop click wiring and its end-to-end process test belong to the following brief.

**Not verified:** Gate status and runtime test results. The review was read-only.

**Nitpicks:** The inherited-marker case is test-only. The execute-only installation is rare but can affect a running daemon.

**Brief feedback:** The brief prescribes a check at call entry while promising protection through daemon replacement. It should explicitly settle what happens when the installer changes the sibling during the call.
