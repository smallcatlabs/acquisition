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
- C238, the ruling this step adds to `decisions/frontends.md`: the three
  kinds of way on, and the home of a way with a hole.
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
   holding the account where the verb takes one. The CLI spells it from
   the command as parsed, as it does `Way::Again` (`Repeat::Line`), and
   adds the leaf's own flag: `--expand`, or `--all` for `jobs`. So the
   request's filters are carried by construction, where today's `tabs`
   line loses `--type` and `--never-fetched`. A `--limit` it was given
   stands, since the store's `bounded` lists the whole under `expand`
   whatever the limit says. A bare `policy` or `saved` is spelled with
   its default leaf, as `price` is in `parsed_level`. Ruled out: a field
   on `Again`, whose meaning is that every other word stands; an
   `expand` on each way, a second list of each verb's arguments.
   The MCP sends none, by ruling, with a row in its `UNSENT` table: its
   answer already says `left_out_needs: "expand"`, an argument of the
   tool just called. "The first N" is a hole, so it stays words.
   Two verbs do not take it: `store events`, whose text is the summary
   and whose bare `--expand` lists events, has a way of its own that
   carries its window; `store refused`, which has a limit and no
   `expand`, gets a limit on `Way::RefusedBodies`.
   `shop render`'s `--expand` stays words: it adds an audit, not rows.
3. **The text prints a sendable command only by reading it from the
   document's offers**, a document built by `Terminal::this_command()`,
   since `Terminal::writing()` repeats nothing. A line with no offer
   leaves its command out. The sentences keep their wording and place
   (C146), so only the command inside them moves.
4. **Offers are made in the verbs crate**, one function per answer
   beside `price_status`, called by both frontends. A way only one
   frontend has is `None` in the other's speller, with a row in its
   `UNSENT` table.
5. **A person's act is `next`** from `Frontend::act`, the one maker.
6. **`price status` offers a refresh plan only where the policy covers
   the league**; where it does not, the remedy is words.

## Find first
- The hand-spelled lines, each classed offer, next, hole, help or prose:
  `git grep -n '"[^"]*acq [a-z]' -- 'crates/*/src/*'`,
  `git grep -n '\["acq"' -- 'crates/*/src/*'`,
  `git grep -n '"acq {\|acq {}' -- 'crates/*/src/*'`,
  `git grep -n '"acq"\.to_string()\|"acq"\.into()' -- 'crates/*/src/*'`.
- The tests that read a printed command:
  `git grep -n "split('\`')" -- 'crates/*/tests/*' 'crates/*/src/*'`.
- The documents pinned whole: `git grep -ln 'left_out_needs' -- crates`.

## Done when
- Each answer of price, shop, store, accounts, refresh, policy, jobs,
  leagues and saved that names a sendable request in its text carries it
  in `offers` on `--json`, and its MCP twin carries it where the MCP
  sends that way.
- Each person's act an answer's text names is in its `next`.
- One CLI test runs each such verb over the seeded worlds, takes every
  command its text prints, and finds it in the document's offers, undo,
  clear or next, or in a table of holes; and every offer runs, or for a
  request that needs a daemon parses, as printed.
- One MCP test sends each answer's offers back and none is refused.
- The four searches' remaining hits are classed in one table in the
  tests: spellers, person's acts, holes, help and prose.
- C238 is in `decisions/frontends.md`, and `bothy.py check` passes.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope
- The protocol's wire, and the daemon's and client's own sentences.
- A shared rendering of a tool's arguments inside a sentence, and the
  unknown-account words on the MCP: named in the close with a home.
- `diagnose`'s report, which is pasted and never run.
- New ways no answer names today.

## Rules
`TEMPLATE.md`. No push: the launching session checks the gate and
pushes.

## Report
`TEMPLATE.md`.
