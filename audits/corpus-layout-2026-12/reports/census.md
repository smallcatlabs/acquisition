## census: what repeats in a held corpus, above one string

On the owner's copy, about 10.1 MB holds the 44,008 items in a hash-consed form. That is 230 B an item, against 7,380 B in the held corpus today. Projected to a million owner-shaped items it is 173 to 230 MB. **The item records decide the outcome, not the tables.** A record is 158 B and grows linearly; it is 69% of the bytes at 44,008 items and 69 to 89% at a million. All of this is computed from counts. Nothing here was built or timed.

**Program:** `crates/acquisition-search/examples/spike-census.rs`, a new file; nothing tracked was changed. It loads the pc live corpus with `Corpus::load_split`, the way `corpus-bytes.rs` does. It keys each composite value by a 128-bit hash of a length-prefixed canonical encoding, with numbers compared bit for bit. Growth is counted along a shuffle seeded at 7 (splitmix64, the same shuffle `corpus-bytes` uses). Each run was a single run, single-threaded; peak RSS was 343 MB for owner and 944 MB for w113000, so no run needed the lock.

**Outputs**, all in `<scratch>/census/`:
- `<scratch>/census/census-owner.jsonl`
- `<scratch>/census/census-onepass.jsonl`
- `<scratch>/census/census-w113000.jsonl`
- `<scratch>/census/model-owner.json` (also `model-onepass.json` and `model-w113000.json`)
- The model script is `<scratch>/census/model.py`.

The owner files hold counts and game templates only.

**Synthetic worlds:** onepass and w113000 give every item its own icon and almost every priced item its own price. w113000 also stops gaining new templates and properties after about 8k items. Their growth exponents show how the generator works, not how real stashes grow. Use owner's.

### 1–3. Composite values (owner; growth fitted as distinct ≈ a·n^b over 1k/2k/5k/10k/20k/44,008)

| Table | occurrences | distinct | a | b | b over 20k→44k |
|---|---:|---:|---:|---:|---:|
| `Line`, whole | 141,764 | 26,187 | 28.3 | 0.646 | 0.524 |
| `Line` without text and numbers | 141,764 | 7,240 | 59.9 | 0.457 | 0.319 |
| `Line.text` | 141,764 | 24,550 | 29.5 | 0.636 | 0.516 |
| `Line.template` | 141,764 | 6,507 | 56.6 | 0.453 | 0.313 |
| `Property`, whole (properties) | 114,625 | 10,498 | 17.3 | 0.600 | 0.585 |
| `Property`, whole (requirements) | 36,493 | 658 | 71.2 | 0.214 | 0.128 |
| `Property.text` | 151,118 | 11,092 | 30.1 | 0.552 | 0.555 |
| whole requirements list | 44,008 | 2,305 | 5.54 | 0.568 | 0.508 |
| `Item.requires` | 19,304 | 2,304 | 5.49 | 0.569 | 0.508 |
| `Item.texts`, whole map | 44,008 | 2,184 | 13.5 | 0.486 | 0.328 |
| `Item.texts`, single values | 51,776 | 2,227 | 13.9 | 0.485 | 0.331 |
| `Item.flags` lists | 44,008 | 71 | 6.5 | 0.225 | 0.152 |
| `Item.sockets` lists | 44,008 | 842 | 1.02 | 0.630 | 0.616 |
| `Item.unread` lists | 44,008 | 1 | | | |

- **Lines:** the 13,105 lines that occur more than once cover 90.8% of all line occurrences.
- **Unread:** no item has any. onepass has 10 items with one and w113000 has 140.
- **Rebuilt text:** a property's text is always its pieces joined, and a value's piece is always its value: 0 exceptions each. `requires` matches the requirement lists one for one (2,304 against 2,305).

### 4. Bodies

There are 35,619 distinct bodies among 44,008 items, and 11,583 items (26.3%) share a body with another item. Leaving out the note barely matters (35,610 and 11,596).

The share is high for:
- Normal/MapStash: 65% of 9,795
- Currency/PremiumStash: 74%
- Normal/FlaskStash: 72%
- Unique/NormalStash: 86% of 160
- Gems: 27 to 36%

