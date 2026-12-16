# search-484 — A number in a query is one the search's units hold

## Goal
Today a typed number with more digits than a float holds is rounded
before it is compared: `ilvl=84.000000000000001` matches an item level
of 84 and its `<` does not (#484). When this step is done:
- every number a query holds, typed or sent as a tree, is held to one
  rule said in words;
- a value typed for a text field is the text that was typed;
- every number the tool writes into a query (a bucket's route, a
  suggested reading) is one that rule reads.

The pasted trade search and the two forms are `search-484-doors`, which
closes #484.

## Inputs
- #484; `roadmap/reviews/values-1-fixes-bfa29c60.md` finding 1;
  `roadmap/reviews/search-484-brief-094c8dffd.md`, which this brief
  answers.
- `81a2a375`, the reverted fix. Take its mechanism:
  - the parser judges the literal at the number's span;
  - a weight asks its own rule first;
  - `check_numbers` is the one walk over a tree's numbers.

  Take its list of the tests that changed.
- `8e02bd581`, its revert, for why: the borrowed displayed rule
  refused numbers the tool writes.
- Rulings:
  - the crate's rule 5 and surface invariant 4 in
    `crates/acquisition-search/src/lib.rs` (no printed command its build
    refuses; a count shown has a route to its members);
  - C153 (a finding joins the surface that holds it);
  - C154 (a retirement names what now holds it);
  - C122 (one golden per wording);
  - C116 (no id in user-facing text);
  - C47 (no `unwrap` in production code).
- In `crates/acquisition-search/src`:
  - `exact.rs`;
  - `parse.rs`: `Parser::number`, `Parser::weight`, `named_test`,
    `member_term`, `finish`, the slotless quoted comparison,
    `retyped_group`;
  - `tree.rs`: `check`, `check_numbers`;
  - `json.rs`: `value_from`, `number_from`;
  - `bind.rs`: `field`, `test`, `text_test`;
  - `derive.rs`: `int`, `read_reqlevel`.
- CI: read the last run of each gate on `main` by
  `gh run list --branch main --workflow "Gate (Linux)" --limit 1`, then
  the same for `Gate (Windows)`.

## Decisions
1. **One rule.** A number is at most ten whole digits (leading zeroes
   aside) and five decimals, with a sign or none and no exponent.
   - A typed number outside it is refused at the number token's span,
     saying the rule, whether it is whole or not.
   - Inside it a float gives every number back unchanged.
   - The displayed rule (ten and four: `reads`, `NUMBER_RULE`,
     `read_number`) keeps its name and words. There are two rules
     because a game displays four decimals, while the search's own
     values (a pair's mean, `experience`) carry a fifth that a person
     types back.
   - A weight asks `weight_reads` first and keeps its own refusal.
   - `describe` says the rule where it tells a reader what a number
     is, as `81a2a375` had it say its own, and the two CLI goldens
     that hold `describe` move with it.
2. **The deriver holds `ilvl`, `stack` and `reqlevel` to ten whole
   digits.** A wider value in a body is unread under its field
   (`Part::Field`), which is what a non-whole value gets there today
   and what a too-wide property value gets from `properties::read`.
   - Nothing changes for a body inside the rule, and the kept bytes'
     key digests every source (`build.rs`), so none is decoded stale.
   - So every bucket value is one the rule reads, and every route is
     printed.
   - `DERIVATION` (`corpus.rs`) moves by its own rule, since such a
     body now derives to another item. The goldens that print it
     regenerate, and their diff is that number alone.
3. **A text operand is its spelling.** Where a text field's operand
   lexes as a number, its value is that token's source text and nothing
   beyond it.
   - This covers every text field of `bind.rs`'s table, looked up
     without case, plus `id` and the member `template`.
   - A range on a text field is unchanged.
4. **The tree.**
   - `json.rs` makes a number on a text field the text it prints as
     today, by `bind.rs`'s own classification. A wide JSON number on
     `id` is its float printed, with no numeric refusal.
   - `check` refuses a number on a text field, which only a hand-built
     `Node` can hold.
   - `check_numbers` holds every other number to the rule by its
     printed text, with weights keeping their own refusal, and
     `number_from` does not check again. So a tree's
     `84.000000000000001` is read as 84.
5. **Readings.** One operation makes the eligible readings for both
   `finish` and the slotless quoted comparison. The reading that pins a
   template's numbers is offered only where each has `template::read`'s
   flag.
6. **The guard.** Join a case to `generated_routes.rs` (C153): a count
   by a number field, over bodies drawn up to the rule's edges (ten
   whole digits, and the fifth decimal of a pair's mean). Every bucket's
   route parses and partitions what it counted, and a body's value past
   the rule is in the undecided bucket.
7. **Two commits:**
   - (i) decisions 1, 2, 4's numbers, 5 and 6;
   - (ii) decisions 3 and 4's text fields.

## Find first
- What makes or writes a number into a query:
  `git grep -n -e 'Value::Number(' -e 'Number::from_f64' -e 'Number::Int(' -e 'Number::Float(' -e 'number_text' -e 'with_readings' -- ':(glob)crates/*/src/**'`
  and
  `git grep -n -E 'format!\("[^"]*\{[a-z_]*\}(=|>=|<=|>|<|:)\{' -- ':(glob)crates/*/src/**'`.
  Report the widest each writes.
- The rules' readers, qualified or not:
  `git grep -n -E -e '(^|[^_a-z])reads\(' -e 'read_number' -e 'weight_reads' -e 'NUMBER_RULE' -e 'WEIGHT_RULE' -- ':(glob)crates/*/src/**'`
- The text fields:
  `git grep -n -B2 -e 'Kind::Text,' -e 'Kind::Handle,' -- crates/acquisition-search/src/bind.rs`
- The tests that draw or pin wide numbers:
  `git grep -n -e 'any::<i64>' -e 'any::<f64>' -e 'two_63' -- ':(glob)crates/acquisition-search/tests/**'`
- The tests `81a2a375` changed: its message, and
  `git show --stat --format= 81a2a375 -- ':(glob)crates/*/tests/**'`.
- The texts that state a rule:
  `git grep -n -e 'four decimal' -e 'ten whole' -- ':(glob)crates/*/tests/**' ':(glob)*-REFERENCE.md'`

## Done when
- `crates/acquisition-search/tests/language.toml` refuses
  `ilvl=84.000000000000001`, its `<`, `ilvl=1.000001` and
  `ilvl=12345678901`. It reads `ilvl=00000000001` as `ilvl=1`, and
  `experience=33.33333`.
- `crates/acquisition-search/tests/language.rs` asserts that refusal's
  span (the number token) and its words.
- `language.toml` has `"Adds 1.000001 to 24 Cold Damage">=20` and its
  `line(…)` shape, beside the two existing shapes. Each offers only the
  any-value reading, and every reading offered parses.
- `name:1.10` and `line(template:1.10)` test `1.10`; `id:0123456789`
  selects that id; `name=1..2` is pinned unchanged.
- `parse(print(tree)) == tree` for a JSON tree with a number on `name`
  and on `id`. A tree's `84.000000000000001` answers as `ilvl=84`, and
  `0.000001` or `12345678901` is refused, saying the rule.
- A body with `stackSize` 12345678901 is undecided on `stack`.
- Decision 6's case is in `generated_routes.rs`.
- Each test that the edge-of-64-bits and any-finite-float commands
  find, and each test `81a2a375` changed, draws within the rule, or is
  retired by a line `retired X; held by Y` (C154).
- The gate is green on the last commit's tree, which names the three
  seeds.

## Not in scope
- serde_json's `arbitrary_precision` and `raw_value` (the first is the
  owner's to rule), and recovering a literal from pasted text.
- #487: the parser's reading for a mistyped term of a sum, offered
  before the rest of the sum is read.
- What has its own rule: stored-item derivation (but decision 2),
  price arithmetic, a count's bound such as `holds`, the weight limits,
  what `template::read` computes, the displayed rule.
- The trade door and the forms, which are `search-484-doors`.
- `crates/acquisition-daemon/`, and every file another session holds.

## Rules
`TEMPLATE.md`, and:
- Before the gate,
  `ACQ_CASES=full PROPTEST_RNG_SEED=<n> cargo nextest run -p acquisition-search --all-targets`
  with three seeds. CI draws the generated cases in full, the local
  gate a share: `git grep -n ACQ_CASES -- .github crates/acquisition-search/tests`.
- One heavy job at a time on this machine.
- Any `acq` runs in a mock world under your scratch.
- Do not push, and do not close an issue.

## Report
`TEMPLATE.md`.
