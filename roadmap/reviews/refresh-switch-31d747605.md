**2f10ef0f4^..31d747605 — Done-when does not fully hold.** The refresh entry points use the new request path, but the review found a JSON compatibility regression, incorrect guidance, and gaps in the promised tests.

### Findings

- **P2 — `crates/acquisition-store/src/coverage.rs:97` (shapes 3, 9).** `never_fetched_leagues` changes from an array of strings to an array of objects, breaking the additive JSON contract in C53. An existing consumer reading `scope.never_fetched_leagues[0]` as `"Standard"` now receives `{"league":"Standard","tabs":…,"pages":…}`. This affects ordinary search and store-status consumers whenever the list is populated. Preserve the existing member and expose counts in a new sibling member, derived from the same calculation.

- **P2 — `crates/acquisition-cli/src/plan_cmd.rs:1027` (shapes 3, 6).** A whole-league plan tells the reader that `--pages` fetches the omitted pages, although `acq refresh --pages` is explicitly refused by the parser. The new golden `tests/goldens/apply_loop/a_plan_under_a_budget.txt:31` demonstrates this on an ordinary league containing a unique tab. Give the whole-league reader the valid `acq refresh tabs --pages` spelling, retaining the applicable account, place and age. Keep the shorter flag hint for a tabs request.

- **P2 — `crates/acquisition-store/src/coverage.rs:185–201` (shapes 1, 7).** The new count determines a tab's standing from the locations inside the search scope, whereas the offered `tabs` command determines it from the league's complete listing. A client search scoped to a never-fetched folder child without its folder makes that child an `Orphan` at `filter.rs:234`, so it disappears from the pointer despite being selectable by `tabs --never-fetched`. Even two ordinary top-level tabs give different counts when the scope names only one. This affects real accounts using place-scoped searches. Determine standing against the complete listing and distinguish the scoped count from the league-wide command's count.

- **P2 — `crates/acquisition-verbs/tests/daemon.rs:385` (shape 2).** The replacement policy-revision test applies an in-memory `RefreshPlan` directly, bypassing the saved-plan reader that the done-when explicitly names. A reader that rejects every plan carrying `policy_revision` would leave this test green. The separate reviewed-file test uses a new request plan. Round-trip the older plan through `read_plan` before applying and replaying it in all three policy states. This matters to users retaining plans made before the switch.

- **P3 — `crates/acquisition-verbs/src/refreshes.rs:232` and `crates/acquisition-verbs/src/first.rs:291` (shape 2).** A second first-run league click while the first download is open produces a refusal because the first-run state is checked before the open-round guard. The browser-facing test waits for the first download to finish, and the verbs test sends `Command::Download` directly, bypassing `FirstRun::pick`. The brief says all four clicks answer with the open refresh. Check for that refresh before processing a stale first-run refusal and exercise the actual league-click path while the job is held. A stale page or overlapping browser requests can meet this.

- **P3 — `tools/tracer-rung-breakers.sh:88,367` (shape 10).** Both retirement claims in `05dfad94d` name weaker holders. The new breaker checks an initially empty policy after success, and the failed-apply case no longer checks policy preservation at all. The cited verbs test exercises refresh requests independently of the driver. Moreover, neither the gate nor `.github/workflows/breakers.yml` runs the tracer driver breakers. A driver that clears an existing policy would escape both holders. Retain a seeded-policy preservation check on success and failure until that storage disappears, with a holder that satisfies C154. This is a test-coverage defect affecting the protection of live-run intent.

- **P3 — `tools/arch-check.sh:578` (shape 10).** The new door pattern catches `plan_request(` but misses `use acquisition_plan::plan_request as compile;` followed by `compile(...)`, or a function reference assigned to a local. Match the complete identifier with a word boundary so `plan_requested` remains allowed, and add an import breaker. This is a future contributor's case.

- **P3 — `crates/acquisition-cli/src/plan_cmd.rs:1015` (shapes 1, 3).** The listing sentence now qualifies its promise when another job holds the listing, but the adjacent pages sentence still promises that the command goes on to newly revealed pages. A map tab with no pages recorded whose fetch another job holds can end the command without that continuation. Qualify both sentences by the same rule. Concurrent refreshes can meet this.

### Cases the brief accepts

- Older policy-bearing plans remain spendable after a policy edit, deletion or unreadable row. Their reviewed actions remain binding.
- Bare lists can still resolve through policy while refresh resolves through stored facts until #707.
- Whole-league downloads exclude map and unique pages. A separate request fetches them.
- An offer counts the first plan as last listed. A never-fetched tab can reveal further, uncounted pages.
- A stash-only league after the first download remains outside the window work in this step.
- The old planner compiles and basis members remain inside the planner pending the schema change.

### What I did not check

Gate results, browser execution, mock tracer closures, breaker results and test counts — **not verified**, as requested. No build, execution or live contact was performed.

### Nitpicks

The overlapping first-run click, the architecture grep spelling and the concurrent pages sentence are the findings I would call nitpicks for unlikely cases. The retirement gap concerns an infrequently used driver but protects stored user intent.

### Brief and review prompt

The brief should explicitly require additive compatibility for search coverage JSON and distinguish a scoped search count from the league-wide list it recommends. The supplied issue text and fixed commit range were sufficient for the review.
