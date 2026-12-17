I am a Claude model, the same family as the author of this commit (Claude Fable 5.2).

- **4036774d5** (the fix round answering `roadmap/reviews/pacing-3-e0f1fbc6.md` for `roadmap/briefs/pacing-3.md`, #594): the done-when holds as committed. Of the six findings, 2, 3, 5 and 6 are fixed and pinned. Finding 1 is fixed by its minimum rule: the comment now cites #601 and no longer tells the story. Its "better still" option is named as not taken, with a reason. Finding 4 is fixed for C219, and C222 and C223 are named as not taken. The reason given for not taking C222 is weaker than stated (finding 1 below). The gate's green and the hand-bug results in the message are not verified.

## Findings

1. **P3 — `decisions/network.md`, C222's Pinned, and `crates/acquisition-pacing/tests/sim/mod.rs:17` and `:483`. The reason for not taking C222 is partly wrong, and the gap the review named is still open.** (Shapes 3 and 7.)
   - **The reason given.** Finding 4 is not taken for C222 because "which holder gives way is not chosen in this round".
   - **Why that is partly wrong.** The entry rule (`tools/bothy.py`, rule 7: "Past three holders, keep a structural check, then the test at the lowest crate that holds the property, then a test whose name carries the id") does rank them. The simulation's spacing and one-send-a-lane checkers state C222's first sentence, and they sit in the pacing crate, below the daemon. So they outrank the daemon's `c222_` tests. The only thing the rule leaves open is which of `spec.rs` and `bearer.rs` gives way.
   - **What a reader of C222 still meets.** `bothy show C222` lists the places in code that cite the id, and the simulation is not among them. Its spacing checker cites "invariant 1" (`mod.rs:17`, `:483`). Its one-send-a-lane checker cites only C219. So `show C222` reaches `timeline.rs:251`, and nothing points to the simulation.
   - **A fix that needs no Pinned slot.** Cite C222 beside "invariant 1" at the spacing checker, and beside C219 at the one-send-a-lane checker. `show` then lists them.
   - **Not affected: C223.** The simulation already cites it at `mod.rs:138`, so that half of the not-taken reason stands.
   - **Who meets it.** Words only: a reader looking for what holds C222.

2. **P3 — commit message, finding 2: "the first policy's window is full from its report at 3,400 ms to its next start at 13,500 ms". This is true in the limiter's reckoning, not the server's.** (Shape 1.)
   - **The counterexample.** The golden's p0 row is "the server's own count as each column starts". It drops to 3 at column 44 (11,000 ms) and to `_` at 13,250 ms.
   - **What the timeline actually needs.** The test only needs p0 full at 5,000 ms, and it is (column 20 is `#`). It holds the C219 hold (13,500) separately.
   - **Rule a fix must hold.** Say "the limiter holds it full (C219)", or "the server's window is full at 5 s". This lives in a commit message, so it is a note for the record and needs no edit.
   - **Who meets it.** Words only.

3. **P3 — `crates/acquisition-pacing/tests/sim/seeds.rs:47`: `panic!("{name}={value} is no number")`.** (Shapes 3 and 4.)
   - **What is wrong.** This is the sibling refusal in the same entry point as the `SIM_SEEDS=0` fix. It says what is wrong and not what to give.
   - **Failing input.** `SIM_SEEDS=ten` or `SIM_FROM=-1`.
   - **Rule a fix must hold.** Name the variable and what it takes, as the new `SIM_SEEDS=0` refusal does: a whole number, 0 or more for `SIM_FROM`, 1 or more for `SIM_SEEDS`.
   - **Who meets it.** Only a person typing it. The weekly workflow sets both variables numerically.

## Cases the brief accepts

- **The ladder's fault (#601) left unfixed**, and the simulation's stand-in closing the lane the limiter names, read at each start, unlike the daemon's `Closure::over`. The brief's "Not in scope: … the ladder" accepts it. The commit's reason for keeping no failing mode is sound in kind: the fault is the daemon's, and the simulation is the limiter's spec. One cost the message leaves unsaid: the simulation's "refused" checker now cannot draw the 429s that #601 lets the daemon draw. So nothing in the suite records the fault until the ladder's own test does. #593 is held the other way, by `the_mixed_scope_defect_is_on_record`, but #593 is the pacing crate's own fault. The difference is defensible.
- **C223's Pinned unchanged.** The Pinned is at three files, and the simulation and a timeline already cite C223 (`mod.rs:138`, `timeline.rs:334`), so `show` reaches them.

## Checked and found holding

- **The golden, column by column (250 ms a column; 300 ms up, 300 ms down, 100 ms body).**
  - The list GETs start at 700, 1,400, 2,100, 2,800 and 13,500.
  - `tab`'s HEAD starts at 5,000 and its GET at 5,700.
  - The answers come at columns 2, 5, 8, 10, 13, 22, 25 and 56.
  - The p0 4/10s row matches each GET being counted at its start plus 300 and expiring 10 s later.
  - Every assertion in `a_loosened_limit_and_a_second_policy_start_with_no_wait` agrees with the picture. The golden is new and explained by the test (shape 9).
- **What the timeline tells apart.** Before the reshape, GET1's report (1 of 2) put the old definition in the limiter. So the 2,100 ms start does discriminate a "keep the stricter" bug: 2 of the old 2 would hold to 12,100. The two `tab` assertions together catch both forms of the cross-policy `wait_for` bug the message names.
- **The corrected retirement lines** name a holder that runs in the gate (`--test main`). Each holder asserts an exact start where X asserted zero, and it asserts p0's wait (`at[7]`) where n6_n7 asserted the first policy waits. Each Y holds at least what its X held (shape 10).
- **`spec.rs`'s test count is 63**, as the message's census says. The two rows it names as reading a limiter without driving a choke point do judge `Verdict::of` and `classify_response`, which are the daemon's and not the pacing crate's.
- **C219's Pinned** names three files, and its named tests exist (`timeline.rs:245`, `:302`).
- **The `.cargo/mutants.toml` sentence** now names the pacing crate's kept seeds and timelines.
- **No history in code** beyond an issue number (shape 11).

## What I did not check, and why

- The gate's result, the hand-bug runs (seed 29, the 13,500 and 13,700 starts, the daemon test that runs to two minutes), and "shown by running it" for `SIM_SEEDS=0` are execution claims: not verified.
- I could not read #601 itself, so I did not check that it carries seed 985 and the change that shows the fault. I had its title and labels only.
- I did not re-run the census of `spec.rs`'s 34 other rows test by test. I counted the tests and read the two rows the message singles out.

## Nitpicks for cases unlikely in practice

All three findings: two are words only, and finding 3 needs a person to type a bad value.

## About the brief, the plan or this prompt

- The entry rule's rule 7 ranks holders past three only by kind. It does not say which of two same-kind holders gives way, and that gap is what the commit's not-taken reason leaned on. One clause there would settle it, for example "the one in the higher crate, then the later-named".
