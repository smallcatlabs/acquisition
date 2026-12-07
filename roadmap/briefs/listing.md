# listing — Whether the site's item search shows an item, as a field and a row's mark

## Goal
A person asks "would the trade site have shown me the same?", and
today the answer is inferred from `has:priced` and `price show`, the
worst fault of six of eight seat runs (#37). After this step a field,
`site`, says what the seller's item search shows of an item from its
place, a row carries the mark, and where the captured evidence is
silent the answer is undecided with its reason, never a guess. The
owner took the build over T25 and T26 with no new sitting (#37, his
word of 2026-11-24). Closes #37.

## Inputs
- #37 (`gh issue view 37 --comments`).
- `docs/design/trade-ground-truth.md`: T1, T6, T11, T18, T25, T26,
  T29, T30, and Q10. The join's captures under
  `crates/acquisition-plan/reference/`: incubators, which carry a
  stack size, stand on the item search, so a stack size is not T26's
  "currency-class".
- Plan crate: `listing.rs` (`Subject`, `GameSide`: `public`, `reading`,
  `note_unread`, `tab_name`), `game_side.rs` (a ratio in a tab's
  name), `unit/tests/listing.rs`.
- Search crate: `price.rs` (`Joined`, where the join is filled and
  `sides`), `corpus.rs` (`Place`), `bind.rs` (`Kind::Closed`, `Thing`,
  `FIELDS`: how `price.side` is a field), `eval.rs`, `describe.rs`,
  `answer.rs` (`Row`), `words.rs` (`Line::of`);
  `tests/seat_faults.rs`, the test C117 names.
- C117 as amended in the commit that carries this brief; C93 (what
  is not known is undecided with its reason), C69 and C81, C74 and T6
  (a forum post is never seen), C116, C122, C153.
- CI: as `TEMPLATE.md` says, read first.

## Decisions
1. **One closed field, `site`**, beside `tab.public` and `price.side`:
   `search` (the seller's item search shows it from its place) or
   `none`. A removed item lacks it. The set leaves room for the bulk
   exchange and names nothing of it now.
2. **One pure function in the plan crate derives it**, from the game
   side and the subject alone, never from a manual row or the
   effective price. Its rules, in order, each a row of one table that
   names its claim:
   - on a character, or its tab not public: `none` (T1, T25);
   - socketed in another item: `none` (T26);
   - a stack: undecided, since which stacks the site keeps for its
     bulk exchange is not established (T26, Q10);
   - its tab's name is a ratio and the item has no valid note of its
     own: `none` (T11);
   - its own note is a ratio or `~skip`, its tab's name is `~skip` or
     unreadable in another way, its note could not be read, or it lies
     in a substash other than a priced unique tab's: undecided, each
     with its reason;
   - otherwise, priced, unpriced or with a note the site shows as no
     price: `search` (T30, T18, T11, T29).
   An item no listing state covers is undecided, as `tab.public` is.
3. **The search carries it through the join** (`Joined`) and reads it
   as any closed field: a term, a count's key, a row's value, with
   `undecided(site)` and its routes as C93 gives every field.
4. **A row's mark, made once.** A row's JSON carries `site` always. A
   row's words carry it where it is `search` ("on the site") or
   undecided ("site undecided: …"); `none` adds no words. `Line::of`
   makes them, so the CLI, the web and the window say one thing; the
   window's reader of `Line` names the part, not `..`.
5. **`--describe site` says the rule in a player's words**: what
   `search` and `none` mean, that it is the stash's side alone and a
   forum post is never seen, that it is as of the tab's last listing,
   and each undecided reason. No claim id in it.
6. **The evidence is pc's Standard, one account.** The field makes no
   distinction by realm or league; the describe line does not claim
   one.

## Find first
- `git grep -n 'price.side\|Thing::Side\|fn sides' -- crates`: every
  place a closed field of the price is named, for the new one.
- `git grep -n 'tab.public' -- crates/*/tests CLI-REFERENCE.md
  MCP-REFERENCE.md README.md`: the lists of fields and their goldens.
- `git grep -n '!what.contains("site")' -- crates`: the assertion the
  amended ruling changes.
- `git grep -n 'Line {' -- crates`: every reader of a row's words.

## Done when
- The plan crate's test holds one case for each row of decision 2's
  table, each naming its claim, and the incubator's case undecided.
- In the world the C117 test uses, `site=search` finds the one item a
  buyer could see and the row says so; `site=none` finds a priced item
  in a private tab; `undecided(site)` finds a stack in a public tab
  with its reason. The test's assertion that no description names the
  site now holds for the three older fields alone.
- A count keyed by `site` over that world adds to the scope.
- One web golden and one window document show the mark.
- `--describe`, the references and each golden are regenerated, each
  showing `site` and nothing else moved.
- The gate is green on the step's tree.

## Not in scope
- The bulk exchange as a value; a forum listing; how soon the site's
  index follows a change; a price as the site shows it.
- Any cell decision 2 leaves undecided: each waits for a sitting (the
  step's close lists them on #33).
- The daemon, the store and the listing report's schema.

## Rules
`TEMPLATE.md`. Also: every `acq` you run is in a mock world under your
scratch; before the gate, the search crate's generated suites at CI's
count under two seeds (`ACQ_CASES=full PROPTEST_RNG_SEED=<n> cargo
nextest run -p acquisition-search --all-targets`); do not push and do
not close an issue.

## Report
`TEMPLATE.md`.
