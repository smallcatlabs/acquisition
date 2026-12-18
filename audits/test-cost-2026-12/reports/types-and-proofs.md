# Types, tables and model checking: what they would delete

The question: what would we gain by using types, tables and generation,
and model checking or proofs more widely, in place of tests and scripted
checks? "Gain" means, in order: test and check code deleted, design
freedom regained, edit-loop time.

## 1. The answer in five lines

1. **This is an incremental gain, not a paradigm shift.** It reaches the
   scripted checks and a thin edge of the tests. It does not reach the
   bulk of the tests.
2. **High confidence: about 400 lines, all of it check code and none of
   it test code.** 345 lines of `tools/arch-check.sh` and about 60 lines
   of its breaker script (53 of its 208 cases) can be replaced by lint
   configuration. That adds about 195 lines, so the net removal is about
   210 lines.
3. **Plausible but unverified: about 640 lines more.** About 400 lines
   of the tests that prove the MCP server and the CLI agree, and about
   240 lines from rewriting the dependency-graph check. Neither was
   proven on the real code.
4. **For scale:** the workspace has 2,128 tests whose bodies total about
   128,000 lines. Both numbers together are under 1% of that. The reason
   is that the code already uses types wherever a type can hold the
   rule. What is left in the tests is examples of behaviour: search
   queries, printed wording, and daemon scenarios such as a failure, a
   restart or a rename mid-flight. A type says "this cannot be written".
   It cannot say "this is what happens next".
5. **Recommendation:** take the lint move (A below) as a tidy-up if it
   is wanted, and do not look to this family to lighten the test burden.
   The bulk needs a different idea.

## 2. The opportunities, ranked by net removal

Only three proposals delete anything. They are below. Everything else is
in section 3.

### A. Let the linter hold the "only one place may call this" rules

**Net: about 210 lines removed. Confidence: high.**

**The change.** Several of the script's rules have one shape: "this
function or type may be named in one place only". The linter the gate
already runs (clippy) has a built-in list for exactly that, set per
crate in a `clippy.toml` file. Each permitted place carries a one-line
marker, `#[expect(clippy::disallowed_methods)]`, and that marker fails
the build if it ever stops being needed. For the daemon it would read:

```toml
# crates/acquisition-daemon/clippy.toml
disallowed-methods = [
  { path = "tokio::time::sleep",          reason = "a daemon timer sleeps through its clock" },
  { path = "tokio::time::sleep_until",    reason = "a daemon timer sleeps through its clock" },
  { path = "tokio::time::timeout",        reason = "a daemon timer sleeps through its clock" },
  { path = "tokio::time::timeout_at",     reason = "a daemon timer sleeps through its clock" },
  { path = "tokio::time::interval",       reason = "a daemon timer sleeps through its clock" },
  { path = "tokio::time::interval_at",    reason = "a daemon timer sleeps through its clock" },
  { path = "tokio::task::spawn_blocking", reason = "every blocking task is counted" },
  { path = "acquisition_transport::Production::new", reason = "one production transport, built by the choke point" },
]
```

The same file in the CLI, MCP, desktop and window crates would list the
store's and the planner's "doors", the listener calls and the window's
clock.

**Deleted outright** (all in `tools/arch-check.sh`, 1,377 lines today):

- Check 12, tokio timers: lines 1016–1106, 91 lines, and its 8 breaker
  cases.
- Check 12's reader of "the test module at the foot of a file": lines
  986–1015, 30 lines. It goes once check 15 goes too.
- Check 10, `spawn_blocking`: lines 820–870, 51 lines, and its 1 case.
- Check 15, one production transport: lines 1142–1247, 106 lines, and
  its 16 cases.
- Inside check 5, five text searches: the frontend doors (about 26
  lines, 17 cases), the listener words (about 13 lines, 5 cases), the
  window's clock (about 11 lines, 2 cases), the TLS option words (about
  13 lines, 3 cases) and the intent API (4 lines, 1 case). Together 67
  lines.

That is 345 lines of the script, and about 53 of the breaker script's
208 cases (about 60 of its 642 lines).

