`roadmap/briefs/desktop-window-g1.md` at `2ad9c07d2dcb095eb8858ba844d74cd0d0872b96`: a builder can start, but the benchmark workload and acceptance gaps need clarification.

- **Done when, first bullet — changes what gets built.** Absence of `read_corpus` in twelve lines does not establish that the check builds no header. At this commit, moving the existing implementation into a helper would satisfy that grep and preserve the unchanged C98 tests while retaining the cost the goal removes. Replace the textual condition with a requirement covering the complete call path: only store identity, `Store::revision()` and intent revision are read.

- **Decisions 5 / Done when, benchmark — changes what gets built.** The benchmark leaves its query and rows request unspecified, so materially different workloads can satisfy it. `examples/scoped-cost.rs` fixes `pseudo.total_life>=70` and requests every item in the largest tab; this brief instead says “a query” and “a page of rows,” without fixing the limit, fields or sort. Specify those inputs and require a nonempty result for the shown-item measurement; this is the first experimental input the builder must guess.

- **Find first, sort help — changes what gets built.** The command misses the MCP schema that describes accepted sorts. Running it returns four CLI files and no MCP file, although `crates/acquisition-mcp/src/params.rs:140` says sort takes “a value or … none”; its quotes are escaped in the Rust string. Search `sort` without requiring adjacent literal quotes, and explicitly require updating the MCP schema alongside the CLI help and `--describe`.

- **Decisions 1 — wording.** The claim that account identity changes only through response ingest carries tree knowledge without its discovery command, contrary to C174’s rule about brief contents. The relevant evidence is the profile write in `acquisition-store/src/lib.rs` and the revision contract in `acquisition-store/src/corpus.rs`; none of “Find first” searches those writers. Add a command locating account writes and their revision handling.

- **Find first, query evaluations — wording.** “Every evaluation of a query” overstates what the command finds. It includes unrelated `pseudo::matching` and `Reach::matching`, while missing direct evaluations such as `show.rs`’s `eval::asked` call. Narrow its description to the corpus matching entry points needed for this change, or expand the search if every evaluator is intended.

- **What I did not check and why:** I did not build, run tests, execute examples or the gate, inspect live CI, or fetch GitHub issues; this review was restricted to the committed tree and read-only discovery commands. I found no contradiction with the named rulings or invariants.

- **What got in the way:** The working tree changed during the review, so subsequent substantive checks used the named commit explicitly. No aspect of the prompt impeded the review.
