# Deletion census under paradigm shifts: what could make tests *unnecessary*

Read-only, tree at `cc7541aba` (2026-12-16). No cargo, no edits. Method: grep/read; three counting
scripts under `/tmp/claude-0/s/785317677639/scratchpad/root/`:
`tests_extract.py` (every `#[test]`/`#[tokio::test]` fn with its doc and brace-counted span →
`alltests.json`, 2,085 fns, 127.7k lines in fn bodies+docs; the other ~87k of the 215k are helpers,
harnesses, tables and fixtures), `classify.py` (the daemon's 371 tests by what they protect), and a
join with `tools/daemon-tests-census.py --all` (`census.txt`). Earlier arms' numbers are cited, not
re-measured. **Every "deletable" figure is an estimate unless it is a file/line count**; the
confidence and the method are stated each time.

The distinction the brief asks for, used throughout:
- **Unnecessary** = the fault cannot occur (type, edge, single source, deleted surface), or a
  mechanism whose size does not grow with behaviours holds it (one oracle, one monitor, one
  generator).
- **Cheaper** = the same property pinned in a smaller/faster/less brittle form (snapshot, table).
  Cheaper is not deletion; I keep the two apart.

---

## 0. The one-paragraph answer

The suite cannot be shrunk "at the root" by testing differently; it can be shrunk by **changing what
can go wrong and what a finding costs**. Four shifts genuinely eliminate (S1 envelope, S3 derive,
S4 types, S5 delete surface); four make it cheaper (S2, S6, S7, S8). Measured against the code, the
eliminating shifts are individually *smaller* than intuition says — e.g. only ~2.5k of the daemon's
~22k lines of scenario-test bodies protect the wire at all; 57% protect liveness/usefulness — but S1
is the **enabler**: once nothing outside a ~1.5–2k-line kernel can violate invariants 1–4, every
other test in the repo protects only "the one user notices something wrong", and the project can
legitimately apply a stage-fit standard (S8) plus surface oracles (S2) to the remaining ~190k lines.
The combination plausibly takes the verification estate from ~215k lines (201k code + 14k data) to
**~70–115k, of which only ~50–80k is compiled code**, and — the point the owner raised — changes
the growth law: a new finding becomes a data row/seed/case (10–50 lines, no recompile) instead of
~150–250 lines of Rust.

---

## S1. Shrink the trusted base: is the choke point already a complete mediator?

### Availability: mostly there, with seven named holes

The kernel today: `ratelimit/limiter.rs` (882 physical / 571 code lines), `policy.rs` (596/464),
`choke.rs` (1,394/900, of which ~250 lines are `#[cfg(test)]` entry points), `ladder.rs` (826/573),
`rails.rs` (767 before its test module / 453), `ratelimit.rs` 209, `session.rs` 132,
`acquisition-transport/src/lib.rs` 170, plus `auth::Secret`. ≈ **3,200 non-comment code lines**.

What holds by construction today (I traced each):
- **Only the choke point reaches the wire.** `transport: Box<dyn Transport>` is private
  (`choke.rs:221`); `Production` is built only in `with_clock_and_rails` (`choke.rs:425–433`);
  the transport crate is named only in `choke.rs` in production (arch-check 15); every request is
  made in `Lanes::step` (`choke.rs:1244`) and carried by `Leaving::carry`, which consumes the
  `Started` the step made.
- **Spacing and one-per-lane** are decided in `Limiter::admit`/`hand_off` (`limiter.rs:323–336, 471`):
  `last_start` is global, so 200 ms holds whatever route a caller names.
- **Closures (inv 3's "nothing while closed; one trial alone; doubling to an hour; outlives the
  daemon")** are `ladder.admit(route)` inside the same step (`choke.rs:1259`); a block closes every
  lane (C216), so a mislabelled route cannot escape a block's closure.
- **UA (inv 4)**: `Prepared::new(method, url, USER_AGENT)` is called only in `choke.rs:1118, 1314`;
  the production client's default is the same UA.
- **Inv 5**: `Secret`'s `expose()` is private (`auth.rs:63`), it has no `Serialize`, `authorize()`
  writes it into headers only; keyring linked by the daemon only (check 5).

**What the kernel trusts from its callers — every input that can make it admit a send it should
not, or count it against the wrong limit:**

| # | Caller-supplied input | Where it comes from | What a bug there does on the wire | Today held by |
|---|---|---|---|---|
| 1 | `route` key string, independent of `url` (`Lanes::get(route, url, …)`, `choke.rs:1306`) | `keyed_route_for(kind, params, account)` in `daemon/routes.rs` | wrong lane/policy before discovery; a fresh key per tab = a HEAD per tab, the 2024 incident's shape (N2) | `route_for` builds both in one function; tests `declared_route_knowledge_holds_against_the_mock`, `c127_*` |
| 2 | account inside the key vs the account whose **bearer** rides the send (two independent args) | dispatcher `prepare_send` + `endpoint_key` | Account-scoped windows (N37) counted under the wrong account → over-limit | `at_a_rename_every_job_of_the_account_is_sent_once_under_its_one_key` (162 l), `a_token_is_refused_once_the_session_no_longer_matches_the_job`, `a_response_is_filed_under_the_job_account_not_the_session`, `c210_two_accounts_under_one_name…` |
| 3 | `declare_excused` / `declare_policyless` lists (`routes.rs:127–145`) | hand-kept constants, copied 3× outside (check 11) | a counted HEAD route excused wrongly, or a headerless route accepted | arch-check 11 + 8 breaker cases |
| 4 | **promptness of `Leaving::carry`** — spacing counts from the hand-off (`limiter.rs:472`), the wire sees the send when carried (`dispatch.rs:222`) | dispatcher discipline ("no `.await` between", `choke.rs:341–347`) | two sends < 200 ms apart on the wire | `c226_a_send_reaches_the_transport_in_the_pass_that_hands_it_off` (95 l, pins tokio's coop budget) |
| 5 | **"the job a block answers is never sent again"** (inv 3, first clause) | `classify_api_body` (`kinds.rs:1086–1150`) + `requeue_429` (`dispatch.rs:499`) — dispatcher, not kernel | a misclassified block re-queued would be sent as the *trial* after the closure | 12 tests, 513 lines (my class D3, list below) |
| 6 | number of choke points | one per process by arch-check 15; one per world by the store's `flock` (`world.rs:40`) | two worlds on one account (one daemon each) double the rate; **nothing holds this** | live-run skill; nothing in the gate |
| 7 | what the ladder does with an unreadable closures file | **ruled fail-open** (C217: "a file that cannot be read is logged and read as holding none") | a closure lost on a damaged file | `c217_over_a_file_that_cannot_be_read_the_daemon_logs_and_sends` |

Inputs checked and found harmless: `since` (journal only), `begin`/`wanted` (can only prevent a
send), `bearer` URL (origin-checked in the kernel, `choke.rs:483`), the `Clock` (constructed once).
No frontend input reaches the kernel except through jobs, which are paced; frontends cannot cause a
rate violation (they can cause *volume*, which no invariant names; C38 budgets it).

**Verdict:** for invariants 1, 2 and 4, and inv 3's closure clauses, the kernel *is* the mediator
except for holes 1–4 and 6. Inv 3's "never sent again" lives in the dispatcher (hole 5). Inv 5 is
already type-held, except body-echo into logs (a GGG response body is a plain `String`; the owner
declined typing GGG text, `decisions/daemon.md` Not-doing #132).

### Architectural change (the envelope)

1. **One kernel crate owns the HTTP client and the limiter** (today's "transport crate" grows to hold
   the choke point, or vice versa). Rust privacy then holds "every request goes through the choke
   point"; arch-check 15 and the transport rows of check 5 become unnecessary. A second
   `ChokePoint::new` in one process fails closed at run time (static flag).
2. **Typed send**: `Send { endpoint: Endpoint { route: Route /*enum*/, account: AccountId, realm },
   credential: Credential { account: AccountId, … } }` with a constructor that refuses mismatched
   accounts, and `Route::url(params)`, `Route::opens_with_head()`, `Route::policyless()` as methods
   (holes 1–3 become unrepresentable; check 11's copies vanish).
3. **The kernel carries the request itself** at hand-off (step returns `Carried`, not `Leaving`) —
   hole 4 disappears, and with it the test that pins tokio's coop budget.
4. **Burn on block**: a send carries an opaque `JobToken`; a block answer records it in the kernel's
   persisted closure state and the kernel refuses any later send carrying it (hole 5 moves inside).
5. Optional, the strong form — **simplex/safety-monitor**: a ~200–300-line independent monitor in
   the kernel crate, in front of the transport, that refuses (fail closed, halt the lane, journal it)
   any send that breaks (a) ≥ 200 ms since the last carried start, (b) one unanswered per *reported*
   policy, (c) a full window in the latest report not yet aged (period + margin), (d) a standing
   closure. The limiter is then an optimiser whose bugs become *refusals* (liveness), never
   violations. The PoC model (`report-poc-kernel.md`, 255 lines) is most of (c).

Smallest kernel that carries invariants 1–5 (estimate, code lines without comments): spacing + lanes
150, header grammar 300, count/wait 400, ladder state 300 + persistence 100, transport + UA 100,
`Secret` 100 → **~1,400–1,800 code lines** (vs ~3,200 today, which includes dashboard views, ETA,
session cookie, rails journal). With the monitor, the *safety-critical* part is the monitor + ladder
+ spacing: **~600–800 lines**.

Verification it deserves: exhaustive small-scope enumeration of the pure step (all event sequences
to depth ~8 over 2 lanes × {200, 429, block, headerless, lost} — feasible when the step is sans-IO);
the PoC's seeded simulation (11/14 hand mutants caught, 9 within 20 seeds, ~330k events/s); a
redacted live-journal replay against the model; `cargo mutants` with **zero survivors as the
acceptance gate** on these files (already weekly); optionally Kani bounded proofs of (a)–(d). This is
O(invariants), not O(findings).

### Deletion census (method: `classify.py` over the 371 daemon tests, joined with the census)

The daemon's 264 scenario tests (`daemon/tests/*.rs`), by what they protect × the census's class:

| Class (my reading of name+doc) | door | boundary | sentence | neither | tests | fn lines |
|---|---:|---:|---:|---:|---:|---:|
| W — wire safety the kernel holds | 17 | 7 | 1 | 0 | 25 | 2,011 |
| D3 — inv 3's "never resend", dispatcher-held | 9 | 0 | 3 | 0 | 12 | 513 |
| S5 — secrets/log hygiene | 9 | 8 | 0 | 0 | 17 | 674 |
| L — liveness/usefulness (auth/accounts 97, queue 26, lifecycle 37, list/quote 10, kinds 11, parents 12, other 10) | 95 | 71 | 32 | 4 | 202 | 12,590 |
| H — the harness testing itself | 6 | 0 | 1 | 1 | 8 | 1,087 |

Plus `spec.rs` + `tests/ladder.rs` (99 tests, 4,375 fn lines; 6,468 file lines): the kernel's own
spec, and `tests/transport.rs` 1,303 (scripted transports, infrastructure).

**Not all of W is safety**: reading the 25, ~9 are liveness (idle verdicts, list estimates, a trial's
wake, cancel/outrank). What the envelope makes **unnecessary**:

| What | Tests / lines | Held instead by | Confidence |
|---|---|---|---|
| Door-level re-checks of kernel safety: `c217_a_start_over_a_trial_out…`, `c217_a_trial_whose_write_fails…`, `login_is_refused_under_a_closure…`, the 4 rails-ceiling door tests, `n6_integration_stress…` | 9 / ~650 | the kernel's own verification (the property is not the dispatcher's to break) | medium-high |
| Caller-trust tests (holes 1–4): rename-one-key 162, account-mismatch trio ~150, declared-route 80, send-reaches-transport 95 | ~6 / ~490 | `Send`/`Endpoint`/`Credential` types; kernel carries | medium |
| D3 (block → never re-queued), once burn-on-block is in the kernel | 12 / 513 → keep ~3 as kernel cases | the kernel's burned-token rule | medium |
| Safety half of the wire table (`c158_the_wire_table_through_the_door` 332 l + `wire_rows()` ~1,720 l; ~14 of ~37 rows are closure/ladder rows by name) | ~800 of ~2,050 | kernel + monitor; keep the job-outcome rows | low-medium |
| UA pinned 4× (mock 400, seam table, transport unit, client contract) | ~3 pins / ~180 | the one constructor + one test | high |
| arch-check 15 (105 l, 16 breaker cases) + transport rows of check 5 (~120 l est., 24 cases) | ~225 check lines, 40 cases | Rust privacy in one crate | medium-high |
| arch-check 11 (114 l, 8 cases) + the copies in `persist-verify.py`/`tracer-verify.py`/client harness | ~150 | `Route` methods, one exported table | high |
| `spec.rs` example rows replaceable by model+simulation (PoC §6) | ~1,300–1,500 | model + sim (~1,500 new lines) | medium; **net ≈ 0** — this is cheaper/stronger, not smaller |

**Direct deletion from S1: ~2.5–3.5k test lines, ~400 check lines, ~50 breaker cases.** That is
small. **What S1 does not cover:** the 202 liveness tests (12.6k lines) — jobs completing, the right
data stored, tokens refreshed, the queue restored, good messages; two daemons on two worlds against
one account (hole 6); the closures file's fail-open (C217); volume (C38); invariant 5's body-echo
into logs (17 tests, 674 lines) unless GGG text gets a type (declined, #132).

**Its real effect is indirect (the enabler):** today every one of those 12.6k liveness lines (and
the ~90k frontend lines) is written and kept as if it guarded the GGG relationship, because nobody
can prove it doesn't. The census already shows the property: in `simpler-daemon` P1 a core policy
change failed 17 tests, all daemon-local. With the envelope, a bug anywhere else costs a *refusal*
or a wrong answer the one user sees — and the risk-weighted pin rule (constraints report B3/B4)
becomes sound rather than a gamble. **Growth effect: changes the stakes of everything outside the
kernel; changes the growth law of the kernel to O(invariants).**

A further root cause S1 exposes (call it S1b): **~4–6k lines of test infrastructure exist only to make
async glue deterministic** — `door.rs` 2,174 (4 tests + the DSL), `testing.rs` 307 (`ParkingClock`),
`tests/transport.rs` 1,303, the 4 `c160_*` + `c158_a_blocking_task…` harness self-tests, arch-check
10 (50 l) + 12 (119 l) + 14 (34 l) and ~17 breaker cases, and 66 `#[cfg(test)]` items in production
modules. `daemon/life.rs` (229 lines, a pure `Life` machine driven by a 16-line table test) shows
the alternative works here. A sans-IO daemon core (queue + session + kernel as `step(state, event)
-> effects`) would make this machinery unnecessary, not cheaper. This is a re-architecture of the
daemon's ~13k production lines; I rate the infrastructure deletion high-confidence *if* done, and
the doing as large.

---

## S2. Change the growth law: O(findings) examples → O(surfaces) oracles + generators

Per surface, what exists, what the oracle/generator would be, what collapses, and a steady-state
size of *test code* (estimates; ±30% each).

| Surface | Today (test lines, +data) | Oracle that exists | Generator that exists | What would be added | "Ledger of incidents" that collapses | Steady-state code (+data) |
|---|---|---|---|---|---|---|
| GGG wire (daemon + client contract + transport) | 42.9k + client 6.9k | `Door::finish`'s 4 oracles on every journal (journal==wire, `assert_wire_contract`, `assert_paced` — **circular**, it replays production's own limiter — and `assert_never_over_the_limit` vs the counting mock) | none (no seed anywhere) | independent model (PoC 255 l), seeded DST over the door or a sans-IO core with always/sometimes properties; timelines as expect data | wire rows' 8-field tuples; `dispatch.rs`/`refresh.rs`/`bearer.rs`/scenario half of `queue.rs`; the 202 liveness tests become properties ("a rejected token is never sent again", "a restored queue equals the one before the crash, running→failed", "every job terminal or waiting-with-a-reason at quiescence") + a few named seeds | **12–20k** (+2–4k timelines, journals, seeds) |
| Protocol | 1.1k + 8 golden files (9 KB) | exhaustive matches + goldens | — | — (already O(surface)); note C10/C85: only `hello`/`daemon_stop` cross versions, so the other goldens pin a shape no other build reads | — | ~1k |
| Store (facts/intent) | 12.4k | migrations over old files (keep) | 1 proptest (digest) | state-machine model (store as a map; annotations under CAS) | ~73 tests that poke SQL (`UPDATE items SET…`) | **4–6k** (+ old-file fixtures) |
| Plan/pricing | 15.1k | — | 7 `proptest!` | "apply ⊆ plan", budget property; snapshot cases | worked examples in `lib.rs` 4.2k, `listing.rs` 2.3k | **5–8k** (+ case files) |
| Search | 52.9k + 3.8k corpora | `trade_oracle` (C113, rows in TOML), round-trip over `language.toml` | `generated_*` (8 blocks; **4 of the 6 real CI-found product faults**) | missing laws (monotonicity, partition, scope subset, canonical idempotence, translate∘decode); worked examples as snapshot files | `rows.rs` 2.9k, `answer.rs` 2.8k, `pseudo.rs` 2.6k, `counts`, `ranged`, `category`, `percentile` (~15k) → snapshots + laws | **18–25k** (+8–12k snapshots/corpora) |
| Verbs documents | 11.8k | — | — | document snapshots | `documents.rs` 6.6k path walkers | **3–5k** |
| CLI | 38.9k + 9.5k goldens | goldens with `# holds` | — | in-process `lib.rs` + trycmd-like case files (argv + world → golden) | `seat_faults.rs` 5.2k, `search_json`/`price_json` 6.5k | **4–8k** (+6–10k cases) |
| MCP | 9.0k | — | — | one envelope table (if S3's shared serialiser) | 20 tests / 2.6k comparing with `acq` | **1.5–3k** |
| Window + desktop | 9.7k | desktop pages vs `/ask` (already differential) | — | document snapshots; ~8 browser interaction smokes | ~32 browser tests | **3–5k** |
| `acq web` | ~11.6k + 860 KB goldens | — | — | (see S5) | — | **0–1k** |

**Steady state of S2 alone: ~52–82k lines of test code + ~20–35k of data, vs ~201k code + 14k
data today.** Confidence: low-medium (the search figure carries most of the uncertainty: worked
examples are semantic, and not all collapse into laws).

**Growth law.** Today: +52.4k test lines in the last three weeks for +24.0k src (marginal 2.18);
~80–170 `#[test]` added a week, ~5–60 removed. Under S2 a finding becomes **data**: a TOML row (as
`trade-oracle.toml` already does), a seed, a recorded journal, a snapshot file — typically 10–50
lines and no recompile — or a strengthened property (a few lines). Code grows with surfaces and
generator features (new fault kinds), which is sublinear. **Changed growth law**, *if* the
acceptance rule changes from "add a test" to "the property holds over the generator, and a minimal
seed/case is added as data" (C153 already points there for rows; it does not forbid new code).

What S2 does not cover: it is only as strong as its generator (PoC: M13/M14 were nearly blind until
the generator grew; M3 margin, M6 and M11 survived); a model shares its author's reading (PoC §7);
exact examples kill more mutants by count (spec.rs: 23 tests fail on M3, the simulation 0). Keep a
small set of exact examples — as timelines, i.e. data.

---

## S3. Derive, don't duplicate: agreement tests between hand-kept copies

| Hand-kept copies | Tests/checks that exist only for agreement (counted) | One definition that generates the rest | Confidence |
|---|---|---|---|
| CLI `--json` vs MCP documents | 20 MCP tests / 2,554 lines spawn `acq` and compare (`assert_spoken_as`, `each_pricing_read_is_the_document_the_cli_prints`); 8 MCP test files | one `verbs::Document` → one serialiser both adapters call; keep 1 MCP envelope table | medium-high |
| Printed commands vs the parser | 18 tests / 2,058 lines ("…runs as printed", shell spawns; 13 s test time) | offers carry a typed argv built from the clap `Cli`; one quoting fn; property `Cli::try_parse_from(offer.argv())` in-process; keep 1 smoke per shell | medium |
| Help text vs references | references are already generated (good); 8 tests / 499 lines also assert `--help` literals (22 sites) | delete the literals | high |
| Sentence literals vs goldens | 297 multi-word `contains("…")` lines across test dirs; 257 tests carry ≥1; daemon has no goldens (58 tests carry sentence literals) | wording in one golden per surface; stable reason/refusal **kinds** on the wire, asserted everywhere else | high on direction, ~300–600 lines deletable directly |
| Refusal kinds re-asserted per frontend | 17 frontend tests / 2,375 lines touch `not_logged_in`/`unknown_account`; the refusal lines are ~40 sites | one exhaustive refusal enum in verbs, matched without wildcard (compile error per frontend) | medium; ~200–400 lines directly |
| Route knowledge copies | daemon const, client harness, `persist-verify.py`, `tracer-verify.py`, daemon harness `head_exempt` + arch-check 11 (114 l, 8 cases) | `Route` methods + one generated JSON for the Python verifiers (or S6's one checker) | high |
| Kinds tables (`CLIENT_KINDS`, `MOCK_ONLY_KINDS`, `KINDS`) | `c127_every_kind_the_protocol_names_is_a_row_of_the_table` + string-built refusals: 9 `c127_` tests / 576 lines, ~400 deletable | `enum JobKind` with typed params (S4) | medium |
| A doc comment vs a const | `the_protocols_idle_doc_says_the_daemons_default` (greps another crate's source) | const in the protocol crate + intra-doc link | high |
| The `basis` banner in goldens | 119 lines in 30 goldens; ~30 goldens rewritten per table-version bump (e.g. `886ab35be`: 36 src → ~500 test lines) | redact in the golden normaliser, one golden shows it whole | very high (future churn, not stock) |
| AGENTS.md stage list vs `gate.sh`; docs identifiers vs code; *Pinned:* names vs fns | docs-check §3, §8; bothy rule 7; 1,070 test names cited outside code | pins to surfaces, not fn names; stage list generated | medium |
| Journal oracles in 3 languages | daemon harness ~340 l, client harness `assert_journal_holds` ~80 l, `persist-verify.py` 212, `tracer-verify.py` 470 | one checker library (S6) | medium-high |

**Count of lines that exist only to hold agreement: ~6–9k test lines, ~0.4k check lines, ~10 breaker
cases**, plus the future churn of the banner. **Growth effect:** for wording, a changed law — one
edit, one regenerated golden, instead of 8–10 files (frontends §3.2). Conflicts: C202 (the desktop
shares no route, markup or golden with `acq web` — deliberately *not* derived).

---

## S4. Make it unrepresentable: tests and checks that exclude states a type would exclude

| Type / structure | Excludes | Tests made unnecessary | Checks/breakers made unnecessary | Notes |
|---|---|---|---|---|
| Kernel crate owns the client (S1 #1) | a send that skips admission | — | check 15 (105 l, 16 cases), transport rows of check 5 (~120 l est., 24 cases) | owner: C1, C161, and the Not-doing "the limiter as a crate of its own" |
| `Send{Endpoint, Credential}` + `Route` enum (S1 #2) | wrong account/route/excuse | ~6 tests / ~490 l | check 11 (114 l, 8 cases) | |
| Kernel carries (S1 #3) | delayed carry | 1 / 95 | — | |
| `JobKind` enum + typed params | unknown kinds, unrendered paths | ~400 of 576 (`c127_`) | — | wire stays a string; parse at the door |
| `Entry::{Waiting,Running,Ended}` | double end, persist of an ended row | `a_second_end_and_a_second_write_change_nothing` 71, `a_transition_that_cannot_persist_does_not_run` 39, `a_held_result_on_a_row_that_is_not_running…` 118, `a_finished_parent_is_never_finished_again` 57 ≈ 285 | — | friction with a dynamic map |
| Refusal enum (exhaustive) | a frontend missing a kind | ~200–400 | — | |
| `Markup` (escaping by construction) | unescaped interpolation (298 manual `esc()`, 457 `format!` in `web/page.rs`) | hostile-row test → 1 smoke | — | moot if S5 deletes `acq web` |
| Typed argv | unparsable printed commands | most of 2,058 l (→ ~300) | — | |
| Untrusted body type | GGG text echoed into logs | most of 17 tests / 674 l | — | **declined** (#132) |
| `group.rs` `pub(crate)` | a second reader of a group's meaning | — | check 7 (27 l, 5 cases) | |
| `FactsPath` newtype | facts opened by username | — | check 17 (18 l, 6 cases) | |
| clippy `disallowed-methods` (declarative) | raw tokio timers, wall clock in tests | — | checks 12+14 (~150 l, ~9 cases) | moves to an existing tool; needs `#[allow]` at the one site |
| function-level `exclude_re` | drifting mutant anchors | — | check 16 (88 l, 10 cases) + `mutants-compare` breakers | |
| cargo-deny `bans` with `wrappers` (declarative) | "X linked only by Y" rows of check 5 | — | perhaps ~150 l and ~30 cases of check 5 | **unverified** that cargo-deny's wrappers cover workspace path deps as needed |

**Totals: ~1.5–3k test lines; ~700–900 check lines (of 1,362) and ~100–130 of the 206 arch breaker
cases (each ~3 script lines and seconds of the CI critical path).** Confidence medium. Growth effect:
a slower slope — each type closes a class for good; it does not change how findings in liveness
grow.

---

## S5. Delete the code: surface area tested heavily whose need is doubtful now

| Surface | src | tests | goldens | checks/rulings | CI | Evidence on need |
|---|---|---|---|---|---|---|
| **`acq web`** | 12,390 Rust + 561 JS/CSS (`cli/src/web/`) | `web.rs` 8,822 + `browser.rs` 2,114 + 19 inline tests 702 ≈ **11.6k** | 14 files, **860 KB** (73% of all golden bytes), 5,343 lines, ~464 raw-markup `# holds` | C139, C191, the C207 listener's second consumer, arch-check "a page only through the listener" (5 cases), C202's "shares nothing" clause; README tour lines | 72 tests, **65 test-s** locally (of 774), browser starts | C191: "bootstraps development and stays the surface it is"; the desktop window is the GUI direction (C202); 154 commits/month touched it; whole-review: 16 of 20 web tests failed on harmless rewording |
| Three frontends where two share all semantics | MCP 2.8k src | 9.0k | 1 | C14 (agent traffic is allowed and valued) | 33.8 s | **keep** — MCP is the agent door; S3 removes its duplicated tests instead |
| The daemon as a process (hindsight) | ~10k prod | ~12k tests | — | C1, C2, C10, C84, C82… | ~68 `acqd` spawns per run | **declined by the owner** (Not doing: "sending with no daemon … not until the daemon costs a user something measured") |
| The daemon's six "give-ups" | — | `simpler-daemon` audit: **goes 2,125 test lines (5.2%)**, may-stay up to 8,688 (21%) | — | 14+ rulings touched | — | **declined** (Not doing). Key counter-evidence: deleting features deletes far less test code than expected, because tests entangle features |
| Store as the door | 1,431 l outright | — | — | — | — | **declined** (2026-12-06) |
| The mock's breadth (`mockggg.rs` 1,641) | 1,641 | — | — | inv 4 pin lives in it | — | needed by every process test; shrinks only with S2/S1b |
| Platforms (Windows gate 17–18 min CI, winclippy, macOS keyring weekly) | cfg(windows) code | — | — | — | parallel | **keep**: found #136, #260 |
| Governance self-tests | — | breakers: arch 206, docs 63, gate 32, hooks 15, trade 9 | — | — | arch-breakers **914–1,134 s**, the CI critical path | constraints report: zero non-rot catches on unrelated pushes → path-filter (not delete) |

**Deletion if `acq web` is removed (or frozen out of the workspace into an unbuilt archive):
~12.9k src, ~11.6k test lines, 860 KB goldens, 1 arch section + 5 cases, 2 rulings, ~65 test-s and
~27 browser starts per run.** High confidence on the counts; the decision is the owner's (C191 says
it stays; a freeze keeps it as it is with a single smoke). Growth effect: a one-off cut **plus**
removal of one of the three fastest-growing test fronts. Everything else in S5 was already weighed
and declined in `audits/` on the record; I found no new feature with no user that is separable
enough to delete cleanly (the simpler-daemon audit is the warning: features are entangled with their
tests' shared harness).

---

## S6. Runtime verification instead of pre-release examples

**What the rails check at run time today** (`rails.rs:1–60`): the journal (on by default, one line
per send, no token); the dead-token stop (every daemon; a 4xx on a refresh grant stops refreshes
until login); the send ceiling (`ACQ_MAX_SENDS`, **off by default**, live runs only; under it the
first 429/block halts, C218). **No run-time check asserts invariant 1 or 2**: there is no production
`assert`/`debug_assert` of spacing or one-per-lane; the four journal oracles run only in tests
(`harness.rs:945, 1010, 1794`), the client harness, and two Python verifiers after live runs.

**What already acts as a fail-closed runtime safety net:** the ladder. Any 429 closes its lane for
`Retry-After` + a minute; a block closes every lane; a trial goes alone; the same answer doubles the
closure to an hour (C216). So a limiter bug's damage is already bounded *at run time* to ~one 429
per lane per closure. This is the strongest argument that the limiter's exact-number spec tests guard
efficiency more than safety. The one deliberate fail-open is C217 (an unreadable closures file is
read as none).

**The shift:** one journal-checker library (spacing ≥ 200 ms between *carried* starts, one unanswered
per reported policy, no send under a closure, HEAD exactly when unopened, no send on a burned job)
run (a) inside the kernel before every carry — a violation refuses the send, halts the lane, and
journals it; (b) as every test's teardown oracle (it already is, in Rust, in three copies); (c) as
`acqd verify-journal` replacing `persist-verify.py`/`tracer-verify.py`'s invariant halves.

| Becomes unnecessary | Lines | Confidence |
|---|---|---|
| The duplicated journal checkers (client harness `assert_journal_holds` ~80, Python verifiers' invariant halves ~300 of 682, check 11 + cases ~150) | ~0.5k | medium-high |
| Door tests whose only assertion is an invariant the monitor enforces on every send in every test (subset of S1's W/D3) | counted in S1 | — |

**What remains needed:** the monitor's own correctness (small: exhaustive + mutation); liveness (a
fail-closed monitor converts bugs into refusals — something must still check the work gets done);
the store's integrity checks (C47 strict reads exist) and the planner's envelope at apply (C38's
binding plan is already a run-time check: `apply` executes the listed actions or a subset — its
example tests could shrink to the property). Direct deletion is small (~0.5–1.5k); the value is
**assurance in production**, which no pre-release suite gives. Conflicts: C217 (fail-open file),
C218/C25 (an answer halts only under a ceiling; no halt persists). Growth: a slower slope.

---

## S7. Differential and shadow oracles that cost no per-behaviour code

- **`trade_oracle.rs` (536 l + `trade-oracle.toml` 494 l)** is already the model: every captured site
  search, translated and re-asked; each disagreement is a TOML row with a finding; a new or vanished
  one fails. It covers **missed matches only** (captures hold what the site returned, not what it
  excluded). Overlapping hand code: the other `trade_*` files (~4.5k) partly re-assert per-clause
  translations the oracle already exercises across captures. **Estimate 1–2k deletable**, low
  confidence (I did not trace overlap clause by clause). It is also the suite's slowest test (35 s;
  138 MB of duplicated `include_str!` fixtures in the binary, timing report).
- **Live journals** (`RUN-LEDGER.md` ~100 rows; `runs/` gitignored, none in the clone): replaying a
  redacted corpus through the kernel and an independent model deletes nothing by itself; it is what
  **licenses** replacing literal-number spec tests by the model (S2). Not-doing note: the owner kept
  GGG's text verbatim in the journal; redaction of account ids is needed before committing any.
- **Old-vs-new side-by-side** over the owner's real store (private; a developer-machine or nightly
  check, never the gate): build the previous tag and HEAD, ask the query corpus (`language.toml`
  + saved searches) on the same world, diff answers; every difference must be named in the commit.
  This replaces the *refactor-protection* role of hand examples (the role that locks the design) at
  O(1) code, but not the specification role for intended changes. **Slope change, little direct
  deletion.**
- **The C++ predecessor**: C110 allows black-box comparison of behaviour (never transcription);
  needs a headless runnable C++ app (unknown). Low value at this stage.

---

## S8. Stage-fit non-testing: no automated pin beyond one regenerable snapshot

Areas where a regression is visible to the one user, cheap, and the design is moving (constraints
report risk map: wording, help, layout, `acq web`, the desktop's look). What would go:

| What | Size | Kept instead |
|---|---|---|
| Sentence literals in tests (beyond one golden per surface) | ~300–600 lines directly; touches 257 tests / 24.8k lines (only the literal lines go) | the golden |
| `# holds` facts that are sentences (vs numbers/ids/routes) | a share of 943 lines (est. half) | the golden diff, read in review; a commit hook that requires each changed golden be named in the message |
| Wording-named tests (`_says_`, `_names_`, `words`, `help`, `_text_`…) | **upper bound** 474 tests / 32.0k lines (cli 14.3k, search 7.6k); my estimate of wording-only among them **30–40% → ~10–13k** | one golden per surface, seats |
| `acq web` markup goldens (if not deleted under S5) | 860 KB → ~100 KB text projection | projection snapshot + 3–5 smokes |
| Desktop browser tests of layout (not interaction) | ~32 tests; keep ~8–10 interaction | window-crate document snapshots |
| History-named tests (`step_`, `oq`, `first_seat`, `cliNN`) | 25 / 2,261 | rename or retire under S2 |

**Estimate ~10–20k lines deletable**, low-medium confidence. The guards against *agent* slips stay
(blind regeneration: `tree` stage, `ACQ_UPDATE_FIXTURES` unset, a golden-named-in-commit hook; the
seats and the cold review, which the record shows catch what pins do not — 17 of 30 serious findings
were caught only by a cold read). **Growth effect: changes the law for wording findings** — a wording
finding is fixed with no new pin. Conflicts: C153 (implied "every finding leaves a pin"), C154
("a worker that cannot name Y keeps X" — "no pin; the golden shows it" must be an admissible Y),
C122 (golden facts), C182.

---

## S9 (found in the code). Two more shifts the brief did not list

- **S9a — the protocol is not a cross-version contract.** C10 is single-version and C85 says a
  response "is read by a client of the same contract and promises nothing about an unknown field";
  only `hello`/`daemon_stop` are a stable plane. Frontends and daemon share the protocol crate's
  types, so the compiler holds agreement. The wire goldens beyond the stable plane, and part of the
  contract-identity machinery's *tests*, pin a shape no other build reads. Small (1.1k lines + 9 KB),
  but it is the clearest case of a pin with no consumer. Keep them only as a review aid.
- **S9b — the async-determinism harness (S1b above)**: ~4–6k lines + 3 checks exist to make tokio
  glue deterministic; a sans-IO core makes them unnecessary.

---

## (a) Ranking

Lines are *unnecessary* test/check lines unless marked "→" (replaced by cheaper code/data).
Overlaps exist (S1's caller-trust tests are also S4's; S3's kinds table is S4's); the combined
figure in (b) removes double counting.

| Shift | Direct test lines made unnecessary | Checks / cases | Data/goldens | Confidence | Effect on growth |
|---|---:|---|---|---|---|
| **S2** oracles + generators + data | ~120–150k → 52–82k code + 20–35k data | — | data grows instead of code | low-medium | **changed law** (findings → data) |
| **S8** stage-fit (wording/layout) | ~10–20k | — | −0.5–0.8 MB | low-medium | changed law for wording findings |
| **S5** delete/freeze `acq web` | ~11.6k (+12.9k src) | 1 section, 5 cases, 2 rulings | −860 KB | high (counts) | one-off + removes a growth front |
| **S3** derive | ~6–9k | ~0.4k lines, ~10 cases | banner churn gone | medium | changed law for wording fan-out |
| **S1+S1b** envelope + sans-IO core | ~2.5–3.5k direct; ~4–6k harness if S1b | ~0.6k lines, ~60 cases | — | medium | **changes the stakes** for all non-kernel code (enables S8/S2); kernel → O(invariants) |
| **S4** types | ~1.5–3k | ~0.7–0.9k lines, ~100–130 cases | — | medium | slower slope |
| **S7** differential | ~1–2k | — | +journals | low | slower slope; licenses S2 |
| **S6** runtime monitor | ~0.5–1.5k | (check 11) | — | medium | slower slope; production assurance |

By effect on the growth law: **S2 > S8 ≈ S3 > S1 (indirect, but the precondition for S8 to be safe)
> S4 > S6 ≈ S7 > S5 (one-off).**

## (b) Combined steady state

Today: ~215k lines = ~201k test code (26.7k inline + 174.5k `tests/`) + ~14k fixtures/goldens.

If S1 (with the monitor), S3, S4, S5 (freeze `acq web`), S8 and S2 were adopted, de-duplicated:

| | Low | Central | High |
|---|---:|---:|---:|
| Compiled test code | 50k | 65k | 82k |
| Data (goldens, cases, corpora, seeds, timelines, journals) | 18k | 25k | 35k |
| **Total** | **68k** | **90k** | **117k** |
| Governance checks (arch-check 1,362 l) | ~400 | ~550 | ~700 |
| arch breaker cases (206) | ~70 | ~90 | ~110 |

Error bars are honest-wide: the search crate alone swings ±8k; S2's daemon figure depends on S1b
(the sans-IO core) being done. **The structural claim is firmer than the number:** in steady state,
code grows with surfaces (~10) and generator features; findings add data. At today's finding rate
(~100+ tests/week ≈ 15–17k lines/week), data growth would be ~1–5k lines/week, not compiled, not on
the edit→result path.

## (c) The strongest argument against each of the top three

**S2 (oracles + generators replace examples).** *Skeptic:* "A model is the author's reading of the
spec; a generator finds only what it generates; exact examples are what actually kill mutants, and
the owner reads examples, not properties." *Evidence:* partly for the skeptic — the PoC simulation
missed M3 (margin), M6, M11, while `spec.rs` failed 23 tests on M3; the PoC model and driver shared
one author and needed five fixes of its own. Partly against — random-seed properties found **4 of the
6** real product faults in the CI record; example tests almost never fail in CI on a product
regression (constraints Part 3); and the PoC found a *latent kernel defect that an example test pins
as correct* (`mixed_scope_and_accountless_sends_use_the_shared_state`). Answer: keep a small set of
exact examples as **timelines (data)**, model-check the model against replayed live journals, and
judge the generator by sometimes-coverage and mutation. The evidence favours S2 but not "properties
only".

**S8 (no pin for wording/layout).** *Skeptic:* "Words are this product's behaviour — agents read
them through MCP (C14), and the seats found real faults in wording (C116 came from seats; #521 named
'invariant 3' to a user). Without pins, agents will regress wording silently." *Evidence:* the
faults cited were found by **seats, cold reviews and the owner**, not by literals; `no_ids.rs`
(1 test) missed #521. A regenerable golden per surface *does* show every wording change in the diff;
what goes is the 8–10-file fan-out. For MCP, the tool text is a generated reference golden — keep it.
The skeptic is right that blind regeneration is the risk; the answer is a commit hook requiring each
changed golden be named in the message, not literals. Evidence answers it, with that guard.

**S1 (the envelope).** *Skeptic:* "It deletes almost nothing (~3k lines), it grows the kernel, the
owner declined 'the limiter as a crate of its own', and the dangerous bugs live in glue — route
naming caused the 2024 incident, the dispatcher decides re-sends, the account in a key can disagree
with the bearer. A typed API is what t5 and lanes-1 already tried at 18k and 6.5k test lines each."
*Evidence:* the census agrees it deletes little directly (2.0k of 22k scenario lines are wire
safety). But the trace shows exactly **seven** holes and each is closable by a type or by moving one
decision inward; and its purpose is not deletion — it is to make the risk-weighted standard for the
other ~190k lines *sound*. The Not-doing line declines the crate as a means to no-daemon sending,
not for verification; it is still the owner's call. The skeptic is right that S1 alone is not worth
it as a deletion; it is worth it as the precondition for S8 and the daemon half of S2.

## (d) Conflicts with rulings (owner decisions)

| Shift | Rulings it changes |
|---|---|
| S1 | **Invariants 1, 3 (where "never sent again" is held), 4's pins**; C1 (crate table/edges), C15, C161 (one seam), C217 (fail-open closures file vs a fail-closed interlock), C226/C225 (hand-off and carry), the daemon Not-doing "the limiter as a crate of its own" |
| S1b | C158 (door, census), C160 (retired; its check), C157's harness, check 10/12 |
| S2 | **C33 (the limiter's spec is test tables — the model would become the spec)**, C153 (findings as rows, extended to seeds/data), C154 (a generator/property as a "held by"), C122 (one binary per crate; goldens with holds), B2 fixed seed in the push gate |
| S3 | C46 (compatible), **C202** (desktop deliberately shares nothing with `acq web`), C116, C153 |
| S4 | C1/check 5 (to cargo-deny), C127, C159, C200, C201's check, C85 (typed kinds at the door), Not-doing #132 (typing GGG text) |
| S5 | **C139, C191** (acq web stays), C202, C207 (listener's second consumer), P2 (two consumers) |
| S6 | **C217**, C218, C25 (no halt persists; an answer halts only under a ceiling) |
| S7 | C79 (governed inputs: captures), C110 (C++), C228/live-run skill (journals as fixtures) |
| S8 | **C153, C154, C182, C122** (every finding leaves a pin; holder required to retire) |

## Gaps and what I did not do

- The safety/liveness split is my reading of 371 test names and docs (regex + manual review of the
  W/D3/S5 groups); a kill matrix from `cargo mutants` would replace it with evidence.
- I did not verify cargo-deny's `wrappers` semantics on workspace path dependencies.
- The S2 and S8 steady-state figures are judgement per surface, not counted item by item.
- `trade_oracle` overlap with hand trade tests was not traced clause by clause.
- No figure here was built or run; the PoC kernel arm's measurements are reused as cited.
- From memory: nothing used. No memory note bore on this task.
