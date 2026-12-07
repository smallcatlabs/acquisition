Fable 5.2, a model of the author's family, read-only, on the owner's question whether a read of another scope could resolve what three sampling reviews had not; the session's hypotheses were given to it. Saved whole, its paths made relative to the repository's root.

# Audit of the `listing` step (`c9acab65..2fdf33a9`): verdict, driver, tables

Read-only; nothing was run except `git`, `gh issue view` (37, 491), `tools/bothy.py show`, and two read-only `python3 -I` reads of committed reference JSON. No test was run. Everything below is from reading code unless marked *inferred*.

Paths are from the repository's root. Short names used in the tables:

- `site.rs`, `listing.rs`, `game_side.rs`, `shop.rs`, `pricing.rs` = `crates/acquisition-plan/src/…`
- `price.rs`, `corpus.rs`, `class.rs`, `derive.rs`, `eval.rs`, `words.rs`, `bind.rs`, `describe.rs`, `answer.rs` = `crates/acquisition-search/src/…`
- `price_cmd.rs`, `search_cmd.rs` = `crates/acquisition-cli/src/…`
- `snapshot.rs`, `store lib.rs` = `crates/acquisition-store/src/…`
- search tests = `crates/acquisition-search/tests/seat_faults.rs`; CLI tests = `crates/acquisition-cli/tests/seat_faults.rs`; plan tests = `crates/acquisition-plan/unit/tests/…`

## 1. Verdict: (a) close as it stands, with the remainders below filed

- **The rule is right.** All twelve rows agree with their T-claims (section 4). One row says `none` slightly past its claim, in a case no account is likely to hold.
- **The last fix round holds.** I checked all four fixes of `2fdf33a9` by reading; none introduces a new instance.
- **The search-side field has one source.** `site::of` → `Sited` → `Row` → `site_words` → the CLI row, the web cell and the window cell. No second code path says `site` there.
- **What is left is enumerated, not sampled.** Every remaining instance falls in one of three groups:
  - the store state "tab fetched, never listed", which the refresh planner does not produce (it lists before it fetches; `crates/acquisition-plan/src/lib.rs:2035`);
  - item bodies GGG does not send (a missing or non-string field);
  - older sentences outside the step's scope that the new field now makes contradictable.
- **One departure from the brief is pinned as intended.** Brief decision 2 ends "An item no listing state covers is undecided, as `tab.public` is". For the never-listed tab, `site` is undecided but `tab.public` is *lacked*, and the search test pins that (N1 below). It needs the rare state, so I would not hold the close for it; it belongs in #491.

Remainders to file:

1. **Widen #491** into "a tab's visibility is one four-state fact, and every reader matches it". Today it names `judged`, `left_aside` and one plan test. It should also name:
   - N1 (`tab.public` lacked instead of undecided);
   - the relation sentence "the game states nothing";
   - the search's `-has:priced`, pinned at search tests `:2098`;
   - `counts.by_game_statement` and `priced_tabs_public`;
   - the unread note in such a tab.
2. **New issue, likely to be met:** `site`'s reason for a stack whose class is not established should defer to the class's own reason (N5, and it dissolves N6 and the bestiary case left in the last commit).
3. **New issue, likely to be met:** six older sentences that `site` can now contradict (section 6, S13 to S18). The commonest is `price list` calling an unpriced item in a public tab "unlisted" while its row says `site: search`.
4. **New issue, test hygiene:** one golden holding `--describe site` whole and the three hints by equality (section 7).
5. **Note on the rule, no action needed:** N9 and N7.

## 2. The common driver and the structural answer

**Driver.** The fix rounds introduced a new state, "not known", into representations that had no room for it. So the state exists only as a convention each reader must remember, and each reader was written two-valued.

