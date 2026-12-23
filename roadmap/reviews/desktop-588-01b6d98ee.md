01b6d98ee — The issue’s done-when holds for a refresh with work left in the current policy, but the promised recovery click does not hold in every case.

### Findings

- **P2 — `crates/acquisition-verbs/src/refreshes.rs:113–114`, shape 1.** An accepted Update can erase the stopped refresh without starting the daemon that would resume it. Take an unfinished job on disk, then change the account’s policy to include only a fresh tab. Update compiles an empty plan, `refresh.rs:926–945` returns before connecting, and the click replaces the old round and clears closed discoveries. The same applies to a refresh started elsewhere whose requests the window’s policy excludes. Preserve a usable recovery path when the new plan needs no connection, and pin that case alongside the existing restart test. A real account can meet this after a policy change or with an agent’s independent refresh. The README’s promise at `README.md:124–126` shares this cause.
- **P3 — `crates/acquisition-verbs/src/refreshes.rs:146–150`, shape 1.** Rediscovering a resumed job can turn a Dismiss press into a cancellation. If a person presses Dismiss on a stopped job and a facts change reveals its resumed job before release, `page/update.js:116–122` retains the same button and changes its label to Stop. The click handler then acts on the new open state. A press begun on Dismiss must never send a cancellation. Replace the button when its action changes or bind the action to the press. This requires a rare coincidence of a real user’s click and an external restart.

### Cases the issue accepts

- A single absence keeps the round open so a daemon replacement can finish without losing progress.
- A confirmed absence ends the window’s watch while the persisted job remains available to a later daemon.
- A daemon restarted elsewhere may remain undiscovered until facts move or a click triggers a look, as C233 limits idle observations.

### What I did not check

Execution, gate status and test results — not verified, as requested.

### Nitpicks

The Dismiss-to-Stop race is unlikely in practice, though its consequence is an unintended cancellation.

### Brief and prompt

The issue gives a proposed recovery path but no explicit done-when for an Update whose newly compiled plan has nothing to submit.
