# policy-630-first — The policy's places first, and one plain refusal

Issue #630, second of two steps, after `policy-630-said`: its close
closes the issue. Builder: Opus.

## Goal

A request that leaves its realm or league unnamed is settled over one
list, whatever the verb: the places the sync policy names, and where
it names none, the places the store holds. A player of one challenge
league with old characters in Standard gets their league from a bare
`acq tabs`. A refusal for an unnamed place is written by one function
that says what the list is and concludes nothing, so #366 builds its
offers on one writer.

## Inputs

- The owner's word, on #630: "agreed, policy first, with some way to
  show as suggested." C236 (a request's places), amended in this
  brief's commit, is the rule. C235 (the unnamed place) stands as
  written. `policy-630-said` gave the way to show.
- C38 (a plan file keeps its place), C46 (one semantics), C53 (JSON
  changes are additive, no kind renamed), C143 (shared words name no
  flag), C153 (one golden per wording).
- The record of what this replaces: `git show -s e6f25d1b4`, and the
  three reviews it names.
- Read whole: `acquisition-plan/src/place.rs`; `placed` and
  `held_and_covered` in `pricing.rs`; `Account::place`, `realm` and
  `Opened::read_place` in the verbs' `frontend.rs`; `placing` and
  `plan_of` in `refusal.rs`.
- CI: `TEMPLATE.md`'s commands and its rule for a red run.

## Decisions

1. **One list for every request.** The candidates are the places the
   policy names in a realm the request's endpoints take; where that is
   none (no policy, one this build cannot read, or none it can use),
   the places the facts hold. The list is chosen once, then narrowed
   by what is named. `resolve`, `resolve_realm` and pricing's `placed`
   take it from one function.
2. **The table.** Named whole: as named. One candidate fits: it.
   Several fit: refused, each offered as the same request. A league
   named that no candidate has: the only realm among them, else each
   realm offered with that league (C235). None fits what is named:
   refused, the list said, nothing offered. No candidate at all:
   refused; a job sent by hand that lacks only its realm is offered
   each realm its endpoints take, as today.
3. **Nothing falls back per case.** A realm named in which the policy
   names nothing is refused with the policy's list, though the store
   holds a league there. The owner took that cost.
4. **Targets stand as they do**: a named tab, character or item goes
   where the facts hold it, policy or not, and narrows nothing where
   no one place holds all of them.
5. **A plan of the stored policy is refused where none is stored**, in
   the compile's own words, as today. `Asks` keeps only what still
   changes an answer; a variant that no longer does goes.
6. **One writer of the refusal**, in place of `several`, `uncovered`,
   `unsettled` and `nothing`. Its sentence is the list's source, the
   list, and the field that names one, drafted:
   - `the sync policy names pc Keepers, pc Standard: \`league\` names one`
   - `the store holds pc Keepers, poe2 Standard: \`realm\` and \`league\` name one`
   - `the sync policy names no league and the store holds none: \`realm\` and \`league\` name one`
   - a league named that no candidate has, over several realms, keeps
     today's sentence with the source's word for "held".
   It says nothing of why: no "held in several places", no "covers no
   league of", no "with stash tabs". `kind` is `several_places` where
   two or more are offered and `refused` otherwise, as today.
7. **The rows are the list.** `places` holds exactly the places the
   sentence says, written with their count and the offers by
   `Places::told`; an offer is made for each row that fits what is
   named, and for no other place.
8. **`apart` goes with them** if a price request whose targets sit in
   different places is then answered by the price's own not-found,
   which says where a target is. Try it on the first half's golden
   case; if it is not, `apart` stays for pricing alone, and the report
   says what the case answers.
9. **A read settled into a place with nothing fetched says so**, and
   names the refresh. Where `tabs`, `price status` or `shop render`
   does not, it takes the sentence its neighbours print; no new one.

## Find first

- The writers and their callers: `git grep -nE '\b(several|uncovered|unsettled|nothing|apart)\(' -- crates/acquisition-plan/src`
- What reads `Listed` and `Asks`: `git grep -nE 'Listed::|Asks::' -- crates`
- The sources: `git grep -nE 'of_facts|of_policy|facts_and_policy|held_and_covered' -- crates`
- The goldens that hold these words: `git grep -lE 'several places|is held in|covers no league|neither the store' -- crates | grep /tests/`
- The tests of what a bare verb takes: `git grep -nE 'fn c23[56]_' -- crates`
- What a read prints over a place with no facts: run `tabs`, `price
  status` and `shop render` there in a mock world, and report each.

## Done when

- One function chooses the candidates, and
  `git grep -nE 'of_facts\(|of_policy\(' -- crates | grep /src/`
  prints its body and the function definitions alone.
- One function writes the refusal, and the four it replaces are gone;
  the report states `place.rs`'s lines before and after.
- Over `seeded.rs`'s `split` (facts in one place, policy naming
  another), on the CLI and the MCP, a bare `tabs`, `price status`,
  `shop render`, `stashes` and plan all answer the policy's place,
  and the three reads say nothing is fetched there and name the
  refresh.
- A world whose facts hold two places and whose policy names one: a
  bare read answers the policy's. The same world with no policy: it
  is refused with the facts' two.
- A test holds, over every case of the resolver's goldens, that each
  place a refusal's sentence says is one of its rows, and each offer
  is for a row.
- Each offer of a refusal, sent as printed, answers in its place, on
  both frontends (the tests `e6f25d1b4` names, kept).
- The desktop's `--league` alone opens in the realm the policy names
  it in.
- The README's paragraph on the one league, the help of each verb's
  `--league` and `--realm`, and both references say the policy first.
- No diff in the protocol crate, the daemon's `src` or
  `crates/acquisition-cli/src/web*`. The gate is green.

## Not in scope

A key that says where a place came from: the answer says its place and
`policy show` says the policy. A fold of `placed` into `resolve`. The
desktop's chooser, which lists what the store holds. A remembered
league ("Not doing"). Every other way on (#366).

## Rules

`TEMPLATE.md`; `acq` by hand, the mock-session skill. A fix round
answers a finding with a cut or a narrower sentence, never a new case
in the writer.

## Report

`TEMPLATE.md`.
