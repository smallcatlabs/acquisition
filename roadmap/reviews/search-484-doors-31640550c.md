`f9fc7fa34..31640550c` (`81c4ce757` and `31640550c`) meets the brief’s source and fixture conditions. The pasted-weight fixture passes the original query string to `decode` and distinguishes weight 1 from the refused `0.00011`.

**Findings**

- **P2 · Shape 4** · `crates/acquisition-search/src/trade/translate.rs:948` — For pasted client input `{"min":"80"}`, the new refusal prescribes digits and decimal limits that `80` already satisfies. The fixture now pins that advice. A person or agent importing a hand-edited query can meet this whenever a numeric bound is quoted. Tell them to use the JSON number `80` without quotes. Keep the digit-limit remedy for an out-of-range number or form entry.
- **P3 · Shape 1** · `crates/acquisition-search/src/exact.rs:35` — “A box reads exactly what the translation will” overstates the shared rule. Entering `10000` in a web weight box produces a JSON number, then translation refuses it because a weight allows four whole digits. This is client input, and anyone entering an oversized weight can see the distinction. Describe `read_box` as checking numeric syntax and the displayed limits, with field-specific checks applied during translation.
- **P3 · Shape 1** · `crates/acquisition-search/src/trade/translate.rs:137` — The module doc, `weights` doc, and catalogue describe every pasted number as a float. For the hand-made client bound `9007199254740993`, serde_json retains the integer and the refusal prints those exact digits. Converting it to `f64` would produce `9007199254740992`. Describe the rule in all three places in terms of the decoded JSON number’s printed spelling. The rounded fractional-weight example remains accurate.

**Cases the brief accepts**

- Pasting the decimal weight `1.00000000000000001` loses its extra precision during JSON decoding and yields weight 1.
- Exponent-form entries are checked after float conversion, so `1.00000000000000001e0` can pass where the same mantissa typed as a plain decimal is refused.
- The window accepts `2,5` and `1,0000` and rejects ambiguous `1,000`. The web form preserves `2,5` as a string.

**Not verified:** Gate status, test outcomes, and test count. The review was read-only.

**Nitpicks:** Both P3 findings affect wording alone.

**Brief change:** Decision 3 should say “decoded JSON number” so its wording covers both exact integers and rounded fractions.