It is near 0 for:
- Rare outside map tabs: 0 to 0.9%
- Unique/UniqueStash: 2.8% of 5,695
- Magic flasks: 0.4%

Rare/MapStash is 16%. The table by kind is in `census-owner.jsonl`, in the lines `"bodies by kind"`.

### 5. String namespaces (owner: occurrences / distinct / distinct bytes / mean length)

| Namespace | occurrences | distinct | distinct bytes | mean length |
|---|---:|---:|---:|---:|
| icon | 44,008 | 4,975 | 852 KB | 166.7 |
| typeline | 44,008 | 5,957 | 157 KB | 16.2 |
| base | 44,008 | 2,416 | 40 KB | 14.4 |
| name, unique | 8,792 | 1,076 | 16 KB | 14.6 |
| name, other rarity | 8,743 | 6,239 | 81 KB | 12.9 |
| note | 184 | 93 | 1.6 KB | 16.3 |
| template | 141,764 | 6,507 | 326 KB | 37.3 |
| row template | 5,894 | 863 | 39 KB | 48.8 |
| line text | 141,764 | 24,550 | 1.05 MB | 38.4 |
| property name | 151,118 | 551 | 16 KB | 12.8 |
| property value | 152,987 | 8,063 | 73 KB | 4.6 |
| `Piece.text` | 455,038 | 8,625 | 89 KB | 6.1 |
| texts value | 51,776 | 2,227 | 259 KB | 113.5 |
| class word | 44,028 | 63 | | |

- **Names:** names of other rarities grow almost linearly (b 0.92) but are small in bytes.
- **Places:** 3,345 place ids and 285 place names. Realm, kind, league, container and `tab_type` each have between 1 and 15 values. A whole `Place` has 3,919 distinct values against 3,359 locations, because a socketed item's place also names the item it sits in. The `Facts` location fields mirror the `Place` fields exactly.

### 6. Shape (owner)

- **Items per location**, as locations/items:

  | Items in the location | locations | items |
  |---|---:|---:|
  | 1 | 648 | 648 |
  | 2–4 | 1,049 | 2,937 |
  | 5–16 | 1,098 | 9,334 |
  | 17–64 | 430 | 14,276 |
  | 65–256 | 118 | 11,237 |
  | 257+ | 16 | 5,576 |

  That is 3,359 locations.
- **Per item and per line:**
  - Lines per item: mean 3.22, p99 10, maximum 21; 12,976 items have no lines.
  - Properties per item: mean 2.60, p99 11.
  - Numbers per line: mean 0.89. 27,220 lines have none, 104,603 have one and 9,183 have two; the maximum is 7.
- **Numbers:** 95.8% of line and row numbers are integers that fit in i32. 3.9% have at most two decimals, and 0 are `None`.
- **Ids:** `Facts.id` is always 64 hex characters (44,008 of 44,008), so it fits in 32 binary bytes.
- **Derived values:**
  - `Classed`: 63 distinct values.
  - `Category`: 67 distinct values, by its `Debug` text.
  - `Priced`: Is 554, None 43,454, Open 0, with 77 distinct whole values.
  - `Sited`: 3 distinct values.
- **Fields always or never set:** `removed_at` is never set (live corpus). The cell is set on 42,206 items, and 1,802 items are socketed in another item.

### 7. The 21.7% of lines whose text is not its template refilled

I reproduced the audit with `corpus-bytes`'s own `restated` rule: 110,996 of 141,764 lines (78.30%) rebuild exactly. Each of the 30,768 failing lines was classified by matching the template's words against its text:

