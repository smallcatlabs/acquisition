# search-484 — A number in a query is one the search's units hold

## Goal
A number with more digits than a float holds is rounded before it is
compared: `ilvl=84.000000000000001` matches an item level of 84 and its
`<` does not (#484). When this step is done, every number that enters a
query, typed, sent as a tree, pasted in a trade search or typed in a
form, is held to a rule said in words. Every number the tool writes back
into a query is one that rule reads, so nothing it prints is refused
when run. Closes #484.

## Inputs
- #484 and its comments. The findings it answers:
  `roadmap/reviews/values-1-fixes-bfa29c60.md` 1 and
  `roadmap/reviews/values-2-0455dd03.md` 1.
- `81a2a375`, the reverted fix. Take its mechanism:
  - the parser judges the literal at the number's span;
  - a weight asks its own rule first;
  - the tree's check is the one walk over every number.

  Take also its list of tests that changed.
- `8e02bd581`, its revert. Take why: the fix borrowed the displayed
  rule, and the tool writes numbers outside that rule.
- Rulings:
  - the crate's rule 5 and surface invariant 4 in
    `crates/acquisition-search/src/lib.rs` (no printed command its build
    refuses; a count shown has a route);
  - C153 (a finding joins the surface that holds it);
  - C154 (a retirement names its holder);
  - C122 (wording is one golden, regenerated under
    `ACQ_UPDATE_FIXTURES=1`);
  - C116 (no id in user-facing text);
  - C47 (no `unwrap` in production code).
- In `crates/acquisition-search/src`:
  - `exact.rs`: its doc, `reads`, `weight_reads`, `read_number`;
  - `parse.rs`: `Parser::number`, `Parser::weight`, `named_test`,
    `finish`, `retyped_group`;
  - `tree.rs`: `check_numbers`;
  - `json.rs`: `number_from`;
  - `counts.rs`: `label_of`, and its doc on a value with a count and no
    route;
  - `template.rs`: `read`, `typed`;
  - `bind.rs`: `test`, `text_test`;
  - `trade/translate.rs`: `number`, `weights`.
- Elsewhere:
  - `crates/acquisition-window/src/form.rs`: `number`;
  - `crates/acquisition-cli/src/web/form.rs`: `typed`.
- CI on `main` at `29d40ef26`: Gate (Linux) 49665308163 and Gate
  (Windows) 49665308157, both success. Read them again with
  `gh run list --branch main --workflow "Gate (Linux)" --limit 1`, and
  the same for Windows.

## Decisions
1. **The typed rule.** A number typed in a query is "a number the
   search's units hold":
   - at most ten whole digits and five decimals, a sign or none, no
     exponent;
   - one outside it is refused at its span, saying the rule;
   - inside it a number has at most fifteen significant digits, which a
     float gives back unchanged, so comparison stays right.

   The displayed rule stays as it is, with its own name: ten and four,
   held by the deriver, price, the trade door and the forms. There are
   two because a game displays four decimals, while the search's own
   values (a pair's mean, `experience`) carry a fifth that a person
   types back. A weight keeps `weight_reads`, asked first.
2. **A text field is never read as a number.** Today a number given to
   a text field is printed by `bind.rs`'s `number_text`, so `name:1.10`
   tests `1.1` and `id:0123` tests `123`.
   - The parser reads the value of every text field and of `id` as the
     word typed, decided by the field's name where it decides `has` and
     `is`.
   - A tree's number for a text field keeps today's reading.
3. **The JSON doors.** A JSON number is the float it decodes to. That
   float's printed text (`print::number_text`) is held to the rule at
   the door. No serde_json feature is turned on, and no literal is
   recovered.
   - A tree: `number_from` and `check_numbers` hold the typed rule.
   - A trade search keeps the displayed rule.
   - The docs that cite #484 as a gap state this instead.
4. **The forms.** The window's form and `acq web`'s form hold the typed
   text to the displayed rule before any float is made.
   - A comma decimal is read as a point. An exponent form is the float
     it denotes, its printed text held to the rule as a JSON number's is.
   - In `acq web`, a number outside the rule is never sent as a number.
5. **What the tool writes.**
   - A count's bucket whose value is outside the typed rule is counted
     and shown with no route, saying why, as an unlisted value is.
   - The reading that pins a template's numbers is offered only where
     each has `template::read`'s flag; the other reading stays.
   - An id is a word (decision 2).
6. **The guard.** Join a case to `generated_routes.rs` (C153): a count
   by a number field, over bodies drawn with five-decimal values and
   values past the rule. Every route printed runs and partitions what
   it counts, and a value past the rule has a count and no route.
7. **Three commits, one step:**
   - (i) the typed rule, text fields, the bucket route, the pinned
     reading and the guard;
   - (ii) the tree door and the trade door, with their docs;
   - (iii) the forms.

   The full gate runs once, on the last tree.

## Find first
- Every maker or printer of a number in a query (report the widest
  number each writes):
  `git grep -n -e 'Value::Number(' -e 'Number::from_f64' -e 'Number::Int(' -e 'Number::Float(' -e 'number_text' -e 'with_readings' -- 'crates/*/src'`
- The readers of the rules:
  `git grep -n -e 'exact::reads' -e 'read_number' -e 'weight_reads' -e 'NUMBER_RULE' -e 'WEIGHT_RULE' -- crates`
- The text fields:
  `git grep -n -B2 -e 'Kind::Text,' -e 'Kind::Handle,' -- crates/acquisition-search/src/bind.rs`
- The callers of `typed`:
  `git grep -n 'typed(' -- crates/acquisition-cli/src/web`
- The tests that failed under `81a2a375`: its message, and
  `git show --stat 81a2a375 -- 'crates/*/tests'`. They stay, run before
  and after.
- The goldens that state a rule:
  `git grep -n -e 'four decimal' -e 'ten whole' -- 'crates/*/tests' '*-REFERENCE.md'`
  and `git show --stat 81a2a375 -- '*goldens*'`.

## Done when
- `crates/acquisition-search/tests/language.toml`:
  - refuses, saying the rule: `ilvl=84.000000000000001`, its `<`,
    `ilvl=1.000001` and `ilvl=12345678901`;
  - reads `experience=33.33333` and `ilvl=-9999999999.99999`;
  - has a template whose typed number is past the rule, offering the
    any-value reading alone.
- A tree's `84.000000000000001` answers as `ilvl=84` does, and a tree's
  `0.000001` or `12345678901` is refused, saying the rule.
- `id:0123456789` selects that id, and `name:1.10` tests `1.10`.
- Decision 6's case is in `generated_routes.rs`.
- The window's form refuses `84.000000000000001`, saying the displayed
  rule; `1e3` and `2,5` read as before. `acq web`'s form sends no
  number for it.
- `trade/translate.rs` names #484 nowhere.
- Each test `81a2a375` changed runs, or is retired by a line
  `retired X; held by Y` (C154).
- The full gate is green on the third commit's tree, and that commit
  names the three seeds of the full run.

## Not in scope
- serde_json's `arbitrary_precision` and `raw_value`. The first changes
  how the daemon and the protocol decode, the owner's to rule.
- A literal recovered from a pasted trade string.
- #487.
- Widening the displayed rule.
- `crates/acquisition-daemon/`, and the files another session holds:
  - `.cargo/mutants.toml`;
  - `crates/acquisition-client/tests/harness/`;
  - `crates/acquisition-cli/tests/browser.rs`;
  - `crates/acquisition-desktop/tests/window.rs`;
  - `.config/nextest.toml`;
  - the Windows and weekly workflows.

## Rules
`TEMPLATE.md`, and:
- Before the gate, run
  `ACQ_CASES=full PROPTEST_RNG_SEED=<n> cargo nextest run -p acquisition-search --all-targets`
  with three seeds. CI draws the generated cases in full; the local gate
  draws a share.
- One heavy job at a time on this machine.
- Every `acq` you run is in a mock world under your scratch.
- Do not push, and do not close an issue.

## Report
`TEMPLATE.md`.
