`roadmap/briefs/layout-5.md` at `99020f983`: a builder could begin profiling, but should not start implementation until the acceptance bar and oracle entry are clarified.

Findings, most severe first:

1. **Done when — changes what gets built.** The timing criterion weakens the owner-approved design without naming a ruling that permits it. `corpus-layout-design.md`, decision 10, requires all nine asks under 100 ms **on one thread**; this brief explicitly gives one-worker results “no bar.” A build taking 90 ms with workers and 300 ms on one worker could satisfy every done-when line and miss the approved target. Smallest change: restore the one-worker bar, or cite the owner’s explicit replacement of it.

2. **Decision 6 / Find first — changes what gets built.** “The tests’ one door” is not an existing entry through which every test ask passes. `tests/common/mod.rs::answer` forces routes on, `on_workers` calls `answer_on` separately, `tests/answer.rs::c115_an_answer_unasked_carries_only_the_routes_a_next_step_hangs_on` deliberately bypasses that helper, and `tests/next.rs` calls `Asked::answer`. The first implementation guess is where the oracle belongs without changing those requests or comparing different clock readings. Smallest change: name the comparison entry, require preservation of each request and a shared comparison time, and add a discovery command for direct answering calls that must reach it.

3. **Done when / Find first — changes what gets built.** The referenced row-4k commands cannot produce all the newly required measurements. `corpus-bytes.rs::warm` passes `None` for workers even when `--workers` is supplied; `measure.py::reload` measures `empty`, the fixed `WORST_ASK = "named"`, and idle, without a `total` case. Smallest change: explicitly include the necessary measurement-tool changes and give commands producing eleven warm one-worker answers and the additional worst beside `total`, while preserving the existing row measurements.

4. **Inputs / Done when — changes what gets built.** The brief omits the final platform readings promised by the approved design. `corpus-layout-design.md`, decision 11, says Linux and Windows are read once at step 5 and recorded; this brief requires only the Mac’s worlds and gate. Smallest change: add the platform-reading commands and committed evidence requirement, or name an owner-approved deferral.

5. **Find first, pattern command — wording.** The command does not find the principal places where patterns meet text. Running its commit-qualified equivalent finds no `eval.rs` hits, although `eval.rs:798` and `:805` call `test.holds`; it also returns unrelated `Context::is_matches` and describe-search code. Smallest change: add a search for `\.holds\(` and tell the builder to distinguish text comparisons from numeric and group comparisons.

6. **Find first, asks command — wording.** The command fails as written with `fatal: unable to resolve revision: -A30`. Smallest change: move the option before the pattern: `git grep -n -A30 'fn asks' -- crates/acquisition-search/examples/corpus-bytes.rs`.

7. **Goal / Decision 1 — wording.** The brief carries measured and historical conclusions without their discovery commands, contrary to C174, the rule that briefs carry commands rather than their output. Examples are “Three do not yet,” the distinct-line population, and “the one fault of this series.” Smallest change: replace those conclusions with commands locating the relevant row, census and fault record, retaining the general motivation.

What I did not check and why: I did not build, run tests, execute benchmarks, inspect private worlds, or query current CI, as this was a read-only review of the specified commit. Performance feasibility remains unverified. Static reading found no proposed invariant or forbidden dependency-edge violation.

The brief’s unnamed oracle door and indirect measurement recipes made its implementation requirements harder to establish. Nothing additional in the prompt obstructed the review.
