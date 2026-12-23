`375e76a71` — The fix round’s done-when is partially met. Both previous findings are addressed, but the sort fix also changes explicit query columns.

### Findings

- **P2 — `crates/acquisition-window/src/state.rs:284`, `crates/acquisition-window/src/columns.rs:360` (shape 1).** The realm conversion treats every sort matching a filter’s canonical value as a filter sort, including a column supplied by an explicit language query. In PoE2, enter `armour>=1 or armour.q20>=1` and click the `armour.q20` heading. The query contributes both columns, but the sort becomes `armour` and its arrow appears on the other heading. A click must order by the value its column displays. Preserve the distinction between a filter-derived sort and an explicit query value, and pin this case alongside the league transition. This is valid client input an experienced user can supply through the Query box, though uncommon in ordinary use.

### Cases the brief accepts

- Explicit quality-normalised language queries remain undecided on PoE2 items.
- An all-realms search retains the PoE1 translation.
- PoE2 trade-site URLs remain unsupported.
- Ward follows the six-filter ruling without evidence of a PoE2 item displaying Ward.
- The earlier realm-refusal wording finding remains explicitly declined for hand-assembled client requests.

### What I did not check

Execution, browser behaviour, test results and gate status — **not verified**, as requested.

### Nitpicks

None. The finding affects a less common query but produces a visible sort on the wrong column.

### Brief and prompt

The brief could distinguish sorts chosen through filter headings from sorts chosen through explicit language-query headings when their canonical values coincide.
