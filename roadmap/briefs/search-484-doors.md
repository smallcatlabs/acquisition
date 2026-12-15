# search-484-doors — A pasted search and a form read a number as written

## Goal
After `search-484`, every number a query holds is held to one rule. Two
doors outside the language still round a number before any rule sees
it:
- the window's form and `acq web`'s form make a float of what was
  typed, then check the float's text, so `84.000000000000001` passes
  as 84;
- the trade translation's docs record a pasted search's rounding as
  #484's open gap.

When this step is done:
- both forms check a plain decimal as the text typed, against the
  displayed rule, before any float is made;
- a pasted search's number is stated, and pinned, as the float its JSON
  decodes to.

Closes #484.

## Inputs
- #484 and `search-484`'s close commit (`git log --grep='^Step: search-484'`).
- `roadmap/reviews/values-2-0455dd03.md` finding 1: its pasted weight
  `1.00000000000000001`.
- `roadmap/reviews/search-484-brief-094c8dffd.md` findings 5 and 6.
- Rulings:
  - C153 (a finding joins the surface that holds it);
  - C154 (a retirement names what now holds it);
  - C208 (a window's rules link the search and the store alone);
  - C46 (shared semantics live in Rust, written once).
- `crates/acquisition-search/src/exact.rs`: `reads`, `read_number`,
  `NUMBER_RULE`.
- `crates/acquisition-search/src/trade.rs`: `decode`, the pasted-string
  entry.
- `crates/acquisition-search/src/trade/translate.rs`: `number`,
  `weights`, and the module doc.
- `crates/acquisition-window/src/form.rs`: `number`, and its test of
  what a number input reads.
- `crates/acquisition-cli/src/web/form.rs`: `typed`.
- `crates/acquisition-cli/src/web/fill.rs`: `hold` and `number`.
- `crates/acquisition-search/tests/trade-translate.toml`: the case "a
  weight past four decimals is refused".
- CI: read the last run of each gate on `main` by
  `gh run list --branch main --workflow "Gate (Linux)" --limit 1`, then
  `gh run view <id>`, and the same for Windows.

## Decisions
1. **One text-first reader, in `exact`.** It reads a box's text as a
   number under the displayed rule. Both forms already link the search
   crate; only the desktop links the window crate.
   - A plain decimal (a sign or none, digits, and optionally a point and
     digits) is checked as typed, by `reads`, before any float is made.
   - An exponent form is the exception: it is the float it denotes,
     and that float's printed text is held to the rule, as a JSON
     number's is.
2. **Each form keeps what it accepts and refuses today, and adds only
   decision 1.**
   - The window keeps its comma cases as its test pins them (`2,5` and
     `1,0000` read; `1,000` refused) and keeps reading `1e3`.
   - `acq web`'s `typed` leaves `2,5` a string, as now. A number the
     rule refuses stays the string it was typed as, which is what
     `fill.rs`'s fold of a rendered box back already expects: such a
     box is not held.
3. **The trade door.** A pasted number is the float its JSON decodes
   to, and that float's printed text is held to the displayed rule, as
   now. No serde_json feature is turned on, and no literal is
   recovered.
   - Pin `1.00000000000000001` as a weight through `decode`: it reads
     as the weight 1.
   - Join it to the existing "a weight past four decimals" case, which
     stays the refused one beside it (C153).
   - Every `#484` citation in the crate states this rule instead.
4. **Two commits:** (i) the trade door's pin and its docs; (ii) the
   reader and the two forms.

## Find first
- The current docs that cite the gap:
  `git grep -n '#484' -- crates/acquisition-search`
- Every reader of the displayed rule, qualified or not:
  `git grep -n -E -e '(^|[^_a-z])reads\(' -e 'read_number' -e 'NUMBER_RULE' -- ':(glob)crates/*/src/**'`
- The callers of `typed`, the fold among them:
  `git grep -n 'typed(' -- crates/acquisition-cli/src/web`
- The edges:
  `git grep -n 'acquisition-search' -- crates/acquisition-window/Cargo.toml crates/acquisition-cli/Cargo.toml`
  and `grep -n 'acquisition-window' tools/arch-check.sh`
- The tests that type numbers into either form:
  `git grep -n -e 'number(' -e 'typed(' -- ':(glob)crates/acquisition-window/src/**' ':(glob)crates/acquisition-cli/tests/**'`

## Done when
- `crates/acquisition-search/tests/trade-translate.toml` has a case
  whose pasted weight `1.00000000000000001` translates as weight 1,
  beside the refused `0.00011`.
- `git grep -n '#484' -- crates/acquisition-search` finds nothing, and
  the translation's module doc, its `weights` doc and the catalogue's
  weighted-group note each state decision 3's rule.
- The window's form:
  - refuses `84.000000000000001` and `12345678901`, saying the
    displayed rule;
  - reads `1e3`, `2,5` and `1,0000` and refuses `1,000`, as its test
    pinned before.
- `acq web`'s `typed`:
  - sends `84.000000000000001` in a `min` box as that string;
  - leaves `2,5` a string;
  - its fold does not hold a box whose JSON number the rule refuses.

  Each is pinned in the web tests.
- The window and `acq web` call one reader in `exact`.
- The gate is green on the last commit's tree.

## Not in scope
- serde_json's `arbitrary_precision` and `raw_value` (the first is the
  owner's to rule), and recovering a literal from a pasted string.
- Widening the displayed rule, the weight limits, and a form's comma
  rules.
- #487: the parser's reading for a mistyped term of a sum.
- `crates/acquisition-daemon/`, and every file another session holds,
  `crates/acquisition-cli/tests/browser.rs` and
  `crates/acquisition-desktop/tests/window.rs` among them.

## Rules
`TEMPLATE.md`, and:
- One heavy job at a time on this machine.
- Any `acq` runs in a mock world under your scratch.
- Do not push, and do not close an issue.

## Report
`TEMPLATE.md`.