**Shrunk:** nothing else.

**Stays:** the dependency-graph part of check 5 (about 510 lines) and
checks 7, 8, 9, 11, 14, 16, 17 and 18.

**What it adds.** About 195 lines: about 170 of configuration across
six crates, about 15 of markers at the permitted places and on test
modules, and a leftover check of about 10 (the third cost below). The
configuration is larger than it should be because a crate's
`clippy.toml` replaces the workspace's file instead of adding to it.
Each new file must repeat the eight `serde_json` entries the workspace
file holds today.

**Costs to weigh, stated plainly.**

- A test module that is allowed to sleep is also allowed the
  `serde_json` removals the workspace bans today (C115). The linter has
  one switch for the whole list.
- The linter reads code as it is compiled: for Linux in the `clippy`
  stage and for Windows in `winclippy`. Code compiled only on macOS is
  no longer read. The text search read every line.
- A lint can be switched off at the very line that breaks it, with a
  marker that looks harmless. A text search cannot. For invariant 1 that
  matters. A ten-line leftover check that counts those markers in the
  daemon's production code closes it.
- Check 15's rule "only the choke point's file names the transport
  crate" becomes a list of that crate's five exported names
  (`Production`, `Transport`, `Prepared`, `Answer`, `Pending`). A sixth
  export needs a sixth line.

**Design freedom.** Two layout rules exist today only so a text search
can read the code, and both go. Check 12 requires a file's test module
to be its last item, at the left margin, closed by a lone brace. Check
15 pins the choke point's file name. The breaker cases that try other
spellings (an alias, a renamed import, the function passed as a value)
are no longer needed, because the compiler resolves names itself.

**Edit loop.** No change I can measure in gate time; the clippy stage
runs already. One small real gain: an editor that runs clippy shows the
refusal at the line as it is typed, where today it shows only when the
script runs.

**Confidence.** High on the mechanism, and highest for the timer and
blocking-task checks (12 and 10). Check 15 and the five searches use the
same mechanism, each with a cost named above. On a small stand-in crate
under the repository's own toolchain, the lint refused every spelling
tried, worked on a crate's own functions as well as on a dependency's,
turned a typing mistake in the configuration into an error, and turned a
marker that was no longer needed into an error. It has not been applied
to the real crates. The trial in section 4 would settle it.

**Owner's ruling: yes.** `AGENTS.md` names checks 5 and 15 as pins of
invariant 1, and the others cite C158, C160, C46, C169, C207 and C208.
It would also be the first time a lint is named as the holder in a
retirement under C154.

### B. One declaration per verb, read by both the CLI and the MCP server

**Net: plausibly about 400 test lines removed. Confidence: low to
medium. Unverified.**

**The change.** Each verb's arguments are declared twice today: as a
clap struct in `crates/acquisition-cli/src/cli.rs` (1,193 lines) and as
a JSON-schema struct in `crates/acquisition-mcp/src/params.rs` (592
lines). Each adapter then builds the verb's argument value by hand, for
example `acquisition_plan::pricing::ListArgs`. Eleven tests in the MCP
crate exist to show the two agree. One struct per verb could carry both
readings:

```rust
#[derive(clap::Args, serde::Deserialize, schemars::JsonSchema)]
pub struct PriceList {
    pub relation: Option<Relation>,
    pub limit: Option<u32>,
    pub expand: bool,
    // ...
}
```

With both adapters reduced to "parse, call the verb, render", agreement
holds by construction and needs one test of the adapter, not a table of
pairs per verb.

**Deleted or shrunk** (all in `crates/acquisition-mcp/tests/`):

- `each_pricing_read_is_the_document_the_cli_prints`, 337 lines. About
  183 of them (lines 151–333) are a table of tool-arguments against
  command-line pairs and the loop that compares them. Read line by line.
  Those go; the rest checks meaning and stays.
- `each_saved_read_is_the_document_the_cli_prints`, 72 lines: about 50
  are the same kind of table. Skimmed, not read line by line.
