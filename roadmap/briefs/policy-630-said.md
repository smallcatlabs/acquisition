# policy-630-said — The sync policy said in words

Issue #630, first of two steps. Builder: Opus.

## Goal

Wherever the tool shows a sync policy or reports writing one, it says
it in words a player can read: each league it keeps fresh, which tabs
and characters, and how old they may get. The owner agreed to a bare
command taking the policy's league (the second step) on this
condition: an agent writes a policy in conversation, and today the
player is shown JSON, tabs as ids and ages in seconds.

## Inputs

- The owner's word and the form put to him: issue #630.
- C46 (shared semantics in Rust: one function says it, both doors
  print it), C53 (three output levels; JSON changes are additive, a
  list is bounded and counted), C116 (no id in user-facing text), C122
  and C153 (pinned once, lowest; one golden per wording), C143 (shared
  words name no flag), C151 (a row this build cannot read is named).
- Read: `PolicyShown`, `PolicyWritten` and `Account::policy_shown` in
  `acquisition-verbs/src/frontend.rs`; `policy_window` and its
  neighbours in `acquisition-verbs/src/words.rs`; `policy_show` and
  `policy_set` in `acquisition-cli/src/plan_cmd.rs`; `sync_policy` and
  `set_sync_policy` in `acquisition-mcp/src/server.rs`;
  `receipt::policy` in the verbs.
- CI at the last push, `e6f25d1b4`: Gate (Linux) 51218132005, Gate
  (Windows) 51218129176 and Breakers 51218129296, each completed with
  success. A red run on this step's push is its first concern.

## Decisions

1. **One function in the verbs says a policy**, a line for each place
   it names, in realm and league order, from the parsed `SyncPolicy`
   and the account's facts. Both doors print its lines and neither
   words a policy itself.
2. **A line, drafted:** `pc Keepers: every stash tab and every
   character, when older than 1 hour`. A facet the entry leaves out is
   said (`no characters`, `no stash tabs`), since what is not fetched
   is what a player most needs told. The age is `policy_window`'s
   words, the ones a plan already prints; no new formatter.
3. **A list of tabs is said by name**: `2 stash tabs (Currency,
   Maps)`. The name is the one the facts hold for that id in that
   place; an id the facts do not know, or facts that cannot be read,
   is said as the id. Characters are already names. A list says its
   first ten and counts the rest, by the store's one bound.
4. **It is additive on every document (C53)**: `PolicyShown` and
   `PolicyWritten` gain one key, `said`, an array of the lines, so
   `acq policy show --json`, the receipt of `acq policy set` and the
   MCP's `sync_policy` and `set_sync_policy` carry it with nothing
   renamed. No policy stored: the key is absent.
5. **The text of `acq policy show` leads with the lines**, under one
   heading that carries the revision and its age, and keeps the JSON
   value below them, since a person edits that value to write the
   next policy. The text of `acq policy set` prints the lines of what
   is now stored after its first line.
6. **The policies are bounded as the held line is**: ten places a
   realm and the rest counted, every one under `expand`.
7. **A policy this build cannot read is said as today** (C151), with
   no lines.
8. **No preview before a write.** The receipt says what was stored
   and carries its undo, which is the confirmation an agent reads
   back to the player.

## Find first

- The documents: `git grep -n 'PolicyShown\|PolicyWritten' -- crates`
- The tests that assert a shown or a written policy, those that pass
  included: `git grep -nE '"policy"|sync_policy|policy set|policy show' -- 'crates/*/tests/*'`
- The goldens that print one: `git grep -ln 'acq policy' -- 'crates/*/tests/goldens'`
- The words a plan prints for the window: `git grep -n 'policy_window' -- crates`
- The MCP's first turn: the measure in
  `crates/acquisition-mcp/tests/surface_size.rs`.

## Done when

- One function writes the lines, and `git grep -n 'when older than' -- crates | grep /src/`
  prints its file alone.
- The verbs' golden holds a table of entries: every tab and every
  character; a list of tabs, one known by name and one not; a list of
  characters; no tabs; no characters; eleven tabs listed; eleven
  leagues in a realm, bounded and under `expand`; two realms; a PoE2
  entry; an hour, a day and an age that is neither.
- `acq policy show` and `acq policy set`, as text and as `--json`, and
  the MCP's `sync_policy` and `set_sync_policy` carry the same lines
  for one policy, and each frontend's test asserts only that it
  carries what the verbs' golden holds.
- No key of either document is renamed or removed.
- The README's tour line for `acq policy` and both references say
  that a policy is shown in words. If a tool's text grows the MCP's
  first turn past its bound, the bound moves as its comment says and
  the commit states the measure.
- No diff in the protocol crate, the daemon's `src`, the plan crate's
  `place.rs` or `crates/acquisition-cli/src/web*`. The gate is green.

## Not in scope

Which place a bare command takes (the second step). The policy's
stored shape. A preview or a dry run of a write. A policy written from
words.

## Rules

`TEMPLATE.md`; `acq` by hand, the mock-session skill.

## Report

`TEMPLATE.md`.
