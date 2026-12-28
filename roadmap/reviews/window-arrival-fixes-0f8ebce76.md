0f8ebce76 — both prior findings are addressed, but the fix round’s done-when does not fully hold; execution not verified.

- **P3 — [crates/acquisition-store/src/lib.rs:1230](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-store/src/lib.rs:1230), shape 7:** Removing the JSON type guard makes the row reader treat boolean counts as integers, disagreeing with the planner. Concrete upstream input, preserved by ingest: a never-fetched page with `"metadata":{"items":false}` and no stored items. SQLite extracts `false` as integer zero, so the window reports an empty page; the snapshot’s `Value::as_i64` returns `None`, so the planner fetches it. Preserve the JSON integer check alongside the new range handling, and pin agreement through ingest. This requires synthetic upstream metadata or a hand-made store.

- **P3 — [crates/acquisition-search/src/places.rs:566](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/places.rs:566), shapes 1 and 3:** Excluding gone characters from pending leaves the footer’s “every character has been updated” claim wider than its evidence. Concrete persisted input from a valid upstream listing: a deleted or expired character with `fetched_at == None`, both listings seen, and no other pending places. The character remains counted, so [window.rs:690](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-window/src/window.rs:690) claims it was updated. Keep unfetchable characters out of pending, but make the completion sentence describe that property rather than assert every character was fetched; pin this completed-footer case. A real account retaining such a listed character meets it on every display once other fetches finish.

- Accepted case: deleted and expired characters are skipped rather than fetched; that exclusion itself is correct.
- Accepted case: orphan pages cannot be fetched without their parent and no longer count as pending.
- Accepted case: Update leaves map and unique pages out, with their pending count reported separately.

- What I did not check: builds, tests, browser behavior, the gate, or live GGG responses, as instructed. No goldens or references changed in this commit.

- Nitpicks: the first finding requires unrealistic metadata. The second concerns wording alone, but is reachable with supported GGG flags.

- Brief change: supply a fixed snapshot of the referenced issue’s body and comment so an outside reviewer can inspect those inputs without network access.