- `each_saved_write_is_the_receipt_the_cli_prints`, 128 lines: about 60.
  Skimmed.
- `each_saved_refusal_is_the_one_the_cli_prints`, 88 lines: about 50.
  Skimmed.
- `each_pricing_write_is_the_receipt_the_cli_prints`, 150 lines: about
  60. Skimmed.

**Stays:** `a_clear_lands_alike_on_both_surfaces_without_the_facts` (82),
`describe_is_the_clis_and_reads_no_store` (65),
`describe_slices_by_pattern_as_the_cli_does` (45),
`the_search_tool_is_acq_search_request` (40) and
`aq4_show_with_its_body_is_the_clis` (12). These pin behaviour, not the
mapping of arguments.
`the_shop_document_bounds_what_it_leaves_out_alike_on_both_surfaces`
(107) was not read: unknown. The 972-line
`a_tool_refusal_is_a_result_marked_is_error_with_its_kind` stays; it
pins the MCP server's own refusal shapes.

**What it adds.** No new declarations: two become one. But the crate
that holds the shared structs must link clap and schemars, and the verbs
crate links neither today. Help text is now one text for two audiences,
or two texts per field. Where the two surfaces differ on purpose, each
difference needs an escape. I could not count those without reading both
adapters whole, so the change in source lines is unknown.

**Design freedom.** A new flag becomes one edit where today it is two
edits and a test row. The price is that the surfaces can no longer
differ quietly.

**Edit loop.** Slightly worse: argument structs with derives move into a
crate every frontend depends on, so a change to one rebuilds all three.

**Confidence, and what would raise it.** Only the 183 lines are known
from a full reading. Converting one family on a branch (the five pricing
reads) would show whether that table really goes and what the help text
looks like.

**Owner's ruling: yes.** It changes what a crate links (C1), where
shared semantics sit (C46), and the wording users and agents meet.

### C. Rewrite the dependency-graph check so its reader needs no defending

**Net: plausibly about 240 lines removed. Confidence: low. Unverified.**

**The change.** The rest of check 5, about 510 lines of shell and `jq`,
reads the build's dependency graph and holds "who may link whom". The
breaker script spends 16 cases proving that this reader cannot be fooled
(a duplicated row, a made-up row, `jq` missing), beside about 100 cases
for the edges themselves. A typed reader would not need those 16: either
a Rust test that reads the same graph as data, or the `bans` section of
cargo-deny, which `deny.toml` already configures with no entries and
which runs only in CI.

**Deleted:** the 16 reader-defence cases. **Shrunk:** about 510 lines of
shell to about 250 lines of Rust; that figure is a guess from the shape,
not a count. **Stays:** the edge rules and their roughly 100 cases, in a
new spelling.

**What it adds.** About 250 lines of Rust, or cargo-deny as a tool the
local gate must have.

**Design freedom and edit loop.** No change to either.

**Confidence.** Low. This is a translation, and I have not written it.
What I say about cargo-deny is from memory; its documentation was out of
reach. I would not do this for its own sake.

**Owner's ruling: yes.** Check 5 pins invariants 1 and 5 and ruling C1.

## 3. Looked at and does not pay

Each of these makes something safer or tidier and deletes nothing, or
close to nothing.

- **A model-checking library (Stateright) for the interlock.** The
  interlock is already checked by a hand-built search,
  `crates/acquisition-pacing/tests/search.rs`, 1,198 lines. About 210 of
  those are generic machinery a library supplies; about 990 are the
  rules of this domain and would be written either way. A 191-line
  stand-in drove the real interlock through 336,161 states in 1.3
  seconds with no fault, and found a planted fault in 0.06 seconds with
  an 11-step trace. So the tool works here. Rewriting would save about
  200 lines for 48 new dependency crates and a weaker record of visited
  states. Not worth it now. It is the right starting point for the
  *next* state machine that needs a search.
- **Model checking the dispatcher and the queue.** Their tests are 79
  scenarios, about 5,950 lines (`daemon/tests/dispatch.rs` and
  `queue.rs`), and they run through async code. A checker needs the
  dispatcher as a pure step function first. That is a rebuild of the
  daemon's core, a different idea from this one. Even then a checker
  replaces "this never happens" tests, not "this is what the user gets"
  scenarios.
