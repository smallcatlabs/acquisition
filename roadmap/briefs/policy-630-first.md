# policy-630-first — The policy's places first, and one plain refusal

Issue #630, second of two steps, after `policy-630-said`: its close
closes the issue. Builder: Opus.

## Goal

A request that leaves its realm or league unnamed is settled over one
list, whatever the verb: the places the sync policy names, and where
it names none, the places the store holds. A player of one challenge
league with old characters in Standard gets their league from a bare
`acq tabs`. The refusal for an unnamed place is written by one
function that says what the list is and concludes nothing, so #366
builds its offers on one writer.

## Inputs

- The owner's word, on #630: "agreed, policy first, with some way to
  show as suggested." C236 (a request's places), amended with this
  brief, is the rule; C235 (the unnamed place) stands, its exclusions
  too: `search`, a listing over every place, a job submitted raw.
- C38 (a plan file keeps its place), C46 (one semantics), C53 (JSON
  is additive, no kind renamed, a list bounded), C143 (shared words
  name no flag), C153 (one golden per wording).
- What this replaces: `git show -s e6f25d1b4` and the reviews it names.
- Read whole: `acquisition-plan/src/place.rs`; `placed` and
  `held_and_covered` in `pricing.rs`; `Account::place`, `realm` and
  `Opened::read_place` in the verbs' `frontend.rs`; `placing` and
  `plan_of` in `refusal.rs`.
- CI at the last push, `34680fd2d`: Gate (Linux) 51223917620
  succeeded; Gate (Windows) 51223917308 was in progress; Breakers did
  not run. A red run is this step's first concern.

## Decisions

1. **One list for every request**, from one function that `resolve`,
   `resolve_realm` and pricing's `placed` call: the places the policy
   names in a realm the request's endpoints take; where that is none
   (no policy, one this build cannot read, none it can use), the
   places the facts hold in such a realm. It is chosen once, then
   narrowed by what is named: a realm named in which the policy names
   nothing is refused with the policy's list, though the store holds a
   league there. The owner took that cost.
2. **The table.** Named whole: as named. One candidate fits: it.
   Several fit: refused, each offered as the same request. A league
   named that no candidate has: the only realm among them, else each
   realm offered with that league (C235). None fits: refused, the
   list said, no place offered. No candidate: refused; a job sent by
   hand that lacks only its realm is offered each realm its endpoints
   take, as today.
3. **Targets stand as `find` has them**: a target the facts do not
   know narrows nothing; the known ones narrow together to where the
   facts hold them all, policy or not, and narrow nothing where no
   place does.
4. **A plan of the stored policy keeps the compile's refusal** where
   no policy is stored and where this build cannot read it, before any
   place is resolved. `Fault::NotCovered` and its plans (`plan_of`)
   stay. `Asks` keeps only what still changes an answer.
5. **One writer**, in place of `several`, `uncovered`, `unsettled` and
   `nothing`. Its sentence is the list's source, the list, and the
   field that names one, drafted:
   - `the sync policy names pc Keepers, pc Standard: \`league\` names one`
   - `the store holds pc Keepers, poe2 Standard: \`realm\` and \`league\` name one`
   - no candidate: `the sync policy names no league for this request
     and the store holds none: \`realm\` and \`league\` name one`
   - the same, for a job offered realms: `…: \`realm\` names one of
     pc, xbox, sony`
   - a league named that no candidate has, over several realms, keeps
     today's sentence, the source's word for "held".
   It says nothing of why. `kind` is as today: `several_places` where
   several candidates fit, `refused` otherwise, realms offered or not.
6. **The rows are the list.** `places` holds exactly the places the
   sentence says, by `Places::told`. Each row that fits what is named
   has one offer, the same request there; past the bound comes the one
   that lists every place, as today; nothing else is offered.
7. **`apart` and pricing's not-found stay as they are**, outside the
   writer: a price's targets held apart are pricing's own to say.
8. **No read's words change.** A read settled into a place with
   nothing fetched answers as it does when that place is named whole.

## Find first

- The writers: `git grep -nE '\b(several|uncovered|unsettled|nothing|apart)\(' -- crates/acquisition-plan/src`
- The variants: `git grep -nE 'Listed::|Asks::' -- crates/acquisition-plan/src crates/acquisition-verbs/src crates/acquisition-cli/src/run.rs crates/acquisition-cli/src/plan_cmd.rs crates/acquisition-mcp/src crates/acquisition-desktop/src`
- The sources: `git grep -nE 'of_facts|of_policy|facts_and_policy|held_and_covered' -- crates`
- The words, fixtures and assertions apart: `git grep -nE 'several (places|realms)|is held in|covers no league|neither the store|no league (to read|is held)|nothing in the store or' -- crates | grep /tests/`
- The tests: `git grep -nE 'fn c23[56]_|fn split' -- crates`
- The flags and the README: `git grep -nE 'Without it|unless you name' -- crates/acquisition-cli/src/cli.rs crates/acquisition-mcp/src/params.rs README.md`
- A read over a place with no facts: run `tabs`, `price status` and
  `shop render` there in a mock world, named whole, and report each.

## Done when

- One function chooses the candidates:
  `git grep -nE 'of_facts\(|of_policy\(' -- crates | grep /src/`
  prints its body and the two definitions alone.
- One function writes the refusal and the four are gone. The commit
  states `wc -l crates/acquisition-plan/src/place.rs` beside
  `git show afb89796d:crates/acquisition-plan/src/place.rs | wc -l`.
- Over `split` (facts in one place, policy naming another), a bare
  `tabs`, `price status`, `shop render` and plan answer the policy's
  place on the CLI and the MCP, and a bare `stashes` on the CLI, each
  as the same request named whole does.
- Facts in two places, policy naming one: a bare read answers the
  policy's. No policy: refused with the facts' two. Policy pc, facts
  xbox, a read naming xbox alone: refused with the policy's list and
  no place offered. A PoE2-only policy: a bare `tabs` is settled by
  the facts. A plan of a policy absent or unreadable, over facts that
  would settle it: the compile's refusal.
- A test holds, over every case of the resolver's goldens the writer
  wrote: the places its sentence says are its rows, in order; each
  row that fits has exactly one offer; a list past ten keeps its
  count and the offer that lists every place.
- The replay tests `e6f25d1b4` names still pass, on both frontends.
- The desktop's `--league` alone opens in the realm the policy names
  it in.
- The README's paragraph, each flag's help and both references say
  the policy first.
- No diff in the protocol crate, the daemon's `src` or
  `crates/acquisition-cli/src/web*`. The gate is green.

## Not in scope

A key that says where a place came from. A fold of `placed` into
`resolve`. The desktop's chooser. Raw submissions and their decode
default. A remembered league ("Not doing"). Every other way on (#366).

## Rules

`TEMPLATE.md`; `acq` by hand, the mock-session skill. A fix round
answers a finding with a cut or a narrower sentence, never a new case
in the writer.

## Report

`TEMPLATE.md`.
