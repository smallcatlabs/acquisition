269d104cb^..b9e997a6f — The brief’s done-when is not fully met. The Stop test misses the required routing case, and two error paths lose information.

### Findings

- **P2 — `crates/acquisition-cli/src/plan_cmd.rs:694,911` — Shape 7.** A failed replan discards the JSON reports of every completed apply. If another client clears the persisted policy while the first job runs, that job can succeed and change the store, yet `next?` returns the replan fault before its document reaches `rounds`. Preserve completed applies and the terminal fault in one counted document. This affects real accounts with concurrent policy edits, occasionally.
- **P2 — `crates/acquisition-verbs/src/refresh.rs:1495–1498`.** A later apply that submits nothing loses its explanation when `go_on` returns `false` and `ended` reports the previous successful job instead. If another client holds every newly revealed page, the terminal reports the holding job, while `Round` reports the preceding success and remaining work without explaining why it stopped. Preserve the final apply’s explanation alongside the accumulated changes. This affects accounts with overlapping refreshes, occasionally.
- **P2 — `crates/acquisition-verbs/tests/daemon.rs:795–796` — Shape 2.** The Stop test checks `is_of(first)` and then calls `round.stop()` directly. Reverting `Refreshes::stop` to matching only the current job would leave this test green. Exercise the actual lookup with the earlier job ID and assert that the later job is cancelled. A stale page during an ordinary multi-round refresh is the intended case, once the window adopts it.
- **P3 — `crates/acquisition-cli/src/cli.rs:993` — Shapes 1, 6.** The keep help says bare `acq refresh --apply --to-end` fetches the league just kept. With Standard already covered and Hardcore newly added, the bare command cannot resolve a unique league. Name the realm and league in the example or qualify the advice, then regenerate the reference. Ordinary multi-league accounts encounter this.
- **P3 — `README.md:340–345` — Shape 3.** The new-league walkthrough still directs readers to rewrite the entire realm and apply repeatedly, without mentioning either new command. Retain the reviewed-plan workflow but point readers keeping a whole league to the safer additive command and the automatic refresh option. This affects ordinary readers adding a league.
- **P3 — `crates/acquisition-verbs/src/refresh.rs:1128–1129` — Shape 11.** “Until its step” puts roadmap sequencing in a current code comment. State that Update starts one round and retain the issue reference. This affects maintainers only.

### Cases the brief accepts

- A previously named league retains its narrower coverage, even when the caller requests a whole league.
- A request held by another job remains unsent by this run. An apply submitting nothing ends the run.
- Concurrent applies can both submit a request between checking and submitting, as the existing frontend-side spend ruling accepts.
- A successful job read from the ledger without a running daemon cannot advance on the observed connection.
- The desktop still starts one round, and MCP exposes neither new command.
- The held job failing before replanning is explicitly outside the required test staging.

### What I did not check

Execution, fixture regeneration, test results and gate status — **not verified**, as requested. The protocol diff against `602c7bb81` is empty.

### Nitpicks

The roadmap wording in `refresh.rs` is a nitpick. The help and README findings are wording defects in ordinary use.

### Brief and review prompt

The brief should specify how a replan fault after a successful apply appears in JSON. It should also distinguish testing earlier-job membership from testing Stop through the caller that receives the job ID.