- **A model of the Cloudflare ladder.** About 181 of the ladder tests'
  804 lines are orderings a model could hold. Getting there means
  pulling a pure core out of `ladder.rs` (about 250 lines moved) and
  writing a model (150–200 lines). Net about zero.
- **A typed "send" that carries its endpoint and credential.** An
  earlier audit expected this to remove about six tests and 490 lines.
  I read two of them whole
  (`a_token_is_refused_once_the_session_no_longer_matches_the_job`, 58,
  and `a_response_is_filed_under_the_job_account_not_the_session`, 46)
  and three by their descriptions
  (`at_a_rename_every_job_of_the_account_is_sent_once_under_its_one_key`,
  162; `c210_two_accounts_under_one_name_each_send_as_themselves`, 204;
  `c226_a_send_reaches_the_transport_in_the_pass_that_hands_it_off`,
  95). All pin what happens at run time: a logout between two steps, two
  sessions at once, a rename while jobs wait. No type holds those.
  Deletes nothing.
- **Typed route, lane and endpoint keys in place of strings.** Safer:
  it closes one run-time assertion in the choke point's test door and
  the gap that lets `post_form` take any route. It deletes about three
  lines and no test.
- **A typestate for a job's life** (queued, running, ended as different
  types). Jobs live in a map looked up at run time, so the "already
  ended" branch stays, and the four tests near it pin write failures and
  restores. Deletes nothing.
- **Job kinds as an exhaustive enum.** Deletes one 22-line test
  (`c127_every_kind_the_protocol_names_is_a_row_of_the_table`) and adds
  about as many lines of enum. Net zero, and it changes the protocol.
- **Proofs of "never panics" (Kani), and the stricter arithmetic
  lints.** The pacing crate would need 16 small fixes, all in
  `interlock.rs`, to pass the arithmetic and indexing lints. But the
  tests named "total" also assert values, so none can be deleted. Kani
  would be a second toolchain in the gate. I did not install it; this is
  from its documentation as I remember it.
- **Lock-order checking (Loom, or locks typed by rank).** The lock order
  is a comment in `daemon.rs` with no tests behind it. Nothing to
  delete.
- **More types on the protocol's wire.** It already uses exhaustive
  matches and goldens: 15 tests, 555 lines, growing only with the
  surface. Nothing to gain.
- **A model or typestate for annotation writes.** Those tests exercise
  real SQLite under concurrent writers. A model would sit beside them.
- **Types for the plan envelope.** Its tests are whole journeys through
  the tool (`apply_loop.rs`, `plan_json.rs`). Nothing to delete.
- **Typed commands for the "runs as printed" tests** (about 20 tests,
  about 2,500 lines in the CLI and MCP crates). A typed command would
  hold "this parses". The tests also pin which offers appear, their
  exact words and their effect. I sampled one. A shrink at best, by an
  amount I cannot name: unknown.
- **Check 7 by visibility.** The type it guards is public and named
  about 270 times across six modules and two test files. Restructuring
  them to save 27 lines and 5 cases is a loss.
- **Check 17 by a cargo feature.** A test-only feature would make test
  builds and plain builds differ, which the gate's `features` and
  `artifacts` stages forbid.
- **Check 11 by a type.** Its 115 lines exist because the same set of
  routes is written in three places that cannot link each other. The
  cure is one shared table, which is a question of where it may live,
  not a type.
- **Checks 8, 9, 14, 16 and 18.** These are about file layout, test
  harness use and a tool's configuration. The compiler has no view of
  them.
- **Heavier proof tools** (Verus, Creusot, TLA+, P). Only the interlock
  is small, pure and settled enough, and it is already searched.
- **The search crate** (556 tests, about 31,000 lines, the largest
  share). I did not open its tests. By its shape, worked examples of a
  query language, I expect nothing, but the honest word is unknown.

