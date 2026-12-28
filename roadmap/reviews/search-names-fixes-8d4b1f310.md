8d4b1f310 — done-when does not fully hold by inspection: suggestions can still offer queries that binding refuses.

Findings:

- **P2 — crates/acquisition-search/src/bind.rs:969 — shape 6.** Rebuilding a sum after its first binding failure leaves other invalid terms intact, producing an unusable suggestion. Client input `sum(life, res)>=100` offers `sum(pseudo.total_life, res)>=100`, which fails again because `res` remains unknown. Whole-query suggestions must bind in their enclosing context; suppress them when untouched terms fail, and pin this with a sum containing two unknown names. Users or agents composing sums from ordinary stat shorthand can meet this on any account; no unusual persisted or upstream input is needed.

Cases the brief accepts:

- Near names remain proposals requiring an explicit query edit, rather than automatic fuzzy bindings, as the prior review accepts.

What I did not check and why:

- Execution, tests and the gate: **not verified**, as requested.
- The later test-helper change was excluded; source and test readings used the reviewed commit.

Nitpicks for unlikely cases: none.

Prompt or plan changes: none; the saved review supplied concrete acceptance criteria for this fix round.
