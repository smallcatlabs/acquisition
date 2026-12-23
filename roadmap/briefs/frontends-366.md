# frontends-366 — An answer's other ways on are offers

## Goal
Where an answer tells its reader what to send next, the request is in
the answer's document as an offer, on the CLI's `--json` and on the
MCP, and the text reads it from there. Today most answers say it in the
CLI's text alone, so an agent on `--json` or the MCP never meets it.
Issue #366 holds the rule and the "Done when"; what it says of `acq web`
is void (#582 removed the pages), and its counts are stale.

## Inputs
- Rulings: C53 (text is a function of the JSON; ten listed; JSON changes
  are additive), C143 (a way on is a value each surface spells), C146 (a
  count says in its own sentence what to do next), C235 (an offer fills
  a place only from what was read, or names none), C42 (a next step
  carries the plan's budget), C156 (printed commands are quoted), C122
  (a behaviour is pinned once, at the lowest crate).
- C238 (a next step has one home of three), recorded for this step in
  `decisions/frontends.md`: offer, `next`, or words.
- The mechanisms the decisions name, found by `git grep -nE 'fn
  bounded|fn parsed_level|fn act\(|enum Act|fn price_status|fn
  tabs_next|fn read_plan|left_out_needs' -- crates`.
- `crates/acquisition-verbs/src/refusal.rs` (`Way`, `Surface`, `offer`)
  and `ways.rs` (`Offered`, `price_status`): the shape to extend.
- `crates/acquisition-cli/src/terminal.rs` (`Terminal::argv`,
  `parsed_line`) and `crates/acquisition-mcp/src/told.rs`
  (`Spoken::request`, `CALLED`): the two spellers.
- The last push's CI, 0d7e80e3c: Gate (Linux) 51266337282 and Breakers
  51266337326 queued, Gate (Windows) 51266337595 in progress. The step
  goes on.

## Decisions
1. **A hole stays words, with no new key.** A value to choose or an id
   to name is said in the surface's words (`price show <target>`). The
   MCP's reader has each tool's parameters before it already, so a
   template key would say them twice, and a key beside `offers` whose
   request does not run would give "offer" two meanings.
2. **"This request, listing every one" is one new way, `Way::Whole`**,
   holding the account where the verb takes one. Each surface spells it
   as it does `Way::Again`: the CLI from the command as parsed
   (`Repeat::Line`) with the leaf's own flag, `--expand` or `--all` for
   `jobs`; the MCP from the arguments as sent (`CALLED`) with `expand`.
   So filters are carried by construction and one maker serves the text
   and the JSON. A `limit` given stands, since `bounded` lists the whole
   under `expand` whatever the limit; a `--json` given stands too, as in
   `Again`, so a program that asked for JSON is answered in it. A bare
   `policy` or `saved` is spelled with its default leaf, as `price` is
   in `parsed_level`. Ruled out: a field on `Again`, whose meaning is
   that every other word stands; an `expand` on each way, a second list
   of each verb's arguments. "The first N" is a hole: words.
   `store events` has a way of its own, carrying the hours, the limit
   and `summary`, since its text is the summary and its bare JSON the
   event list; the offers of each are its own document's, so the text's
   twin is `store events --summary --json`. `store refused`, which has a
   limit and no `expand`, gets a limit on `Way::RefusedBodies`.
   `shop render`'s `--expand` stays words: it adds an audit, not rows.
3. **The text prints a sendable command only by reading it from the
   document's offers**, a document built by `Terminal::this_command()`,
   since `Terminal::writing()` repeats nothing. A line with no offer
   leaves its command out. The sentences keep their wording and place
   (C146), so only the command inside them moves. A receipt's `undo` and
   `clear` are offers already, under their own keys (C78, a write
   returns the prior): they satisfy C238 and are not said twice.
4. **Offers are made in the verbs crate**, one function per answer
   beside `price_status`, called by both frontends. A way only one
   frontend has is `None` in the other's speller, with a row in its
   `UNSENT` table.
5. **A person's act is `next`** from `Frontend::act`, the one maker.
   Pasting a shop page is not one: it is what the answer is for.
   A plan document's reader (`read_plan`) refuses a member it does not
   know, so it takes `offers` as it takes an age: accepted by shape,
   never read, authorizing nothing. A plan read from stdin offers no
   apply, since the input is spent: words.
6. **`price status` offers a refresh plan only where the policy covers
   the league**; where it does not, the remedy is words.

## Find first
Each search finds candidates; each hit in production rendering is
classed offer, next, hole, help or prose, and a hit in a test, a
parser fixture or the daemon's and client's text is set aside.
- `git grep -n '"[^"]*acq [a-z]' -- 'crates/*/src/*'`,
  `git grep -n '\["acq"' -- 'crates/*/src/*'`,
  `git grep -n '"acq {\|acq {}' -- 'crates/*/src/*'`,
  `git grep -n '"acq"\.to_string()\|"acq"\.into()' -- 'crates/*/src/*'`.
- Lines spelled through a maker or naming a flag alone:
  `git grep -nE 'way_words|printed_line|Way::|--expand|--all|--limit' --
  crates/acquisition-cli/src`.
- The tests that read a printed command or a whole document:
  `git grep -nE "split\('.'\)|strip_prefix|split_once|assert_spoken_as|left_out_needs" -- 'crates/*/tests/*' 'crates/*/src/*'`.

## Done when
- Each answer of tabs, price, shop, store, accounts, refresh, policy,
  jobs, submit, leagues and saved that names a sendable request in its
  text carries it in `offers`, `undo` or `clear` on `--json`, and its
  MCP twin carries it where the MCP sends that way.
- Each person's act an answer's text names is in its `next`.
- One CLI test holds a table of answers over the seeded worlds, each row
  naming the offers its document must carry whatever the text says. For
  each row, every command the text prints is in the document, or in a
  table of holes, and every offer runs as printed, or parses where it
  needs a daemon. The rows include `tabs` cut under both `--type` and
  `--never-fetched`, whose offer answers the same selection whole, a
  budgeted plan, `store events` over a window, and `price status` in a
  league the policy does not cover.
- A plan document with its offers reads back through `--apply`, and a
  stray member is still refused.
- One MCP test sends each answer's offers back and none is refused.
- The four searches' remaining hits are classed in one table in the
  tests: spellers, person's acts, holes, help and prose.
- C238 is in `decisions/frontends.md`, and `bothy.py check` passes.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope
- The protocol's wire, and the daemon's and client's own sentences.
- A shared rendering of a tool's arguments inside a sentence, and the
  unknown-account words on the MCP: named in the close with a home.
- `diagnose`'s report, which is pasted and never run; `dash`, whose line
  is a refusal of a terminal it cannot draw on; the search's own
  continuations; the words of refusals.
- The watch stream's shape: a `jobs --watch` snapshot is the `jobs`
  document and gets what that gets.
- An MCP way to apply a plan by its league: it applies the plan handed
  to it, as `told.rs` says.
- New ways no answer names today.

## Rules
`TEMPLATE.md`. No push: the launching session checks the gate and
pushes.

## Report
`TEMPLATE.md`.
