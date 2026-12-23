`7e3cddcbe` — The fix round’s done-when is partially met. The added columns follow the league, but their ordering can still follow the previous league, and the CLI clarification remains incomplete.

### Findings

- **P2 — `crates/acquisition-window/src/window.rs:328` (shapes 3, 7).** An added column changes its reading with the league while its active sort retains the previous reading. Add Armour on PC, click its heading to sort, then switch to PoE2. The added column reads `armour`, but `Values::queried` retains `armour.q20` as a separate ordered column, undecided on PoE2 items. A sort chosen through an added filter’s heading should follow that filter across leagues or be cleared when its reading changes. Pin the transition with an active sort. An ordinary user switching games with a sorted list can encounter this through window input.
- **P3 — `crates/acquisition-cli/src/search_cmd.rs:162`, `CLI-REFERENCE.md:211`, `README.md:272` (shape 3).** “The PoE1 site's only” leaves the supported input format and target realm ambiguous, and the README still describes the trade search simply as “(PoE1)”. A reader considering `--realm poe2 --trade` with query JSON still has to infer whether it works. State explicitly that the importer accepts the PoE1 site format and that JSON can search PoE2, consistently across the three surfaces. Any user consulting the help or tour can encounter this.

### Cases the brief accepts

- Explicit quality-normalised language queries remain undecided on PoE2 items.
- An all-realms search retains the PoE1 translation.
- PoE2 trade-site URLs remain unsupported.
- Ward follows the six-filter ruling without evidence of a PoE2 item displaying Ward.
- The commit explicitly declines the earlier realm-refusal wording finding because it requires a hand-assembled client request and the offered realms remain correct.

### What I did not check

Execution, browser behaviour, test results and gate status — **not verified**, as requested.

### Nitpicks

The CLI clarification is a wording nitpick. The active-sort transition is a user-visible behaviour issue.

### Brief and prompt

The brief could specify whether a sort selected through a filter’s column follows that filter when the league changes.