Two opposing costs apply to the whole family. Every type that holds a
rule also fixes a shape that later work must fit. And every derive,
generic or macro adds compile time to the edit loop the owner is trying
to shorten.

## 4. A first, cheap trial

**Move checks 12 and 10 (tokio timers and `spawn_blocking`) into a
`clippy.toml` for the daemon.**

- **Why this one:** it is the smallest piece of A, it touches one crate,
  and neither check is named as an invariant's pin.
- **What it deletes:** 142 lines of the script (91 + 51) and 9 breaker
  cases.
- **What it adds:** about 35 lines of configuration, a marker on the
  daemon's one clock implementation and on its one blocking spawn, and
  an allowance on up to 8 test modules and 2 test binaries.
- **How long:** about half a day for one session, including a breaker
  run that plants a timer under each spelling the 8 cases use today.
- **What says "go on":** every planted spelling is refused, with five or
  fewer marked places in production code.
- **What says "stop":** a planted spelling gets through; or more than
  about ten places need a marker; or losing the `serde_json` ban inside
  test modules is not acceptable and narrowing it takes dozens of
  markers; or the clippy stage gets noticeably slower.
- **Ruling:** probably a session's to take under C154, but it sets the
  precedent that a lint can be the holder, so I would ask first.

## 5. What I read, sampled and did not open

**Read whole:** `AGENTS.md`; the earlier audit's `README.md` and
`reports/root.md` under `audits/test-cost-2026-12/`; in the pacing
crate `interlock.rs`, `limiter.rs`, `lib.rs` and `tests/search.rs`; in
the daemon `ratelimit/choke.rs`, `ladder.rs`, `daemon/routes.rs` and
`daemon/endpoint.rs`; `clippy.toml`, `rust-toolchain.toml` and
`deny.toml`.

**Read in part:** `daemon.rs` (about 530 of its lines); `daemon/entry.rs`
(first 200); `tools/arch-check.sh` (check 5 and checks 7–12 whole,
14–18 skimmed); `tools/arch-check-breakers.sh` (its head and all 208
case names); the MCP server's `server.rs` and `params.rs` (the pricing
tools); the verbs crate's `ways.rs` and `refusal.rs`; the protocol's job
kinds; the search crate's `tree.rs` (one enum).

**Tests.** I listed all 2,128 tests with their sizes by script. I read
about 20 bodies whole or nearly so, in the daemon's `dispatch.rs`,
`queue.rs`, `sessions.rs` and `ratelimit/tests/spec.rs`, the MCP crate's
`pricing_tools.rs` and `tool_refusals.rs`, and the CLI's
`price_json.rs`. I skimmed seven more MCP tests by their comments and
assertions. For the rest I read names and descriptions only.

**Not opened:** nearly all of the search crate; the store's and the
planner's sources and test bodies; the window, desktop, loopback, client
and transport crates beyond a few lines; the CLI's web, browser and seat
tests; the daemon's login, refresh, queue and dispatch sources;
`daemon/tests/door.rs` and `harness.rs`; `life.rs`;
`tools/docs-check.sh`, `tools/bothy.py` and the other breaker scripts;
the `decisions/` files; the earlier audit's other reports.

**Checks I ran, all outside the repository:**

- A stand-in for the model-checking library around the real interlock.
  Passed: 336,161 states, no fault; a planted fault found in 0.06
  seconds.
- A stand-in crate for the lint, under the repository's toolchain.
  Passed: every spelling refused, a wrong configuration path reported, a
  stale marker reported.
- The stricter arithmetic and indexing lints over the pacing crate, into
  a build directory of my own. Result: 16 findings, all in
  `interlock.rs`.

**Not run:** the gate, the test suite, `tools/arch-check.sh` and any
program of the project. I did not time the gate or the clippy stage.

**Could not check:** the documentation for cargo-deny, clippy and Kani
was out of reach from this session (`embarkstudios.github.io` and
`doc.rust-lang.org` are outside its allowed hosts). What I say of clippy
rests on the stand-in above. What I say of cargo-deny and Kani is from
memory.

**Nothing in the repository was changed.**
