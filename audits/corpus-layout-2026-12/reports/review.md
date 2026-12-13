Goal: find what is wrong, missing or needlessly complicated in the #202 corpus layout draft before the owner reads it. I read only; nothing was built, run or changed. Tags: [code] read in code, [report] from a report, [inference] mine.

## Findings, by severity

**1. The page conflates what is kept with what a corpus makes at each load (high).**
- The draft's `Row` holds price and site numbers, the page says the place once, and "the kept form becomes the page".
- C98 says no price is kept. `kept.rs:44-48` says place, price and the tab-type unread are remade at every load [code].
- Four things are not functions of the kept key [code]:
  - the place (`LocationPlace`, `corpus.rs:710`), which a rename or a fetch changes without moving a row
  - `tab_type_unread`, appended to `item.unread` at `corpus.rs:1056`
  - a holder's name from another location (`corpus.rs:1595`)
  - price, site and `public` (`Held::joined`, `corpus.rs:469`)
- With price in an immutable `Arc<Page>`, a reprice rebuilds every page of a league. Today it clones the items (`corpus.rs:121-138`) [code]. At a million that is a second corpus alive [inference].
- Instead: `PageBody` is exactly what the key's bytes say. A per-corpus placement sits beside it: `LocationPlace`, the tab unread, an `Arc<[Joined]>` price column and the few cross-location names.
- Then `advance` carries a body on key equality alone, a reprice writes about 10 MB, and every `Arc::make_mut` goes.

**2. The lineage tables are shared mutable state with no stated synchronisation (high).**
- `Holder` releases its lock before evaluation (`corpus.rs:2260-2264`), so an ask reads corpus N while `advance` appends for N+1 [code].
- Append under concurrent readers needs a lock, `unsafe`, or a dependency [inference]. A lock breaks "never waits for another's evaluation".
- Instead: remove the sharing. A corpus holds `Vec<Arc<Segment>>`, each frozen at publish. `advance` adds at most one segment. The value-to-id index lives in the `Holder` slot under its mutex.
- This also fixes symbol stability: a resolve bitset is sized by the corpus's own segments. Two holders are two lineages.

**3. The proposed kept form is unmeasured, and the quoted load figure belongs to another form (high).**
- The 78-128 ms "fresh read" is one file with global tables [report: pages].
- The draft's per-location page with a local table must intern at load. The prototype's interning cost 2.5-2.9 s single-threaded at a million [report: pages]. Today's kept load is 1.1 s [report: audit].
- A one-shot `acq` ask pays this every time and gains nothing from interning [inference]. At the owner's scale the prototype's build is 106-114 ms against today's 90 ms load [report].
- Instead: spike the real kept form before step 3's wide diff. Use page-local tables, each value's hash stored in the page, parallel decode then intern. Bar: one-shot ask time at the owner's scale and kept load at a million, both no worse than today.

**4. The id index and `gone` are outside every measurement (medium-high).**
- `ids` is a `HashMap<String, usize>` of 64-character ids (`corpus.rs:2409`), made at the first `shown` or `held` call, which a resident window makes [code]. That is about 150 MB at a million [inference].
- `gone` is `HashMap<String, Left>` (`corpus.rs:505`) [code]. The audit README counts neither [code]. The draft lists `gone` as a risk and never mentions `ids`.
- Instead: the id index becomes positions sorted by the 32-byte id, about 4 MB. `gone` becomes sorted fixed records. Step 0 measures the owner's gone-to-live ratio.

**5. Step 2 adds a field that step 4 deletes (medium).**
- A location's items already lie together and `ranges` exists (`corpus.rs:99-106, 2390`) [code]. `subject` receives matches in corpus order (`answer.rs:2590`) [code].
- Instead: step 2 builds the location table, with `order`, `ranges` and `pages` as vectors by location number. Matches map to locations by a cursor walk over range starts. No `Held` change, and step 4 keeps all of it.
- Location numbers must cover header locations, including empty and retired ones and parent tabs, so "page number IS place number" is wrong as worded (`pages_of`, `locations`) [code].

