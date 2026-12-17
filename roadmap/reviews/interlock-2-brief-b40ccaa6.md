Reviewed by a model of the author's family (Claude Opus), no outside reviewer being installed (C177).

- `roadmap/briefs/interlock-2.md` at `b40ccaa6b`: a builder could not start from it as it stands. Four things stop it. Its search cannot fork a state that holds `interlock-1`'s non-`Clone` permits. Its worlds cannot have periods "a few ticks" long. Its world 4 makes "no counterexample" unmeetable under the design's rule 6. And its weekly run lies outside the one directory it may touch.

## Findings

1. **Goal and decision 4, world 4: the property cannot hold under rule 6 as written.** Changes what gets built.
   - World 4 is "a route no report has named, beside a learned one that shares its counter". The goal forbids a send "that shared a counter with an unanswered one" or "that the model refuses".
   - Rule 6 lets a greedy client send a counted GET on the unnamed route while the learned route's send is unanswered, or while its window is full. The rule requires only that the GET be alone on its route.
   - The search finds that in a handful of ticks, so "the whole search ends with no counterexample" cannot be met by a correct interlock.
   - Smallest change: state the lane property as invariant 1 states it ("known to count": a counter a report had named to the interlock when the send started). Name the discovery overlap as the one excused refusal. Or wait for the design to take its review's finding 1.

2. **Decisions, decision 1: a DFS with a visited set over the model's state and the interlock's must also fork and hash the sends in flight, which are `interlock-1`'s `Permit`s.** Changes what gets built.
   - `Permit` is neither `Clone` nor `Hash`, and `ended` takes it by value. Without one of the two changes below, each branch of decision 3's fates must replay its path from the root, and the visited set cannot key on what is in flight.
   - The prototype's search worked because its ids were `u64`.
   - Smallest change, settled in `interlock-1`'s interface before this brief is launched: a test-facing `fork`, or a `Permit` that is an id with `Clone + Eq + Hash`. This brief's reader may not open the body to find out which.

3. **Decisions, decision 4 ("periods are a few ticks"), and decision 1 (ticks of 100 ms): GGG's grammar states periods and restrictions in whole seconds, and the design's literals are 200 ms, 100 ms and 60 s.** Changes what gets built.
   - The model speaks header strings (pacing-2, decision 3), so the shortest period is 1 s, which is 10 ticks.
   - The prototype reached 12 to 16 ticks in 134 s on three simpler worlds, and "barely sees one expiry" (`poc-kernel.md` section 8.4). Several expiries means 30 ticks or more, across six worlds with remaps and restrictions.
   - Rule 6's 60 s is 600 ticks, so the bound the prototype's hole 1 was about is outside every horizon.
   - Smallest change, either of:
     - let a world's model speak in ticks with a test-only unit, and make the interlock's three literals constants the search may scale;
     - name the horizon per world and list rule 6's 60 s, and restrictions longer than the horizon, as what the cut leaves out.

4. **Decisions, decision 6 ("weekly"), and the done-when "the commit touches only `crates/acquisition-pacing/tests/`": a weekly run is a line in `.github/workflows/weekly.yml`, which lies outside that directory.** Changes what gets built.
   - Smallest change: allow that file's one step, or drop "weekly" and leave the run on request.

5. **Done when: "a counterexample prints the shortest trace found".** Wording.
   - A depth-first search (decision 1) does not find the shortest trace.
   - Say "the trace found", or name iterative deepening.

6. **Done when: two lines disagree on whether the step can close with a fault found.** Wording.
   - "The whole search ends with no counterexample" requires none.
   - "A fault it finds in the interlock is reported with its trace, and fixed in a commit of its own" allows one.
   - Say which closes the step: for example, the step closes with the trace committed as an ignored test and an issue filed, and the first line moves to the fixing commit.

7. **Find first, and "What you read": `grep -n -B6 -E '^\s*pub '` both shows too much and too little.**
   - Too much: `-B6` prints the six lines before each public item, and those include the end of the previous body. The step's blindness is broken by its own command.
   - Too little: it prints nothing after the item's first line, so a signature split over lines loses its return type (`start`'s `-> Result<Permit, No>` in `interlock-1`'s sketch). It also cuts any doc comment longer than six lines.
   - Smallest change: `cargo doc -p acquisition-pacing --no-deps` read as HTML, or a grep that prints each doc comment and the signature up to its `{` or `;`.
   - Wording.

8. **Decisions, decision 2 ("counted or not"): the brief does not say which method the model receives for each.** Changes what gets built.
   - pacing-2's model takes `Method::Head`, `Get` or `Post`. An uncounted start answered as a GET breaks the window, and one on league is counted (N39).
   - Smallest change: an uncounted permit is a HEAD to the model, and a counted one is a GET (a POST for the token route, if a world has one). A lie about `counted` is not "every caller" here, and the brief should say so.

9. **Decisions, decision 5: "the search finds each [bug], or the bug is shown to change nothing the model can see".** Wording.
   - The goal says "Bugs put into the interlock are each found by it within seconds". The two do not agree on what a surviving bug means, or on the time.
   - Name the bound once: per bug, the states and seconds the table gives.

10. **Not in scope is missing:**
    - a change to `interlock-1`'s interface, which finding 2 will tempt and which is that step's to make;
    - a change to the model's tick or unit, which finding 3 will tempt and which is pacing-2's.
    
    Wording.

## What I did not check

- `crates/acquisition-pacing` does not exist at `b40ccaa6b`. I could not run either find-first command against it, nor confirm that pacing-2's `Server` is `Hash` as its brief requires.
- I did not estimate the state counts for the six worlds beyond the prototype's figures.

## Form and prompt

- The brief depends on `interlock-1`'s interface, and its author may not read that interface's body. A defect in the interface (finding 2) therefore cannot be found by this step's builder, only by a reviewer of both. The prompt's "each on its own" order hides that dependency unless the reviewer reads `interlock-1` first.
