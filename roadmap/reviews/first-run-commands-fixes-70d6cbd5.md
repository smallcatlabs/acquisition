70d6cbd5e — The fix round’s done-when is not fully met. All six findings were addressed, but the CLI regression test misses the original failure path.

### Findings

- **P2 — `crates/acquisition-cli/tests/apply_loop.rs:928` — Shape 2.** The ceiling stages a fault during the second apply, leaving the original replan failure unpinned. Restoring `next: next?` at `plan_cmd.rs:937` would discard the successful first round when another client clears the persisted policy, yet this test would still pass. Stage a refused replan and assert that its failure document retains the completed round and count. Real accounts with concurrent policy edits encounter this occasionally.
- **P3 — `crates/acquisition-verbs/src/refreshes.rs:119`.** The new public `show` method bypasses the account and open-round restrictions that `clicked` and `look` enforce. A Rust caller can install account B’s round in account A’s `Refreshes`, after which A’s Stop can cancel B’s job, or replace an open refresh and lose its continuation. Keep this insertion private and exercise Stop through an account-bound entry point. Only a hand-made caller meets this today.
- **P3 — `README.md:341–344` — Shapes 1, 6.** The walkthrough describes discovering a Path of Exile 2 league immediately before instructing readers to keep and refresh it under `pc`. Following those commands for a PoE2 league writes the wrong realm into the persisted policy. Use a realm placeholder or explicitly distinguish the two realms. Ordinary PoE2 readers encounter this.

### Cases the brief accepts

- An existing league retains its narrower coverage.
- Another job’s requests remain unsent by this run, and an apply submitting nothing ends it.
- Concurrent applies can submit the same request between checking and submitting.
- A successful ledger result without a running daemon cannot advance the refresh.
- Desktop Update still starts one round, and MCP exposes neither command.
- The held job failing before replanning remains outside the required test staging.

### What I did not check

Execution, fixture regeneration, test results and gate status — **not verified**, as requested.

### Nitpicks

The public `show` finding concerns a hand-made caller and is a practical nitpick today. The README finding affects ordinary readers.

### Brief and review prompt

The brief should distinguish a refused replan from a subsequent apply fault when specifying the JSON regression test.