| Cause | lines | share of the failing lines | Example: template, then a synthetic text | Simple exact rule? |
|---|---:|---:|---|---|
| A plus sign the template lacks | 28,521 | 92.7% | `# to Maximum Charges`, shown as `+1 to Maximum Charges` | yes: one sign bit a slot |
| Decimals the f64 loses | 2,133 | 6.9% | `Base duration is # seconds`, shown as `2.50` or `20.00` | yes: a decimals count a slot |
| Several rows with a plus sign | 75 | 0.24% | multi-row templates contain `\n` themselves | yes, same rule |
| Several rows with decimals | 16 | 0.05% | (as above) | yes |
| Slot holding digits the search does not read; numbers empty | 22 | 0.07% | `Prefix#`, shown as `Prefix05` | no: store the text |
| A thousands separator | 1 | <0.01% | `#x Vivid Crystallised Lifeforce`, shown as `1,234x` | the rule could cover it; stored |

- **What a wider rule recovers:** the rule is "a sign flag and a decimals count a slot, `\n` kept from the template". It rebuilds 30,745 of the 30,768 lines, which is 99.93% of the failing lines. That leaves 23 line texts to store (11 distinct, 159 B).
- **Causes that never occurred:** several rows on their own, a `None` number, a template with no `#`, a range, and a word in a slot.
- **Where the format byte can live:** it is almost a property of the template. Templates paired with their formats give 6,605 combinations against 6,504 templates.
- **Other worlds:** onepass and w113000 show the same causes.

### Bytes for the normalised form (owner, computed)

**Assumptions:** a reference is 4 B, a number is f64 plus a 1 B format byte, and a closed word is 1 B. These texts are rebuilt rather than stored: `Property.text` from its pieces, `requires` from the requirement list, the item-level and monster-level rows, and line text by the wider rule. No interner hash index is counted; one would add about 10 B per distinct entry, roughly 1 MB, if reloads intern incrementally.

**The item record is 158.3 B:**

| Part | bytes |
|---|---:|
| id | 32 |
| 12 references: name, typeline, base, icon, note, texts map, flags list, sockets list, requirement list, unread list, place, holder | 48 |
| scalars: rarity, frame, ilvl, stack, reqlevel, unidentified tier, monster level, cell, presence bits | 16 |
| three i64 timestamps | 24 |
| class 2, category 2, price 4, site 1 | 9 |
| offset and counts into the line/property references | 6 |
| 4 B per line and per property | 23.3 |

**The tables, at 44,008 items and projected to a million** (columns: bytes now; at 1M with the full fit; at 1M with the last segment's slope; at 1M growing linearly):

| Table | entry | 44,008 | 1M, full fit | 1M, last segment | 1M, linear |
|---|---|---:|---:|---:|---:|
| string pool (40,886 strings; icons are 41% of it) | bytes + 4 | 2.07 MB | 10.7 MB | 6.9 MB | 47.0 MB |
| lines (26,187) | 12 + 9/number | 0.60 MB | 4.7 MB | 3.2 MB | 13.5 MB |
| properties (10,498) | 8 + 4/value + 5/piece | 0.29 MB | 1.9 MB | 1.8 MB | 6.5 MB |
| places (3,919) | 24 | 0.09 MB | 2.1 MB (linear) | 2.1 MB | 2.1 MB |
| all other tables | | 0.10 MB | 0.5 MB | 0.4 MB | 2.2 MB |

| Total | 44,008 items | 1M, full fit | 1M, last segment | 1M, linear ceiling |
|---|---:|---:|---:|---:|
| records | 6.97 MB | 158.3 MB | 158.3 MB | 158.3 MB |
| tables | 3.14 MB | 20.0 MB | 14.5 MB | 71.3 MB |
| **total** | **10.1 MB (230 B/item)** | **178 MB** | **173 MB** | **230 MB** |

Places are projected linearly in every column, on the assumption that more items means more tabs.

**What decides it:** first the record, and within it the 32 B id, the 24 B of timestamps and the 48 B of references. Next is the string pool, mostly icon URLs averaging 167 B. The line and property tables are small.

**Caveats:**
- The exponents come from subsets of one account's items. A million-item account spans more leagues than this one, so the linear column is the safe one.
- None of this prices what a search needs on top of these tables, or the cost of rebuilding text per query. A pattern ask could run once on each distinct line rather than on every occurrence.
- In the synthetic worlds, unique icons and prices push the totals to 337 B an item (onepass) and 272 B an item (w113000).
