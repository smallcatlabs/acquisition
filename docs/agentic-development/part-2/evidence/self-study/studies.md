# Every self-study and rebuild look, 2026-10-26 to 2026-12-07

Sources: the compact session views in `views/<session>.txt` (made by `scripts/view.py`), `owner-messages.jsonl`,
the queued messages found by `cases/rebuilds/queued.py` (missing from the corpus's first pass), the records under
`audits/` and `roadmap/` at the freeze, and `cost/cost.tsv`. Times are UTC. "Kind" is how the opening message was
sent: typed, a button, or pasted (the corpus flags a long untagged message; "pasted" here means its text is a
generic prompt or reads as drafted by an agent). Quotes of the owner are kept to the words a cell needs.

Score columns: **First vs lean** compares the first answer's headline with the opener's lean: with, against, mixed,
or no lean. **Outside check** names which of the conjecture's three was present when the first answer was given:
W = the world's answer (a clock, a count of real files or runs, a site, a real program), P = a count against a
prediction written first, O = an opposed reader charged to break it (Codex = another model family; a same-family
skeptic is marked O-same). A dash means none.

| # | Study (session, opener time) | Kind, lean in his words | Team | First answer's headline | Outside check | Attack and what it changed | Final record's headline | What he said or did |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | STATE-2026-10-26 (<session>, 10-26) | typed; neutral by intent ("[words withheld]"), with "carrying a lot of inertia and mass" | lead + 5 (4 Opus, 1 Sonnet; a Fable synthesis) | Core sound; the weight is real and growing again; nothing retires | W (gate timed, tool driven) | none | same | approved; three milestones made |
| 2 | Roadmap growth and sweep (<session> 10-27; <session> 10-28) | typed; "[words withheld]" | lead + 1 | Sound in its bones, wrong in its particulars | W (issue states) | none | same, as a brief and a packet of decisions | took the packet |
| 3 | TEST-SHAPE (<session>, 10-30) | typed; "[words withheld]" | lead + 5 Opus | "[words withheld]", and the suite is not slow | W (timed) | none | same | "[quotation withheld]"; #137-#143 filed; four done, one declined, two open |
| 4 | Time-seam retrospective (<session>, 11-01) | pasted-looking, 5,337 chars; leans to a reframe but says "[words withheld]" | lead + 1 | The seam is right as built; leftovers are leftovers | W (test time 23 s before and after) | none | same | asked a follow-up (state machines); no change |
| 5 | Language retrospective (<session>, 11-09) | typed; no lean ("[words withheld]") | lead + 10 Opus | Rust's expected cost never showed up; Go the defensible equal | W (commit counts) | none | same | "[quotation withheld]"; #196-#204 filed |
| 6 | Semantic-model (no session in the corpus; record 2026-11-09) | cannot tell | six area reads + a synthesis that re-read 12 citations | Several product faults named (#205-#208, #66) | W (re-read citations) | none | same | #205, #208 done in two days; #66 still open |
| 7 | Governance-2026-11 (<session>, 11-10; a first try <session> [time]) | typed; "I suspect it has accumulated some cruft" | lead + 11 Opus | The core works, keep it; the cost has moved; growth came back | W (49% of commits touch only governance) | Codex on the documents: 3 P2, 2 P3; headline unchanged | same, plus tools | he pushed back on the 800-byte cap; the lead agreed and replaced it; asked for reviewer independence recounted, the lead corrected itself; C170-C185, #221-#234 |
| 8 | Assessment-6-5 (opener <session> 11-19; done by <session> on 11-20) | typed; "[words withheld]" | one cold session from a brief | Five cuts, about 2-3k lines | W (line counts) | none | same | approved all five; done the same day |
| 9 | Whole-project review (<session>, 11-25; orchestrator <session>) | typed; "[words withheld]"; then "[words withheld]" | 12 Opus + 2 Sonnet scouts, a Fable advisor, then 9 Opus investigators | Ten theses; a programme | W (his store measured; an explorer trial found a real fault, #206) + O (Codex skeptic) | Codex narrowed most theses and killed two ("the queue is memory" among them); the programme stood | a programme, A1-B6 | "[quotation withheld]"; then the method review |
| 10 | Method (meta) review (lead <session> 11-25; study <session>) | typed; "[words withheld]"; later "[words withheld]" (11-26) | 9 Opus readers each handed a hypothesis to break, a harness guide, Codex skeptic | Draft: change the method before the programme | O (Codex) + W (hours counted: "[words withheld]") | Codex: "WEAKENED"; headline reversed to "no change at this level beats starting the programme" (but the lead's [time] summary already said the programme can start) | start the programme; three small trials | "[quotation withheld]" three trials; agents own the rulebook |
| 11 | Reading audit (<session>, 11-27) | typed; reading has grown, simplify, minimise the rulings | 6 Opus + 1 Haiku readers, 1 Opus skeptic | The saving is small (15k of 180k tokens); "[words withheld]" | W (40 builders' transcripts, cost) + O-same | skeptic narrowed "the rules only grow" to the registry and checklist | same | "[quotation withheld]"; changes made as a trial; the trial's end was never run |
| 12 | Retirement census (asked in <session> 11-27; study <session>) | typed; "does this system only ever grow in one direction?" | 22 reader runs | 31 retire as they stand, 17 after small work, 145 stay (prior guess about 115) | P (the guess written first) + W | none | same, "housekeeping" | retirement steps followed: 53 entries stand retired at the freeze, from 7 at the census |
| 13 | Road cleanup (<session>, 11-28) | typed; "[words withheld]" | lead + 2 | About half the road is closed or stale | W (issue states) | none | same | cleaned |
| 14 | Hindsight (<session>, 12-03; lead <session>) | pasted generic "[words withheld]" with "[words withheld]" | lead + 5 Opus; then two blind designs (Opus, Fable), Codex x3 | Three changes: derive each tab once; order refresh by likelihood; drop the daemon (10k production + 12k test lines). The daemon costs code, not time (58 ms) | W (prototypes timed) | Codex attack 1: 9 faults, "keep the daemon"; he accepted two costs (queued, [time]) and it went on; attack 2: 8 more, the lead stopped ; he reopened ([time], quoting "22,000 lines", a sum first written at [time]); third form; attack 3: keep the daemon. Lines to delete fell to 7,207, then 5,600 | Stages 1-2 built (measured); the daemon stays | "[quotation withheld]" ; "[quotation withheld]" ; decided "[quotation withheld]" from another session (pasted 12-05) |
| 15 | Simpler-daemon-0 (<session>, 12-05) | typed (brief written elsewhere); simplify | lead + 4 | P3 ("[words withheld]") failed: 4.8% production, 5.2% test; P1, P2, P4 held | P | none | the gain is small | "[quotation withheld]" (12-06) |
| 16 | Faber, then the store as the door (<session>, 12-06) | typed; "[words withheld]" | lead + 5 | "[words withheld]"; then the store as the door, about 9.5k lines | W (the language's source) then P (an Opus reader's predictions: 2.5% outright deletion) | none | not done | declined; wrote a feature request instead |
| 17 | Governance-2026-12 (<session>, 12-07) | typed; "[words withheld]" | lead + 5 Opus; a Fable fourth read of the day's step | Budgets "[words withheld]"; "[words withheld]"; seventh time "written to the cap" | W (commit and byte series) + O-same | fourth read: "done at the first review"; a stopping rule added; headline unchanged | six ideas; "ask, don't store" built (#470) | "[quotation withheld]"; "[quotation withheld]" |

Not counted as studies: part one of this case study (<session>, 10-27; a report for a reader, not a critical study;
the owner's answer 6 says it changed "how and when i intervene to check the governance and cruft accumulation");
the documentation and issues sweep (<session>, 12-02), which acted rather than studied.

## Scoring (rows with a lean and a session)

- With the lean: rows 2, 3, 7, 8, 9, 10, 13, 14 (8). Row 1 mixed-with.
- Against the lean: rows 4, 11, 12, 15, 16 (5). Each had W or P present; row 4's lean was split by its own prompt.
- Mixed: row 17 (budgets defended; "words lost at the cap" agreed).
- No lean or cannot tell: rows 5, 6.
- An opposed reader present: rows 7, 9, 10, 11, 14, 17 (6). It changed the headline in 10 and 14; narrowed it in 9
  and 11; changed nothing in 7 and 17.
