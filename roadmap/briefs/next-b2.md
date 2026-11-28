# next-b2 — An answer carries its ways on

## Goal

Where an answer tells its reader what to do next, the way on is in
the answer's document, as a refusal's is, so `--json` and the MCP
get it because it is there and the text is made from it. Today a
refusal carries `offers` and `next`, a receipt carries `undo`, and
an answer's remedy is a sentence one frontend spells by hand: an
agent at the MCP never gets it, and a fault's remedy is written
twice, once per frontend, and drifts. This step states the rule,
lands its two first uses, and counts what is left
(`audits/whole-review-2026-11/NEXT.md`, B2;
`audits/whole-review-2026-11/next/reports/words.md`, §3, §6).

## Inputs

- C53 (text is a function of the JSON; on the MCP the JSON is the
  text), C143 (a shared text speaks the request's words, and a way
  on is a value each surface spells), C149 (every answer one
  object), C116 (no id in user-facing text), C153 (one golden per
  wording), C46 (shared semantics in Rust), C1 (the plan crate
  cannot link the verbs), C156 (a printed command is quoted for its
  shell), C165 (a failed job's way on).
- `crates/acquisition-verbs/src/refusal.rs`: `Way`, `Surface`,
  `document`, `offer`, `faulted`; its module doc defines `offers`
  and `next`. `crates/acquisition-verbs/src/receipt.rs`: `undo`.
- The two copies of a fault's remedy:
  `crates/acquisition-cli/src/terminal.rs`, `fault_words`;
  `crates/acquisition-mcp/src/told.rs`, `fault_words`.
- `crates/acquisition-cli/src/price_cmd.rs`: the `next:` line of
  `price status` over a league with no facts.
- `audits/whole-review-2026-11/issues/price-status-json-has-no-way-on.md`.
- CI on `main`, each gate's last run:
  `gh run list --branch main --workflow "Gate (Linux)" --limit 1`
  and the same for `"Gate (Windows)"`. A red run is your first
  concern.

## Decisions

1. **Three kinds of way on, and each has one home.**
   - *A request the reader sends as printed* is an offer:
     `offers`, each `{request, says}`, made from a `Way` and spelled
     by the surface. An offer always runs as printed; that promise
     is not weakened.
   - *An act only a person may take* (a login, a daemon stopped) is
     `next`, one sentence, as a refusal's is. On a surface whose
     reader is a person it may name the command; on the MCP it says
     a person does it.
   - *A way with a hole* (a price to choose, a policy to write) is
     never a request with a blank and never a `Way`. It is a
     sentence in the request's words that names the verb to use,
     and the verb's name is the surface's to spell. Where a read
     shows what to fill in, that read is the offer beside it.
2. **An answer's keys are the refusal's, meaning the same.** A
   document that has a way on carries `offers` or `next`; absent,
   never null, when it has none. No third key.
3. **The text reads the document.** A line that tells the reader a
   way on is made from the document's offer by the surface's
   speller, so a text cannot spell a way its JSON lacks.
4. **One maker of a fault's remedy, in the verbs crate.** One
   exhaustive match over `Fault` gives its words, its ways and its
   person's act; a surface supplies only how it sends a request,
   how it names a verb, and whether its reader is a person. The two
   `fault_words` go. Where the two say different things today, the
   one maker says what is true on each surface, and each changed
   golden is read before it is committed.
5. **No way is dropped silently.** Where a surface holds no request
   for a way (`Surface::request` gives none), a table in the tests
   says so by ruling, and anything else unsendable fails a test.

## Find first

Each finds candidates; class them in your report.

- `git grep -n '"[^"]*acq [a-z]' -- 'crates/*/src/*'` : the
  hand-spelled commands. Report the count by file; it is this
  step's before-number.
- `git grep -n 'fn fault_words\|fault_words(' -- crates` : the two
  makers and their callers.
- `git grep -n 'Surface for\|impl Surface' -- crates` : every
  surface a new method must be spelled on, the web's among them.
- `git grep -ln 'next:' -- 'crates/*/tests/goldens/*'` and
  `git grep -n '"offers"' -- 'crates/*/tests/*'` : the goldens and
  tests that hold a way on.
- `git grep -n 'price_status' -- crates/acquisition-mcp/src` : the
  tool the first slice changes.

## Done when

- Over the seeded world, `acq --json price status` for a league
  with no facts, and the MCP's `price_status`, carry `offers` with
  the refresh plan; the text's `next:` line is made from that
  offer; a test sends the offer back through each door and it is
  accepted.
- `git grep -n 'fn fault_words' -- crates` finds one, in the verbs
  crate, and neither frontend matches on `Fault` to make words.
- A surface used only in tests records every way the fault words
  and the `price status` text spell; each is accepted by its verb
  or tool, or stands in decision 5's table.
- The before-number and the after-number of the first "Find first"
  command, in the commit message.
- The references regenerated where help or a tool's text changed;
  the diff of `acquisition-mcp/tests/goldens/counted_tasks.txt` in
  your report, whole.
- A file in your notes folder, `next-b2-rest.md`: the body of one
  issue for what is left, by verb, with the command that counts
  each and decision 1's class for a sample of each verb's lines.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- The other hand-spelled lines, verb by verb: the issue above.
- The MCP answering in text; the web as its own crate; a `Way`
  variant with a blank; `shop`'s renderer (C1).
- `acq web`'s pages and goldens (parked): a new `Surface` method is
  spelled there as it must compile, and no page changes.
- Anything of the road beyond this step.

## Rules

`TEMPLATE.md`. Every `acq` you run is in a mock world (the
mock-session skill); never a bare `acq`, never the owner's store.
Before building, tell the orchestrator if decision 1 or 4 has a
fault you can see in the code. Commit and push are yours on a green
gate (C171); the close is the orchestrator's.

## Report

`TEMPLATE.md`.
