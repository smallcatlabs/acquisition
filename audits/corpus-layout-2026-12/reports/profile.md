## Where a warm search's time goes

The goal was to see which costs of a warm ask a denser layout would remove, and which belong to the answer pipeline and would survive any layout.

**Main result.** Two of the asks are not slow because of evaluation:
- `empty` is serial bookkeeping on the caller's thread: one function, `answer::subject`, takes 98% of its wall time.
- `counted` is that same bookkeeping (37%) plus the counts table (62%). Both run once per match on the caller's thread.

The other six asks are bound by the per-item evaluation loop. For `line`, `total`, `pattern` and `sorted` that mostly means regex.

Issue #556 is one quadratic loop: `placed()` checks each scope place with `out.contains(&place)`.

### Method
- **Example program:** `crates/acquisition-search/examples/spike-profile.rs`, a new file; nothing tracked was changed. Its modes are `loop` (one ask repeated so it can be sampled), `time` (median of 11 runs, by the crate's worker rule and on 1 worker) and `replica` (copies of the serial work, timed outside the crate). It was built with line tables into `target-prof`, and a dSYM was made for it.
- **Sampling:** `sample` at 1 ms on the looping process. Every frame was expanded into its inlined chain with `atos -i`, so functions inlined into `matched_on` (`subject`, `ordered`, `placed`) show up by name.
- **Shares:** these are the caller thread's samples, which is wall time.
- **Milliseconds:** these are shares multiplied by my own timed medians, so they are computed, not measured directly.
- **Conditions:** timed runs held the lock with no rustc running. Load average was 3.5 to 5 because other experiments were running. My 1M medians sit about 5–15% above the audit's: empty 237, line 124, total 351, facts 67, pattern 300, counted 643, priced 57.6, sorted 144 ms. Sampling slows the loop by roughly 25%. Shares tolerate that; the absolute numbers come from the unsampled timed runs.

### 1. Wall-time buckets at w1000000 (caller thread, % of wall, then ms)
"Eval" here is the caller's own share of evaluation plus the time it waits at `join` for the slower worker runs. Together that is the evaluation's critical path.

| Ask | eval (own + waiting at join) | `subject` | other serial | spawn | ms by bucket |
|---|---|---|---|---|---|
| empty | 0.4% | **98.0%** | `Matching::join` 1.0% | <0.1% | subject ≈232 |
| line | 55.9 + 28.7 = 84.6% | 13.4% | `stacked` 1.2% | <0.1% | eval 105, subject 17 |
| total | 62.0 + 34.1 = 96.1% | 3.4% | – | – | eval 337, subject 12 |
| facts | 34.6 + 16.5 = 51.1% | **42.2%** | `stacked` 4.2% | 0.1% | eval 34, subject 28, stacked 3 |
| pattern | 66.4 + 26.7 = 93.1% | 6.1% | – | – | eval 280, subject 18 |
| counted | 0.2% | **37.0%** | **counts 61.7%** | – | counts 397, subject 238 |
| priced | 14.4 + 10.8 = 25.2% | **72.0%** | 1.8% | 0.1% | subject 41, eval 15 |
| sorted | 49.7 + 24.4 = 74.1% | 12.1% | **`ordered` 12.3%** | 0.1% | eval 107, ordered 18, subject 17 |

Scope resolving, `prepare`, `aged`, building rows, `coverage` and dropping the answer are each under 0.5% when no places are named.

The owner's world (measured: 3,359 places, 44,008 items) shows the same pattern:

| Ask | median ms | `subject` | other serial | eval + join-wait | spawn |
|---|---|---|---|---|---|
| empty | 14.2 | 97.7% | – | – | – |
| counted | 28.4 | 44.9% | counts 53.6% | – | – |
| facts | 3.26 | 48.1% | – | 44.2% | – |
| line | 3.91 | 10% | – | 85% | – |
| total | 15.5 | 2.9% | – | 96% | – |
| pattern | 9.24 | 2.0% | – | 95% | – |
| priced | 0.38 | 15.1% | – | 72.8% | **6.6%** |
| sorted | 4.04 | 9.7% | ordered 4.9% | 82% | – |

**The evaluation loop split by leaf, all threads (measured):**

| Ask | split |
|---|---|
| line, sorted | regex in `bind::TextTest::holds` 35–36%; `group::truth` and `Asked::of` about 15%; `derive::Numbers::slot` 8%; allocation 8%. |
| total | `group::truth` 19%; regex 19% plus `holds` code 18%; `eval::sum` and `Read::of` about 15%; `group::Mod::reached` allocation 6–9%. |
| pattern | `TextTest::holds` about 66% (regex and its inlined code); `eval::outcome` 29%. |
| facts | `eval::texts` 24%; `outcome`/`truth` 25%; **allocation 25%**, which is `texts`/`outcome` building vectors for each item. |
| priced | `eval::present` 60%; `evaluated` 18%. |
| empty, counted | Evaluation is only a few ms over the whole million. A third of it is the `truths`/`matches` vectors growing (realloc memmove). |

On the questions you asked about inside the loop (measured):
- **Hashing** inside evaluation is about 0%.
- **The `Vec<Outcome>` cloned per match** is under 2%.
- **`truths`** costs O(items) pushes plus the memmove when runs are joined. In the replica, all the per-item vectors together (the `0..n` scope, matches, `at`, the order) take 5.8 ms at 1M.
- **Regex pool contention:** in `line` I see `pthread_mutex_trylock` and `Sync::get_slow`, about 2%.

### 2. Why `empty` and `counted` cost what they do
- **`empty`** (measured) spends almost all its time in `answer::subject` (answer.rs about line 2590), which runs serially on the caller's thread.
  - **The seen-set** (about 190 ms of 232): for each match, `corpus::coordinate()` allocates 4 owned Strings, the item's place strings are hashed with SipHash, and duplicates are dropped again.
  - **The sort** (about 23 ms): `sort_by_key` over the matched places calls `coordinate()` and an `order` lookup on every comparison, so it is O(P log P) with 4 allocations each time.
  - **Replica at 1M** (measured): the owned-coordinate set takes 190 ms. Keyed by borrowed `&str`, it still takes 155 ms. Only reading the strings' first bytes takes 23 ms. A dense place number with a bitset takes **0.28 ms**. So both the allocation and the chasing of each item's own place strings are costs a layout removes. At the owner's world, `subject` is 50% sort and 45% seen-set.
  - **More workers give nothing** because evaluation is already about 1% of the ask. 1 worker: 247 ms; 10 workers: 237 ms.
- **`counted`** (measured) is `subject` (238 ms) plus `counts::field_table` over every match (397 ms), also serial.
  - Per match, `buckets_of` calls `class::Classed::names`, which allocates a Box/Vec: 12% of wall.
  - `bucket_of` runs `eval::outcome` twice (has-check and undecided-check, through `unread_for`): 13%.
  - `bind::legal` does a linear search of a closed list: 7%.
  - Each match also gets a `String` for its `Of::Text` and a SipHash into `HashMap<Of,Pile>`.
  - `counts::league_twins` adds about 10% (hashing and allocation per match).

### 3. Issue #556: places named in the scope
Over the owner's world, `priced` takes 0.38 ms unscoped and 13.5 ms when the scope names all 3,359 places (timed). By sample share:
- **`answer::placed` is 71.3% (about 9.6 ms):** `if !out.contains(&place)` is a linear dedupe, so O(P²) string comparisons, about 5.6M of them.
- **`Corpus::within` is about 11% (1.5 ms):** every ask rebuilds a `HashSet<Coordinate>` of every location, with 4 allocations each, then filters all locations against the named set.
- **`Corpus::coverage_of` is 3.8% (0.5 ms):** O(listings × places) `any`, plus clones.
- **Routes about 4% (0.5 ms):** `Router::request` clones the whole scope, all 3,359 `ScopePlace`s, for every count that has a route. Measured inside `counted` (`Router::request` alloc, 0.8%).
- **Every ask pays the same overhead when scoped:** timed, about +12 to +15 ms over the owner's world (empty 14→26, line 3.9→19, counted 28→43).
- **At 1M with 10,000 places:** scoped `priced` takes 161 ms against 58 ms unscoped. That fits the P² term: 9.6 ms × (10k/3.4k)² ≈ 85 ms.

### 4. Floors if only the serial costs are fixed (computed; the per-item loop kept as it is, 10 workers)
These remove `subject`, `stacked`, `ordered` re-evaluation and the counts pass from the critical path:

| Ask | today (ms) | floor (ms) | bound by |
|---|---|---|---|
| empty | 237 | **about 8–10** | evaluation (1 worker about 10–15 ms, 10 workers a few ms) plus about 6 ms of O(items) vectors |
| counted | 643 | about 405 with only `subject` fixed; **about 50–60** with the counts pass also made cheap or parallel | inferred |
| priced | 58 | **about 16** | |
| facts | 67 | **about 35** | |
| sorted | 144 | about 127; about 109 if the sort key is kept from evaluation | the key is re-evaluated by regex today |
| line | 124 | about 106 | evaluation |
| pattern | 300 | about 282 | evaluation |
| total | 351 | about 339 | evaluation |

So `line`, `pattern`, `total` and `sorted` miss 100 ms on evaluation alone. For those the levers are the regex per line (the line selector is a regex on each line's template text, which a layout with interned templates could resolve to ids once per ask; inferred) and the work split.

The waiting-at-join share is 24–34% of wall for the evaluation-bound asks. `matching` cuts the items into 10 equal runs, and this machine has 4 performance and 6 efficiency cores, so the caller waits for the slowest efficiency-core run. Taking work from a queue in chunks instead could cut these asks by perhaps 25–30%. That is inferred: `total` is 1,559 ms on 1 worker and 351 ms on 10, a 4.4× speedup.

**Which serial costs grow with what:**
- **O(matches):** the `subject` seen-set; the counts pass and `league_twins`; `ordered` (`eval::scalar` per match); `stacked` (`any` over matches); building `at`.
- **O(items):** the scope's `0..n`, `truths`, the memmove in `Matching::join`; about 6 ms at 1M in the replica.
- **O(P log P), P = places matched:** the sort in `subject`.
- **O(P²), P = places named:** `placed`.
- **O(all locations) per scoped ask:** `within`.
- **Per ask:** 9 thread spawns. At the owner's `priced` that is 6.6% for spawning plus about 3% for freeing stacks at join (around 40 µs). It only matters on small scopes.

### What I could not attribute
- About 0.5–2% per ask lands in `matched_on`'s own body or demangles to odd names (`Outcome::H_::matched_on`, which is a closure inside the sort in `subject`).
- I do not have the seen-set/sort split of `subject` at 1M from samples, because the 1M samples were taken with the first build's dSYM. The split comes from the replica: 190 of about 232 ms is the seen-set.
- I did not measure the efficiency-core explanation for the join wait. The thread-to-core mapping is unobserved.

### Raw files
Everything is under `<scratch>/profile/samples/`:
- **1M:** `m-<ask>.sample.txt` and `m-<ask>.report.txt`.
- **Owner:** `o-<ask>.*`; scoped to all places: `op-{empty,priced,counted}.*`.
- **Timings:** `m-all.time.txt`, `o-all.time.txt`, `op-all.time.txt`, `mp-priced.time.txt`.
- **Replicas:** `o-replica.time.txt`, `m-replica2.time.txt`.

The tools are `<scratch>/profile/analyze.py` (re-running it needs the dSYM that matches the binary that was sampled), `<scratch>/profile/run-sample.sh` and `<scratch>/profile/run-time.sh`.

The lock was never stale; other experiments held it now and then, and I waited.
