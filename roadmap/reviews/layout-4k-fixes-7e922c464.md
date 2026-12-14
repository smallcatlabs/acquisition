`ebad44855^..7e922c464` — the fix round’s prior findings are fixed or explicitly left untaken with reasons; full done-when completion cannot be confirmed from source alone.

- **P3 — [price.rs:69](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/price.rs:69), shape 1:** “A load reads each row of the league once” overstates the optimization. Concrete persisted-input case: a full load reads live tabs through `pricing_tabs_digested`, then reads wanted tabs again through `narrow_pricing_frame`; shared parents can also be read in multiple batches. Limit the once-per-league claim to the frame’s head, or remove this clause. Maintainers and agents reading the module doc meet this misleading description during ordinary maintenance; it causes no runtime regression.

Cases the brief accepts:

- Incorrect stored hashes may duplicate values; equality checks prevent substitution.
- Worst-case memory beside `named` and the dirty-memory ceiling are recorded without acceptance bars here.
- Derived one-shot peaks fall outside the memory cap imposed specifically on kept loads.

What I did not check: gate, tests, CI, timing and memory execution are **not verified**; this was a source-only review, without inspecting external measurement worlds.

Nitpicks: the documentation finding above is a wording nitpick.

Brief: the ask-regression criterion should explicitly name the worlds it covers.

Plan: nothing obstructed this review.

Prompt: nothing obstructed this review.
