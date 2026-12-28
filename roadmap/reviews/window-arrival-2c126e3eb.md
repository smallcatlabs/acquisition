efb561852^..2c126e3eb — the brief’s done-when are implemented in source and tests; execution not verified.

- **P3 — [crates/acquisition-store/src/lib.rs:1225](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-store/src/lib.rs:1225), shape 7:** The new SQL numeric reader disagrees with the planner’s `Value::as_i64` reader and can fail the entire tabs document. Concrete upstream input: a listing entry containing `"metadata":{"items":9223372036854775808}`, which ingest preserves as persisted input. SQLite labels its JSON type `integer` but extracts a floating-point value; reading it as `Option<i64>` fails, whereas the planner treats it as no usable count. Both readers must give the same verdict for every accepted metadata value without making an irrelevant count break the listing. This requires a synthetic upstream body or hand-made store state; ordinary game counts cannot reach it.

- **P3 — [crates/acquisition-store/src/filter.rs:10](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-store/src/filter.rs:10), shape 1:** “The planner spends no request on what a list does not say is to come” overstates the shared rule. A previously fetched tab has `still_to_come == false`, yet an ordinary client request without an age deliberately fetches it again. Narrow the sentence to the shared exclusion of empty pages, or remove it; preserve forced refresh behavior. Every ordinary repeat refresh contradicts the sentence, though only maintainers meet this wording.

- Cases the brief accepts:
  - A list scrolled to its end may move as the available height changes.
  - A later click may replace the single retained round, offer or refusal.
  - Update leaves map and unique pages out; the footer reports them separately.
  - A round found elsewhere with several leagues or none retains its existing unscoped presentation.

- What I did not check: builds, tests, browser execution, the gate or live GGG behavior, as instructed. The CLI/MCP goldens and references have no changes in this range; the changed round fixture matches the source changes.

- Nitpicks: both P3 findings—the first needs an unrealistic numeric input; the second concerns wording alone.

- Brief/prompt change: include the referenced #702 body and comment, or identify their fixed snapshot, so those inputs are available to an outside reviewer.
