0a65eb5a7 — design needs revision; the implementation done-when are not met by this brief-and-ruling-only commit.

Findings, most severe first:

- **P2 — [roadmap/briefs/window-refused.md:46](/Users/tom/Development/GitHub/smallcatlabs/acquisition/roadmap/briefs/window-refused.md:46), shape 7:** Whether a retry replaces the daemon depends on the previous displayed fault rather than the current refusal. Concrete case: an older daemon holds the store; Try again encounters a transient hello failure, replacing `Held` with `Door(Unresponsive)`; after communication recovers, the next click skips `connect` and merely rediscovers `Held`, requiring another click to replace the daemon. Each click must reassess the account and take the use door when that assessment finds the store held; the displayed error must not determine recovery rights. A real account can meet this after a transient local daemon communication failure.

- **P3 — [roadmap/briefs/window-refused.md:89](/Users/tom/Development/GitHub/smallcatlabs/acquisition/roadmap/briefs/window-refused.md:89), shape 1:** “Changes no file” contradicts the daemon startup mechanism the retry invokes. Concrete case: hold the world lock without a daemon and retain the log from an earlier run; the attempted daemon appends its startup refusal to that log in `crates/acquisition-daemon/src/daemon/start.rs:339`. Scope the requirement to leaving the facts and intent unchanged, allowing diagnostic writes. A real account can meet this while a store-writing command runs; an empty-world fixture would conceal it.

Cases the brief accepts:

- Failure to bind the listener or start the browser can remain terminal-only because the proposed page cannot display it.
- A command holding the world lock is left running; recovery waits for its completion.
- The facts door’s documented holder-change races remain accepted under its existing rulings.

What I did not check and why:

- Tests, browser layout, migration execution and gate status: **not verified**, as execution was prohibited.
- External issue and CI status claims were not independently checked; review used the supplied issue, commit and local source. No upstream GGG response handling changes here; the relevant inputs are persisted store state and local daemon failures.

Nitpicks: the second finding concerns an overbroad acceptance criterion, with no demonstrated product harm.

Prompt change: distinguish design readiness from implementation completion in the requested first-line verdict when the reviewed commit contains only a brief and ruling.
