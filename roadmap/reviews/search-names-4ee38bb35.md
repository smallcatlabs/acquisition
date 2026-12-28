4ee38bb35 — done-when does not fully hold by inspection: two search-authoring faults remain.

Findings:

- **P2 — crates/acquisition-search/tests/seat_faults.rs:786 — shapes 2, 6.** The new assertion pins an unusable query reading: client input `pseudo.life>=90` offers `pseudo.total_life`, which `Parser::comparison` refuses because it lacks a comparison. Preserve the operator and operand when suggesting a replacement within a query, and check that each offered query parses and binds. An agent following this suggestion meets another refusal on any account; no unusual persisted or upstream input is required.

- **P2 — crates/acquisition-search/src/parse.rs:1470 — shape 3.** The case fix covers item terms but leaves the same `is` dispatch case-sensitive inside line groups: client input `line(IS:fractured)` becomes an unknown attribute, while `line(is:fractured)` works. Normalize reserved names before dispatch wherever they are legal, and pin both item and member contexts. Users or agents capitalizing a line predicate meet this on ordinary accounts, independently of stored items.

Cases the brief accepts:

- Suggestions remain proposals rather than automatic bindings, consistent with the ruling against fuzzy matching.
- A league no listing names keeps the realm’s oldest listing age; the strengthened fixture represents that intended fallback.

What I did not check and why:

- Execution, including tests and the gate: **not verified**, as requested.
- I reviewed the fixed commit and affected callers; later commits and roadmap edits were excluded.

Nitpicks for unlikely cases: none.

The issue bodies were not supplied, so completion was judged against the four faults stated in the commit message rather than independent issue acceptance criteria.