**6. A fast path must return the four-valued `Outcome` for every term on every item (medium).**
- `evaluated` tallies `[Matched, Failed, Lacked, Undecided]` for each term, plus `together`, `picked`, `carried` and `truths` (`answer.rs:2993-3040`) [code]. Bitset intersection alone does not give the terms block.
- Neither measured world has unread items [report].
- Instead: a fast path runs only on rows with an empty unread list on a page with no tab unread. Every other row takes the general path, so three-valued logic exists once.

**7. The test premise is overstated, and the oracle already exists (medium).**
- The search crate's tests are 43,787 lines, but about 24 sites touch `.items()` or `Held`. The rest go store, `Corpus::load`, answer [code].
- `held_to_fresh` already compares every loaded corpus to `Corpus::derived_fresh` (`tests/common/mod.rs:270`) [code].
- The hazard: if the reference is also built in normal form, a lossy intern is invisible [inference]. Examples are `-0.0`, a NaN payload, and the prototype's dedupe by `Debug` text [report: pages].
- Instead: the reference stays plain `Vec<Held>` and equality is decode-and-compare. For fast paths, `common::answer` answers each ask twice, fast paths off and on, and compares the whole `Answer`.

**8. Budget arithmetic (medium).**
- Building while the old corpus is alive keeps 2x "forever" under both allocators [report: alloc]. An in-flight ask or an `advance` forces that.
- So the bar is all-in steady bytes at or below about 500 B an item, including `ids`, `gone`, `Made` and places.
- Evaluation's transient is 98.6 MB at a million [report: audit]. That is 40% of the new corpus, and it is per concurrent ask.
- The "1.0x dropping first" figure is the footprint artefact the alloc report describes [report: alloc]. The pages report shows 111 MB against 243 MB of zones. Use zones and dirty.
- The 3.5x headline is the derived or `all` path's push-grown vector, not landings [report: alloc, audit].

**9. Missing 100 ms risk: a sort over every match (low-medium).**
- `sort:name` on an empty query sorts a million items. The prototype's `sorted` did not show that case [inference].
- Instead: rank distinct symbols once, then select the top k for the page asked.

## On the framing
- I would build the normal form at item level, not `Held` with interned leaves. Variant A is about 500-700 B an item in about 3M small allocations, with no margin at 2x [inference].
- Body dedupe leaves 74% of items at full cost [report: census].
- Display read from the kept file or the store breaks C98's single basis and C212's "a miss is never an error" [code].
- Staging option: table rows start as today's `Line` and `Property` structs behind an opaque `LineRef`. Records are 69-89% of the bytes [report: census]. Structs in the tables cost about +90 MB at the fit and +270 MB at the linear ceiling [inference]. Compact them only if the vocabulary measurement demands it.
- `ItemRef`, `LineRef` and `PropRef` should be `Copy` handles with private fields. They return only `&str`, numbers, handles and ids, never `&Line`, `&Vec` or `&Place`. `Shown::Line(&Line)` (`derive.rs:779`) and `window.rs:375` (`-> Option<&Held>`) must change in step 3. Compiler-driven privacy makes that diff agent-friendly.

## The three changes
1. Split the page into a kept body and a per-corpus placement with a price column. `advance` carries a body by key.
2. Freeze tables per corpus as segments, with the interner under the Holder's lock.
3. Before step 3:
   - spike the real kept form's load
   - widen step 0 to count `ids`, `gone`, the evaluation transient and one-shot ask time
   - do step 2 through the location table
   - keep the plain-`Held` reference and the twice-answered ask as oracles

## Tried to break, could not
- **Lineage-owned tables over process-wide ones.** Sound.
- **Storing shown text over the rule.** 5-14 MB against 23 exceptions [report: census].
- **A self-contained kept page over a store dictionary.** A dictionary is a dependency the key does not state. The stated reason is too strong, but the choice holds.
- **`Unread.line` indexes.** They survive, because per-item line order is kept.
- **The "doubled" rule.** It bounds garbage and runs through `Corpus::load`, a tested path.
- **Continuation offsets.** Prefix sums over pages give the same total order.
- **Membership `all`.** It needs only a `Page::of(&[Held])` builder and no carry, as today.