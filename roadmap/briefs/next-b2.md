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
  wording), C46 (shared semantics in Rust), C1 (the crate edges),
  C156 (a printed command is quoted for its shell).
- `crates/acquisition-verbs/src/refusal.rs`: `Way`, `Surface`,
  `document`, `offer`, `faulted`; its module doc defines `offers`
  and `next`. `crates/acquisition-verbs/src/fault.rs`.
- The copies of a fault's remedy: `fault_words` in
  `crates/acquisition-cli/src/terminal.rs` and in
  `crates/acquisition-mcp/src/told.rs`; and
  `crates/acquisition-cli/src/web/mod.rs`, `Paged::words`, which
  says the cause alone where a page takes every offer.
- `crates/acquisition-cli/src/price_cmd.rs`: the `next:` line of
  `price status` that spells a refresh plan.
- `roadmap/reviews/next-b2-brief-1d09d9de.md`: the cases this brief
  was rewritten to hold.
- CI on `main`, each gate's last run:
  `gh run list --branch main --workflow "Gate (Linux)" --limit 1`
  and the same for `"Gate (Windows)"`. A red run is your first
  concern.

## Decisions

1. **Three kinds of way on, and each has one home.**
   - *A request the reader sends as printed* is an offer: `offers`,
     each `{request, says}`, made from a `Way` and spelled by the
     surface. An offer always runs as printed.
   - *An act only a person may take* (a login, a daemon stopped) is
     `next`, one sentence, as a refusal's is.
   - *A way with a hole* (a policy to write, a league to name) is
     words, never a request with a blank and never a `Way`. Its
     home is the document's own sentence, a refusal's `error`, as
     today. No key is added for it. An answer that needs one waits
     for the issue this step drafts.
2. **An answer's keys are the refusal's, meaning the same**:
   `offers` and `next`, absent, never null, when it has none.
3. **The text reads the document, kind by kind.** A sendable way's
   line is made from its offer by the surface's speller; a person's
   act from `next`; a way with a hole from the one maker's words.
4. **One maker of a fault's words, in the verbs crate.** One
   exhaustive match over `Fault`. A surface supplies spellings from
   closed lists and nothing else: a request for a `Way`, as now;
   the name of a verb; the name of a request's field (`league` is
   `--league` at a terminal); how it says a person's act. The
   terminal's sentences do not change, byte for byte. The MCP's
   change only where they differ from the terminal's for no reason
   of the surface, each read in its golden's diff. `Paged::words`
   keeps its two arms and calls the one maker where it called the
   terminal's.
5. **A remedy that is sendable is in the document.** Where a fault's
   words spell a command or a tool call that runs as printed, the
   document carries it as an offer and the words spell that offer.
6. **No way is dropped silently.** Where a surface sends no request
   for a way (`Surface::request` gives none), a table in the tests
   says so by ruling; anything else unsendable fails a test.

## Find first

Each finds candidates; class them in your report.

- The hand-spelled commands, three searches over
  `'crates/*/src/*'`: `git grep -n '"[^"]*acq [a-z]'`,
  `git grep -n '\["acq"'` and `git grep -n '"acq {\|acq {}'`. Their
  counts by file are this step's before-numbers.
- `git grep -n 'fault_words' -- crates` : the makers, their callers
  and where one is passed as a value.
- `git grep -n 'Surface for' -- crates` : every surface a new
  spelling is written on.
- `git grep -ln 'next:' -- 'crates/*/tests/goldens/*'` and
  `git grep -n '"offers"' -- 'crates/*/tests/*'` : the goldens and
  tests that hold a way on.
- `git grep -n 'price_status' -- crates/acquisition-mcp/src`.

## Done when

- Over the seeded world, `acq --json price status` for a league
  with no facts, and the MCP's `price_status`, carry `offers` with
  the refresh plan; the text's `next:` line is made from that
  offer; a test sends the offer back through each door and it is
  accepted. The other branches of that text are not touched.
- `git grep -n 'fn fault_words' -- crates` finds one, in the verbs
  crate. No frontend matches on `Fault` to make words, but
  `Paged::words`'s two arms.
- A table whose rows are made once, in the verbs crate, by a match
  over `Fault` with no wildcard, run by each frontend's tests
  through its real surface: for each fault, whether its remedy is
  an offer, `next`, words that name a verb, or none; each offer, as
  that surface spells it, accepted by its verb or its tool; `next`
  present where the remedy is a person's act; and decision 6's
  table.
- No golden under `crates/acquisition-cli/tests/goldens` changes in
  a refusal's words. Each MCP golden that changes is named in the
  commit message with what changed.
- The commit message carries the before- and after-numbers of the
  three searches, and what is left by verb.
- `crates/acquisition-mcp/tests/goldens/counted_tasks.txt`: its
  diff is in the commit, or the message says no line moved.
- The references regenerated where a tool's text changed.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- The other hand-spelled lines, verb by verb, and a key for a way
  with a hole in an answer: one issue, whose body you write to
  `next-b2-rest.md` in your notes folder (by verb, the command that
  counts each, decision 1's kind for a sample); the orchestrator
  files it.
- The MCP answering in text; the web as its own crate; a `Way` with
  a blank; `shop`'s renderer (C1).
- `acq web`'s pages and goldens (parked): a new spelling is written
  on `Paged` as it must compile, and no page changes.

## Rules

`TEMPLATE.md`. Every `acq` you run is in a mock world (the
mock-session skill); never a bare `acq`, never the owner's store.
Before building, tell the orchestrator if decision 4 or 5 has a
fault you can see in the code. Commit and push are yours on a green
gate (C171); the close is the orchestrator's.

## Report

`TEMPLATE.md`.