- **The flag.** `GameSide.public: Option<bool>` already used `None` for "no stash to publish". Round 1's fix (`9e2d932d`) gave `None` a second meaning at the one source (`listing.rs:1434`). The flag has ten reading sites in three crates, and they tell the two `None`s apart five different ways:
  - by location kind (`Container::seen`, `listing.rs:1827`);
  - by `tab_name.is_some()` (`price_cmd.rs:636, 706, 952`);
  - by `source.is_none()` and not `residue` (`unseen`, `listing.rs:1394`);
  - by a let-else on two options (`site.rs:300`);
  - by `place.kind == "stash"` plus the price's reason as a proxy (`eval.rs:394`).
- **The class.** "Class not established" is an empty `Vec` inside `Stack::Of`, guarded by `!classes.is_empty()` at `site.rs:408` and `:416`, plus a predicate added in round 3.

Rounds 2 and 3 found those readers one at a time. The whole set is one command: `git grep -n '\.public\b' -- 'crates/*/src'` returns 14 lines in plan and search.

Both not-known states are rare in a real account. Three rounds were spent in a corner real use does not visit, while the likely contradictions (S13 to S18) sat outside the diff and were never sampled.

**Candidates weighed.**

| Candidate | What it removes | Cost and wire shape | Findings it would have prevented | Recommendation |
|---|---|---|---|---|
| A. One value for a tab's visibility: `Public / NotPublic / NoStash / NotKnown`, from one pure function of `(location, &GameSide)`, matched with no wildcard | The five conventions above; the `left_aside` inference; the price proxy in `eval.rs:394`; the "asked only of a tab read" contract on `public_word`; the second derivation at `price_cmd.rs:960-978` | **No wire change is needed.** The four states are derivable from what the report already serializes (location kind, `tab_name` present, `public`), so `GameSide` keeps `public: Option<bool>`. `reference/listing-report-schema-3.json` and the round-trip tests (plan `listing.rs:762, 941, 1503-1506, 1960`; `crates/acquisition-cli/tests/price_json.rs`) stand. Files: `listing.rs`, `site.rs`, `price_cmd.rs`, `price.rs`, `corpus.rs`, `eval.rs`. `Place.public` is `#[serde(skip)]` (`corpus.rs:428`), so no JSON moves. No golden moves if behaviour is kept | Round 2 #1 (residue), round 2 #5 (reference resolver, if it matched the value), round 3 #1 (the sentence), N1. It makes #491's choice one visible arm. It would not have prevented round 1 #1 (the source), the wording findings, or the class findings | Yes, as the first commit of #491's step, not in this one |
| B. One function from "which fact is missing" to refresh advice | Little: `eval::reason` (`eval.rs:1703-1735`) is already the one place a hint is chosen, by `Part`. The class/site disagreement was closed by `ClassGap::hint` in `2fdf33a9` | — | — | Already true; no change |
| B′. `site` stops saying why a stack's class is open: one state, one reason pointing at `undecided(class)`, no refresh advice of its own | `Classed::body_may_settle` (one caller, `price.rs:293`); the hidden `Stack::Of([])` state and its two guards; the six-stack test matrix | `site.rs`, `price.rs`, `class.rs`, one search test, two plan cases. One `site_undecided` sentence changes. Keep the variant name `StackClassUnread` and its kept byte 11 (`price.rs:1109`) so no word on the wire moves | Round 1 #4, round 2 #4, round 3 #3 and #4, N5, N6 | Yes, as remainder 2. A removal |
| C. Every site-visibility sentence behind `site::of` | — | Not possible whole: the plan crate cannot know a stack's class (`site.rs:7-8`). For the listing report the only site fact is the tab's visibility, which is A. For `shop.rs` and `price_cmd.rs`, the cheaper move is to remove the claim from the sentence | — | Folded into A and remainder 3 |
| Nothing | — | — | — | Right for the close itself |

**What verifies A and B′ without a sampling review:** a match with no wildcard arm on the new value at every reader (the compiler lists them), plus one table-driven test whose helper matches every `Classed` variant exhaustively.

## 3. The hypotheses

