c3c5bbfaf — the source fixes address all three prior findings, but the fix-round done-when is incomplete because the new place-specific remedy lacks its required golden.

Findings:

- **P3 — `crates/acquisition-verbs/src/refresh.rs:1197`, shape 2:** The new “click Refresh on its row to go on” remedy has no golden or wording assertion; the changed golden exercises a filter request and checks only “click Update.” **Client input:** accept a map tab’s pages offer, then press Stop. Pin that stopped request’s sentence in the verbs crate, including its available row remedy. Real accounts encounter this supported path whenever they stop a place download; the finding concerns regression coverage, with no runtime defect established.

Cases the brief accepts:

- One window-owned refresh runs at a time under C232.
- Update and the regenerated bulk-pages offer retain their one-day cutoff, so continuing need not refetch recently downloaded places.
- A replacement offer requires another click and recompiles before submission; displaying it sends no GGG traffic.

What I did not check and why:

- Gate status, test results and browser behavior: **not verified**, because execution was prohibited.
- Live GGG behavior and the real store were outside the review scope. All source and fixture evidence was read at the named commit.

Nitpicks for unlikely cases: none; the sole finding is a small coverage gap on an ordinary supported path.

Prompt or brief obstacles: none.
