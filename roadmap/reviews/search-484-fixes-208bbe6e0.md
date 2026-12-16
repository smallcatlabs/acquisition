`208bbe6e0` — the fix round’s done-when holds only in part. The commit addresses all seven reported examples, but two closely related client inputs still break the rules those fixes were meant to establish.

### Findings

1. **P2 · [template.rs:266](crates/acquisition-search/src/template.rs#L266) · Shapes 3 and 6.** The signed-template refusal still counts only literal `#` characters when it assigns a slot. For the client query `line("Adds 12 to -# Cold Damage")`, it offers `line("Adds 12 to # Cold Damage" arg1<0)`. That query is refused again because `12` remains in the template, and the negative condition belongs to `arg2`. Use the same slot scan for this refusal and pin that its printed reading parses and constrains the second slot. A player or agent can meet this while editing a displayed line on an ordinary account.
2. **P2 · [parse.rs:453](crates/acquisition-search/src/parse.rs#L453) · Shape 3.** A range can still make the text and JSON entry points disagree about an ordering on a text field. For client text `name>=10000000000..2`, the parser refuses the first number before it reaches `text_takes`. The equivalent JSON range reaches `tree::check` and gets the text-operator remedy. Give the field-specific refusal precedence at both entry points and pin a range with an out-of-rule endpoint. An agent can meet this with a malformed filter, independently of account contents.
3. **P3 · [parse.rs:160](crates/acquisition-search/src/parse.rs#L160) · Shape 4.** The new `holds` test pins a remedy that the failing input already satisfies. `holds(true())=10000000000` supplies a whole number greater than zero. The failure is that the bound exceeds `u32::MAX`. State the accepted range for scalar bounds and range endpoints so the caller can correct it. This is an unusual hand-written or generated client input.
4. **P3 · [generated_routes.rs:409](crates/acquisition-search/tests/generated_routes.rs#L409) · Shapes 1 and 2.** The bucket oracle says it reads the displayed decimal exactly, but formats floats to five places first. If a bucket displays `33.333331` while its route correctly returns the members for `33.33333`, the oracle rounds away the discrepancy and passes. Check that the actual bucket number's printed spelling satisfies the query rule before converting it to units. This is a test gap for a hypothetical output regression.

### Cases the brief accepts

- JSON numeric operands use their decoded value. `84.000000000000001` can arrive as `84`, and an exact numeric-looking ID can be supplied as a string.
- Displayed-line pins and weights keep their narrower precision rules. A fifth decimal can be valid in a query while remaining ineligible for a displayed-line pin.
- Pasted trade searches, the forms, and suggestions for incomplete sums belong to separate work.

**Execution — not verified.** The review was read-only, so I did not run the gate, tests, or three named seeds.

**Nitpicks.** Finding 3 is wording for an unlikely count. Finding 4 affects the strength of a test. Neither shows a wrong inventory result in ordinary use.

**Brief and prompt.** The prior review and fix-round instructions gave a clear basis for judging this commit.