- **H1, confirmed, but it is the symptom.** Every instance is a not-known state with no variant of its own. New instances: N1, N3, N4 (flag); N5, N6 (class); N7, N8 (texts).
- **H2, confirmed, and wider than the range.** In the range: `unseen` (`listing.rs:1400-1402`) and `UNCOVERED` (`price.rs:222`) are two sentences for one fact. They agree today. Outside the range: S13 to S18.
- **H3, confirmed with one reader still not brought along.** `eval.rs:394-396` reads `Place.public`. The range's diff of `eval.rs` adds only `Site` lines and leaves that arm as it was.
- **H4, confirmed in part.** The two tests review 3 named are now pinned by equality. The rest are in section 7. Two assertions pin a not-known as a known absence (search tests `:2098-2099`).
- **H5, confirmed for this flag.** It is the root of round 2 #1, #3, #5, round 3 #1 and N1. Other fields of the same shape:
  - `Joined.public` and `Place.public` (`price.rs:590`, `corpus.rs:429`): `None` means character, removed, no frame, or flag not known.
  - `Stack::Of(vec![])` (`site.rs:266`): the empty list is a hidden state.
  - `SiteGap::Uncovered` (`price.rs:167`): three causes, one sentence that says "its tab".
  - `Effective.kind == "none"` (`listing.rs:1640`): "nothing applies" and "not known whether the game's text applies" (#491).
  - `Said::Unreadable` (`site.rs:210`): three causes. Safe for a tab's name (all go to row 10); assumed for a note (N7).
  - Not of this shape: `Note` (three explicit variants built exhaustively at `site.rs:314-320`), `Sited` (four), `Classed` (seven), `Realm`, `socketed`.

## 4. The twelve rows against the ground truth

| Row | Code | Claim | Holds? |
|---|---|---|---|
| 1 PoE2 undecided | `site.rs:397` | T4: the site read was PoE1's | Yes |
| 2 character or tab not public: `none` | `site.rs:401` | T1, T25: a listing entry carrying `metadata.public: true` is the whole condition. `is_public` (`listing.rs:1373`) reads exactly that | Yes. It is the stash channel only: T34 shows forum-posted items from non-public tabs on the item search (see S18) |
| 3 socketed: `none` | `site.rs:405` | T26: 107 socketed gems, none listed | Yes |
| 4 stack of Stackable Currency alone: `none` | `site.rs:406` | T26 | Yes, as T26 is worded. The evidence is thin: the committed snapshot of 2026-09-07 holds one such stack in a public tab, a Scroll of Wisdom; T26 counts eight |
| 5 Incubators taken as an item | `site.rs:414` | The capture | Yes, and well evidenced: the 2026-09-09 capture has stash-channel rows for more than 20 incubator bases, labelled both `exact` and `no_price` |
| 6 other stacks undecided | `site.rs:422` | Q10 | Yes. The snapshot holds no divination card or fragment stack in a public tab, so no committed capture can settle them. This is the commonest undecided a real player meets |
| 7 note unread undecided | `site.rs:428` | T29 | Yes |
| 8 note a ratio or `~skip` undecided | `site.rs:432` | T19 (one item), T10 | Yes, conservative |
| 9 ratio-named tab: `none` with no note | `site.rs:439` | T11: two tabs, 126 items, two rows, both self-noted | Yes for an ordinary tab. See N9 for a substash |
| 10 tab `~skip` or unreadable: undecided | `site.rs:457` | T11's invalid name was seen for a ratio alone | Yes, conservative |
| 11 substash not of a priced unique tab: undecided | `site.rs:469` | T30 | Yes. A public unique or map tab with no price in its name is undecided: common, and honest |
| 12 otherwise `search` | `site.rs:481` | T30, T18, T11, T29, T3 | Yes. See N7 for a note the site may read where the parser does not |

## 5. The fact table

Marks: **(a)** found and fixed in the range; **(b)** found and left; **(c)** new.

| Fact | From the store | States, with every not-known | Carried as | Hops where states merge or not-known becomes a value |
|---|---|---|---|---|
| Realm | `PricingFrame.realm` (`snapshot.rs:452`) → `Realm::parse` (`listing.rs:1904`) → `price.rs:893`; reference join `price.rs:962` | pc, xbox, sony, poe2. An unknown word refuses the join (`price.rs:1015`) | `Realm` | None |
| Place kind | `items.location_kind` → `Taker::takes_at` (`price.rs:859`) → `Frame::container` (`listing.rs:1947`) → `site.rs:296` | character; tab; substash; no frame takes it | `PriceTarget`, then `Place` | "No frame" shares `SiteGap::Uncovered` and its sentence "whether its tab is public is not known", which is wrong for a character's item. Not reachable for a live item: the store retires a location's items with it (*inferred* from `store lib.rs:2236-2239`, not traced) |
| Tab public | `tabs.listed_json` → `pricing_tab` (`snapshot.rs:668`) → `is_public` (`listing.rs:1373`) → `listing.rs:1434` | true; not true on a received listing; tab never listed; no tab on record (folder, parent missing, tab not held); character | `Option<bool>` at `listing.rs:307`, then `price.rs:590`, then `corpus.rs:429` | See the reader list below |
| Tab name | `tabs.name`, listing-owned once listed (`store lib.rs:2184`), NULL read as `''` (`snapshot.rs:611`) → `game_side::read` (`listing.rs:1433`) → `Said::of` (`site.rs:218`) | price; ratio in a word that reads; `~skip`; starts as a price and does not read (game-invalid, ratio in an unread word, `facetors`); plain | `Reading`, then `Said` | Facetors and the unreadable ratio word: **(a)**. A NULL name reads as plain, so `search`: **(c)** N8, malformed only |
| Substash parent type | `tabs.type`, `tabs.parent` → `listing.rs:1365` → `Container.parent_type` → `site.rs:303`; reference join `price.rs:941-959` | a type; type not known (`''`); parent not on record | `Option<String>` | Unknown type goes to row 11 undecided; parent missing goes to uncovered. Both conservative. None |
| Socketed | The store splits `socketedItems` into rows (`store lib.rs:3090`) → `price.rs:898, 991` | yes; no. A malformed array refuses the ingest | `bool` | None |
| Stack and class | `stackSize` → `derive.rs:677` → `stack_of` (`price.rs:287`); class from `class.rs:433-560` | no stack; size unread; class read; base unread; frame unread; bestiary line unread; base absent; base not in the table; several classes with no pick; no table for the realm | `Stack`, with the last three as `Of(vec![])` | See the class list below |
| Note | `items.note`, `note_unread` (`snapshot.rs:821`) → `corpus.rs:1933` → `with_note` (`listing.rs:1463`) → `site.rs:314` | absent; unread; plain; price; ratio; `~skip`; does not read | `Option<Reading>` plus `bool`, then `Note` | Facetors: **(a)**. "The parser cannot read it" is taken as "the site reads it as no price": **(c)** N7 |
| Removed, uncovered | `price.rs:596-611` | removed; no frame; no facts | `Sited` has four states; `Place.public` has one `None` | **(c)** N1 |

**Readers of the tab's public flag.**

| Reader | What it does with not-known | Mark |
|---|---|---|
| `tab_game_side`, `listing.rs:1436` | Neither statement nor residue | (a) round 2 |
| `Container::seen` → `with_note`, `listing.rs:1827, 1474` | Neither | (a) round 2 |
| `Facts::of`, `site.rs:300` | No facts, so uncovered | (a) round 1 |
| `public_word`, `price_cmd.rs:667`, behind `tab_name.is_some()` | "not known whether public" | (a) round 2 |
| `unseen`, `listing.rs:1393` | Its own sentence | (a) round 3 |
| `judged`, `listing.rs:1721` (`== Some(true)`) | As not public | (b) #491 |
| `relate` and `effective`, `listing.rs:1547, 1638` | "the game states nothing"; kind `none` | (b) #491, but the relation sentence is not named there: N3 |
| Counts, `listing.rs:2105, 2163` | Counted as not public and as statement `none` | (b), #491 family, unnamed |
| `price.rs:463` | Only inside `unresolved`; benign | — |
| `eval.rs:394, 468` | **Lacked**, the same bucket as a character's item | **(c) N1** |

**Class hops.**

| Class state | `site` says | Mark |
|---|---|---|
| Base not a string | Was a known class | (a) round 1 |
| Base absent | Was "silent, a refresh will not help" | (a) round 2 |
| Base absent, `undecided(class)` against `undecided(site)` | Was opposite advice | (a) round 3 |
| Base not in the table and bestiary line unread (`class.rs:447-449`) | "will not help" | (b) left in `2fdf33a9` |
| Several classes and the frame absent (`class.rs:537-553`) | "will not help" on both surfaces | (c) N6 |
| Base not in the table, everything read | "a kind the item search was never seen to show or leave out" | (c) N5 |
| No table for the realm | Not reachable: row 1 answers PoE2 first | — |

**The new instances.**

- **N1. `tab.public` is lacked, not undecided, in a tab never listed.**
  - Input: the search test's own world at `:2087-2095`.
  - Told: `-has:tab.public` returns the ring (pinned at `:2099`); `undecided(tab.public)` does not. The field's words say "an item on a character lacks it" (`bind.rs:447`).
  - True: the flag is not known. C93 keeps absent and undecided as two counts.
  - Cause: `eval.rs:394` borrows the *price's* reason, and since the range this state has a resolved price. Where an unreadable hand row also sits on the item, `undecided(tab.public)` would show the row's reason and "a refresh will not help".
  - Likelihood: needs the never-listed tab. Rare.
- **N3. The words #491 leaves but does not name.** `price show` of that ring prints "relation none: no row applies and the game states nothing" one line above the corrected `effective:` line. The search answers `-has:priced` for it as a known absence (pinned, `:2098`). Rare.
- **N4. An unread note in such a tab.** Effective reads "nothing applies" with no qualifier (`listing.rs:1721`, and `unseen` sees no text). Needs the rare state and a malformed note together.
- **N5. A stackable base newer than the class table.**
  - Input: a new league's currency stack in a public tab, before `classes-v1.toml` is updated.
  - Told: "site undecided: the item is a stack of a kind the item search was never seen to show or leave out", with the hint "a refresh will not help: the captured evidence does not establish…".
  - True: the evidence may establish it (`none` if it is currency); the build's table is what is silent. `undecided(class)` says so correctly ("a reference update may").
  - Likelihood: each league, for every new stackable base, until the table is updated. The verdict and the refresh advice are right; the attribution is wrong. `d0f3a0e5` merged this state on purpose and judged it by the malformed case.
- **N6. A base under several classes with `frameTypeId` absent.** Told "a refresh will not help". This is the analogue of the missing base fixed in round 3. GGG bodies carry the frame; not met in practice.
- **N7. A note the parser cannot read but the site may.**
  - Input: `~skip anything` in a note, which is invalid for a note (`game_side.rs:186-189`); or a ratio in a word the site matches loosely (T16) and the table lacks.
  - Told: `search`. True: not captured; T18 covers three unreadable shapes.
  - Likelihood: hand-typed notes only. Rare.
- **N8. Malformed list entries.** A tab whose name is NULL reads as a plain name; `metadata.public` given as a non-boolean reads as not public. GGG sends neither.
- **N9. Row 9 on a substash.** An un-noted item in a page of a ratio-named map or unique tab gets `none`. T11 saw ordinary tabs, and row 11 says pages were read only for a priced unique tab. It is essentially never met. If wanted, the fix is one guard: row 9 speaks only where `substash_of` is `None`.

## 6. The sentence table

| # | Sentence (short) | One source | Decided by | Can another sentence contradict it for the same item? |
|---|---|---|---|---|
| S1 | `site: search`, `site undecided: <reason>`, or blank | `words.rs:1520` | `Row.site`, `Row.site_undecided` (`answer.rs:3501`) | Not on the search surface. From outside it: S13, S14, S17 |
| S2 | The eleven reasons | `site.rs:149-179` | `Undecided` | No |
| S3 | "no stash or character list received lists where the item lies, so whether its tab is public is not known" | `price.rs:222` | No frame, or `Facts::of` gave none | A second sentence for the same fact as S8. They agree today |
| S4 | Three `site` hints | `price.rs:197-216`, `eval.rs:196` | `SiteGap`, exhaustive | Class hints (`class.rs:729`) for the same stack: agree after `2fdf33a9`, except the left bestiary case and N6, where both say "will not help" |
| S5 | `--describe site` | `bind.rs:457-460`, `describe.rs:466-477` | Constant, plus `site_reasons()` | See S18 |
| S6 | `describe answer`'s row keys | `describe.rs:286` | Constant | No |
| S7 | `tab.public`: "an item on a character lacks it" | `bind.rs:447` | Constant | N1: a stash item lacks it too |
| S8 | "the price text in game is not where the index can see it"; "no listing of the tab was received, so whether the index sees its price text is not known" | `unseen`, `listing.rs:1400-1402` | `game.residue`; else no source and a text that speaks | No. I enumerated the states: the second fires only where `public` is `None`. It reaches `price show` (`price_cmd.rs:660, 904`) and, as `none (…)`, the search's price cell (`words.rs:1546`) |
| S9 | "(price text the trade site cannot see, in a tab that is not public or on a character: it decides nothing)" | `price_cmd.rs:944` | `game.residue` | No, after round 2 |
| S10 | "N items carry price text the trade site cannot see…" | `price_cmd.rs:448-452, 741`; `pricing.rs:1422` | `counts.residue` | No, after round 2 |
| S11 | "public", "not public", "not known whether public: no listing of the tab was received"; "no tab name read: …" | `price_cmd.rs:667-672, 961-978` | `game.public` behind `tab_name.is_some()`; the second by its own derivation | No, but the two are separate derivations of which `None` it is |
| S12 | "the game states nothing" | `relate`, `listing.rs:1547-1550`; `shop.rs:290` | `game.reading` | Yes, in the never-listed tab, by the corrected `effective:` line beside it (N3) |
| S13 | "N unlisted" for relation `none` | `price_cmd.rs:196` | `Relation::None` | **Yes, and commonly.** Every unpriced item in a public tab is "unlisted" in `price list` and `price show`, and `site: search` in a row. This is the inference #37 was opened about |
| S14 | "the game already lists it at its own price; a page must not contradict what the site shows" | `shop.rs:283` | `effective.side == Game` (`shop.rs:681`) | Yes: a socketed gem or a currency stack in a priced public tab is `site=none` (T26 saw 24 such gems); a ratio note is undecided; a `facetors` price shows as no price (T32) |
| S15 | "in game a typed ratio unlists the item" | `shop.rs:300` | A ratio amount | Yes, in strength: `site` says one such item was seen, "which does not establish" this one |
| S16 | "tab name starts like a price and does not read as one … (no effect: a note or a hand row applies…)" | `price_cmd.rs:476-482`; `pricing.rs:1422` | `counts.invalid_tab_names` | Yes, for a ratio name: `site=none` for its un-noted items (T11). "No effect" is true of the price, not of the listing |
| S17 | "the site shows public listings, a tab's being tab.public" | `words.rs:252`, `describe.rs:346` | Constant | Yes: it still offers `tab.public` as the proxy; a socketed item in a public tab is `site=none` |
| S18 | "The stash's side alone: an item in a forum post is never seen" | `bind.rs:460` | Constant | Ambiguous against T34: it means the tool sees no post, and reads as "the site never shows a posted item". The second `describe` example, `site=none has:priced`, finds exactly the hand-priced items in non-public tabs that `shop render` posts |
| S19 | "…~skip statement in a public tab"; "(M public)" | `price_cmd.rs:494, 516` | `game.reading`; `public == Some(true)` | No. The second implies the rest are not public, for a never-listed priced tab |
| S20 | The parser's `why` texts | `game_side.rs:188-296` | The grammar | No, after round 2. None speaks of the site |

## 7. The test table

| Assertion | Where | Would the fix's counterexample pass? |
|---|---|---|
| `starts_with("a refresh may help")` / `("a refresh will not help")`, the only pin of each stack hint | Search tests `:2006-2022, 2044-2047, 2162-2166` | It tells the two directions apart, which is what the fixes were about. A hint that keeps the opening and adds a promise passes, which is the shape review 3 #2 rejected for the uncovered hint. The hints are constants; equality costs nothing |
| `problem.contains("no stash or character list received") && contains("not known")` | Search tests `:2108-2111` | The behaviour beside it is pinned (`site=none` empty, `tab.public=false` empty). The sentence is pinned only by the two fragments |
| `-has:tab.public == ["unlisted"]`, `-has:priced == ["unlisted"]` | Search tests `:2098-2099` | These pin a not-known as a known absence, on purpose: N1 and #491's search face |
| `!out.contains("cannot see")`, `!out.contains("not where the index can see")` | CLI tests `:2440-2444` | The `effective:` line is now pinned by equality (`:2423-2429`). The `relation` line of the same output is not: "the game states nothing" passes (N3) |
| `!said.contains("never read")`, `contains("seen") && contains("establish")`, `!…contains("whose trade site")` | Plan `site.rs:553-567` | A reason saying such an item "was seen listed, which establishes…" passes |
| `!what.contains("rule was never read")` beside a positive pin of the new introduction | Search tests `:1831-1832` | Adequate |
| `!why.contains("lists")` beside exact reasons | Plan `game_side.rs:164` | Adequate |
| The reasons whole | Nowhere, except the stack reason in `crates/acquisition-cli/tests/goldens/seat_faults/a_rows_text_says_what_the_site_shows.txt` | `2d514778` says no golden holds them. One golden of `--describe site` would make every later wording change a diff a person reads |

## 8. About the process

The comparable steps converged because their findings were leaves: a comparator, a label, a test. Fixing one changed nothing another piece of code read, so the second review found only wording. Here round 1's first finding was answered by changing what a value of a shared, serialized type means at its source. That value has ten readers in three crates. Each later round then sampled that reader set, which the fix round could have listed with one grep. The reviewer ranks by reachability, so the P1s pulled the work into a store state the planner does not produce, and each fix there gave the next sampler more of the same corner to attack. Prose pinned by substring stayed re-attackable throughout.

For a step of this shape, a derived verdict over partly-known facts, the brief should carry four things up front:

1. **A fact table as the first deliverable:** every input fact, each of its states including each not-known, the type that carries it, and what the verdict and each printed sentence say for each. The done-when is a table-driven test over fact by state, built on matches with no wildcard arm.
2. **A typing rule:** a state the rule distinguishes is a variant, never an `Option`'s `None` or an empty list that already means something else.
3. **A sentence list:** every sentence the tool prints about the subject, old ones included, each with its one source; and one golden that holds the step's sentences whole.
4. **A triage rule:** each finding names the store state it needs. One that needs a state the planner cannot produce, or a body GGG does not send, is filed, unless its fix is a type change.

And a fix-round instruction: a fix that changes what a value of a shared type means pastes the grep of that type's readers into its commit message and says what each now does.

## 9. Verified and inferred

- **Verified by reading:** every `path:line` above; the four fixes of `2fdf33a9`; `Has` and `undecided(...)` evaluation (`eval.rs:744-750, 867-871, 903-912`), which settles N1 together with the pinned test; that `eval.rs:394` was not touched in the range (the diff); the capture and snapshot counts in rows 4 to 6 (the committed JSON).
- **Inferred:**
  - That no live item is left without a frame (store comments only).
  - That a carried location's `site` stays right (from `corpus.rs:122-137`: a carried location's items are the earlier corpus's own).
  - That the planner never fetches an unlisted tab (`crates/acquisition-plan/src/lib.rs:2035` and #491's own text).
  - The likelihood of N5 (new stackable bases each league before a table update).
- **Not checked:** runtime behaviour, the gate, the desktop page's JavaScript, the MCP tool text beyond a grep for visibility words.

### Critical Files for Implementation
- crates/acquisition-plan/src/listing.rs
- crates/acquisition-plan/src/site.rs
- crates/acquisition-search/src/price.rs
- crates/acquisition-search/src/eval.rs
- crates/acquisition-cli/src/price_cmd.rs
