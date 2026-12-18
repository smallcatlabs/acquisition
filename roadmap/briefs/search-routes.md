# search-routes — One reader of a count's route, beside the search crate's tests

Not on the road. Step 2.1 of `audits/test-cost-2026-12/plan.md`, a
draft plan on the branch `claude/elegant-fermat-2nhy15`. (Off `main`:
test-cost@8a2288e0, as are the files of that branch named below.) The owner
agreed on 2026-12-18 to run the plan's first two steps as sessions of
their own. This is a step that removes: judge it by what it deletes.

Built on a branch of its own from `main`. Nothing here reaches `main`
but by the owner.

## Goal
The search crate's tests hold one rule in many places: a count's route
returns exactly what it counted (the surface's invariant 4; C105, a
count accounts for every matching item). Eighteen file-local helpers
in thirteen test files each follow a route their own way, with three
different row limits. After this step one reader does it, the
eighteen are gone, and the session has measured whether the tests' one
door can hold the rule on every answer.

## Inputs
- `AGENTS.md`; the first section of `decisions/process.md` (C170, who
  decides; C171, commit and push on green; C154, a retirement names
  its holder).
- `decisions/search.md`: C115 (an answer carries a count's request
  only when routes are asked for; `common::answer` asks every route),
  C105 (a count accounts for every matching item), C93 (absent is
  false, undecided is counted apart: a term's four counts split its
  scope), C100 (one answer shape). `AGENTS.md`: C122 (a behaviour is
  pinned once), C153 (a finding joins the surface that holds it).
- `crates/acquisition-search/tests/common/mod.rs`: `answer` (line
  179), `answered` (193), `read_back` (209), the product's own way to
  follow a route (`acquisition_search::answer::Asked`).
- `crates/acquisition-search/clippy.toml`: a test asks only through
  that door.
- `crates/acquisition-search/tests/common/generated.rs`, `members`
  (line 2733): the one shared version there is, with a cache.
- The module docs of `tests/generated_routes.rs`,
  `tests/generated_cross_checks.rs` and `tests/surface_faults.rs`,
  which state invariant 4.
- The record, on the other branch, for why:
  `git fetch origin claude/elegant-fermat-2nhy15`, then
  `git show FETCH_HEAD:audits/test-cost-2026-12/reports/support-code.md`
  (section 7, the first attack) and
  `git show FETCH_HEAD:audits/test-cost-2026-12/reports/support/search-second-half.md`.

The helpers, as `main` stands at `0f8eb5888`:

| file | helpers |
| --- | --- |
| `answer.rs` | `follow` (29) |
| `category.rs` | `members` (166), `routed` (473) |
| `counts.rs` | `members` (232) |
| `generated_cross_checks.rs` | `term_members` (63) |
| `generated_routes.rs` | `route_ids` (251), `check_routes` (304) |
| `percentile.rs` | `follow` (555) |
| `price.rs` | `members` (174), `counts_of` (190) |
| `pseudo.rs` | `follow` (135), `members` (2052) |
| `ranged.rs` | `follow` (436) |
| `rows.rs` | `follow` (114) |
| `seat_faults.rs` | `members` (57) |
| `sockets.rs` | `follow` (127), `routes_partition` (140) |
| `unread.rs` | `routes_partition` (51) |

## Decisions
1. **One reader, in a file of its own.** `tests/common/routes.rs`
   holds "the ids at this count's route" and "a term's four routes
   split its scope". It fails, naming the route, where a route returns
   other than its count. It never cuts a route short: its row limit
   is the count, or the scope's size.
2. **Through the product's reader where it can.** `read_back` answers
   an `Asked` as the crate answers it. A helper that takes a count's
   `request` apart by hand is replaced by that. Where a count cannot
   be read that way, the report says which and why.
3. **The eighteen go.** Each call site calls the one reader. No
   assertion weakens: where a file checked more than the rule (an
   order, a named id), that check stays in the file.
   `common::generated::members` becomes a caller of the one reader or
   is the one reader moved; the builder chooses, and there is one.
4. **The door is measured before it is changed.** Try the rule in
   `common::answer`, on every answer every test asks for, and run the
   crate's tests before and after:
   `cargo nextest run -p acquisition-search --all-targets`. A followed
   route is itself an answer held to its fresh reading, so the cost
   can multiply. If the time summed over tests rises by more than a
   tenth, the rule stays out of the door: it is held where the files
   call it and in the generated properties, and the report gives the
   number. If it rises by less, it goes in the door, and each call a
   file made only to hold the rule goes with a retirement line.
5. **`tests/common/mod.rs` is touched at `answer` and a `mod` line
   alone.** Another session is working in `answered`, `read_back`,
   `on_workers`, `load_with`, `held_to_fresh` and `held_afresh`
   (`search-reference-check`). Move and reformat nothing there.
6. **No product code changes.** Nothing under
   `crates/acquisition-search/src`. A typed reading of `Answer` would
   shorten this further and is another step; name in the report what
   it would have saved.

## Find first
- `git grep -nE 'fn (follow|members|routed|term_members|route_ids|check_routes|counts_of|routes_partition)\b' -- crates/acquisition-search/tests`:
  the helpers. The table above is this at `0f8eb5888`.
- `git grep -nE '\b(follow|members|routed|term_members|route_ids|check_routes|counts_of|routes_partition)\(' -- crates/acquisition-search/tests | wc -l`:
  their call sites.
- The time before: the crate's test run, three times, wall clock and
  the sum over tests. In the container that wrote this brief (four
  cores): 555 tests, about 89 s wall, about 300 s summed.

## Done when
- The first grep finds one definition of each job, under
  `tests/common/`.
- More lines are removed than added. The report gives both numbers,
  from `git diff --stat main`.
- The crate's tests pass, the same number as before, and the report
  gives the time before and after.
- A fault is seen caught. With a count made wrong by one in the
  product (a local edit, never committed), a test fails through the
  one reader in each of three files that had a helper of their own,
  and the failure names the route.
- The commit message carries one line for each retirement,
  `retired X; held by Y` (C154).
- The full gate is green, and an outside review of the round is
  ordered and answered (the cold-review skill: this changes what every
  test of the crate checks).

## Not in scope
- The reference check (`held_to_fresh`, `held_afresh`): the other
  session's.
- Accessors on `Answer`, or any change to the answer's JSON.
- The drivers that ask ("ask this text in this realm"), though they
  are written many times too. Count them in the report; fold none.
- Worlds or cases as data files.

## Rules
- The cloud container runs as root, and the gate needs a user who is
  not: `git show FETCH_HEAD:audits/test-cost-2026-12/tools/as-dev.sh > /tmp/as-dev.sh`,
  then `bash /tmp/as-dev.sh tools/gate.sh`. Its header says what it
  does. Install the runner first: `cargo install cargo-nextest --locked`.
- The first commit on the branch is this brief, copied whole from the
  other branch, so the work carries its brief.
- No pull request. Push to the session's own branch alone.
- If a decision above cannot hold, stop at that point, push what is
  green, and say which and why. Do not widen the step.

## Report
In the last message and in the close commit: lines removed and added;
the helpers gone, by file; the time before and after; whether the rule
is in the door, with the number that decided it; the fault seen
caught; what was retired and what holds it; what a typed reading of
`Answer` would have saved; how many ask drivers there are; anything a
decision above got wrong.
