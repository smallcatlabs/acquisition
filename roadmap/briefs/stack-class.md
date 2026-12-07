# stack-class — `site` leaves a stack's unestablished class to the class's own reason

## Goal
Each league a new stackable base sits in a public tab before the
class table knows it, and `site` tells its owner the captured evidence
does not establish what the site shows of "such an item", with "a
refresh will not help". The verdict is right and the account is
wrong: the build's class table is what is silent, and
`undecided(class)` already says so. `site` keeps one state for a stack
whose class is not established and points at the class's reason; its
own account of why, and the code that made it, go (#492). A removal.
Closes #492.

## Inputs
- #492 (`gh issue view 492`), and the audit it cites,
  `roadmap/reviews/listing-audit-2fdf33a9.md`: candidate B′, N5, N6,
  the class hops table and the test table.
- Plan crate: `site.rs` (`Stack`, `Undecided`, rows 4 to 6 of
  `RULES`), `unit/tests/site.rs`.
- Search crate: `price.rs` (`stack_of`, `SiteGap`, its `hint`, the
  stored bytes), `class.rs` (`Classed`, `names`, `body_may_settle`,
  `ClassGap::from_body`, `ClassGap::hint`), `eval.rs` (`reason`),
  `describe.rs` (`site_reasons`), `tests/seat_faults.rs` (the stack
  tests).
- C117, C93, C116, C122, C153, C154.
- CI: as `TEMPLATE.md` says, read first.

## The facts, each state, and what is said
A stack's state as the rule reads it, after this step:

| State | Carried as | `site` | Its reason | Its hint |
| --- | --- | --- | --- | --- |
| no stack size | `Stack::No` | read on as an item | — | — |
| stack size not read | `Stack::Unread` | undecided | as now | as now |
| a stack, class not established, for any cause | one variant, no classes | undecided | one sentence: the item is a stack and its class is not established | one sentence that sends the reader to the class's own reason and gives no refresh advice |
| a stack of established classes | `Stack::Of`, never empty | rows 4, 5, 6 | as now | as now |

"For any cause" is every `Classed` that gives no class name: a base
absent or not read, a frame or bestiary line not read, a base the
table lacks, several classes with none picked, no table. `site` does
not tell them apart; `undecided(class)` does.

## Decisions
1. **One state, typed.** `Stack::Of` holds at least one class by
   construction; the empty list is not a state. `stack_of` matches
   `Classed` with no wildcard arm and sends every variant that names
   no class to the one variant.
2. **One sentence each.** The reason and the hint of that state are
   constants, said in a player's words, naming `undecided(class)` as
   where the why is. The reason for a stack of a known class the
   evidence is silent on keeps its words.
3. **Removed:** `Classed::body_may_settle` and what only it used; the
   second reason a stack's class could give in `site`
   (two reasons become one); the matrix of stack cases in the search
   test that told the causes apart through `site` (each cause stays
   pinned where `undecided(class)` is tested: say where, as C154 asks).
   `ClassGap::from_body` and `ClassGap::hint` stay: they are the
   class's own.
4. **Nothing on the wire moves** but the two sentences: the stored
   byte of the kept variant and the JSON keys stand.
5. **One golden holds `site`'s sentences whole:** `--describe site`
   and each `site` hint, by equality, in the surface that already
   holds describe goldens. The fragment assertions on those words it
   replaces go.

## Find first
- `git grep -n 'body_may_settle\|ClassUnread\|Stack::Of' -- crates`.
- `git grep -n 'a refresh may help\|a refresh will not help' --
  'crates/*/tests/*'`: the fragment pins of the hints.
- `git grep -n 'site_reasons\|fn hint' -- crates/acquisition-search/src`.

## Done when
- A stack of a base the class table lacks, in a public tab, is
  `undecided(site)` with the one reason; `undecided(class)` of the
  same item gives the account of why ("a reference update may"), and
  the two do not contradict. The same for a stack with no base type,
  whose class reason says a refresh may help.
- The plan's test has one case for the one state and none that builds
  an empty class list; `Stack::Of` cannot be built empty.
- No function in the plan or search crate maps a class's gap to
  refresh advice for `site`.
- The golden holds `--describe site` and the hints; a hint reworded
  fails it.
- The commit says, per test removed, what now holds its property.
- The gate is green on the step's tree.

## Not in scope
- The twelve rows' verdicts; any other reason or hint.
- The class table; `undecided(class)`'s own words.
- #491 (a tab's visibility) and #493 (older sentences).

## Rules
`TEMPLATE.md`. Also: every `acq` you run is in a mock world under your
scratch; before the gate, the search and plan crates' generated
suites at CI's count under two seeds (`ACQ_CASES=full
PROPTEST_RNG_SEED=<n> cargo nextest run -p acquisition-search -p
acquisition-plan --all-targets`); do not push and do not close an
issue.

## Report
`TEMPLATE.md`.
