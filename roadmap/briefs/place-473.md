# place-473 — One rule for a realm or a league left unnamed

Issue #473, first of two steps: the rule, its resolver and the pricing
verbs. `place-473-doors` puts every other verb through it and closes
the issue. Builder: Opus.

## Goal

One resolver settles the realm or the league a request leaves unnamed:
the only one held, else a refusal that lists what is held, each place
the same request again, runnable as printed. `price show` and `price
list` read by it, with no exception: a character the listing gave no
league, and what it wears, is held in each league its realm holds.

## Inputs

- The rule: the owner's two words on #473. The design:
  `roadmap/briefs/place-design.md`; where it and "Decisions" differ,
  this brief stands.
- The review this answers:
  `roadmap/reviews/place-473-brief-ea3b5fcd.md`.
- C235 (the unnamed place) and C236 (where a place is held), amended
  before the build; C46 (shared semantics in Rust), C47 (a stable
  kind), C53 (JSON changes are additive; ten listed, the rest
  counted), C61 (a character with no league), C143 (shared words name
  no flag), C156 (printed commands quoted), C122 (pinned once, lowest),
  C153 (one golden a wording).
- Read: `pricing.rs` in the plan crate; `refusal.rs` in the verbs;
  `parsed_level` in the CLI's `terminal.rs`; `Spoken` in the MCP's
  `told.rs`; `Family::accepts` in the protocol.
- CI: `TEMPLATE.md`'s commands and its rule for a red run.

## Decisions

1. **The resolver is `acquisition-plan/src/place.rs`**, since `price
   show|list` resolve inside that crate and the CLI and the MCP both
   link it. One pure function takes what was named, whether the
   request takes a league, the places held and its targets' places.
   Its candidates come from `Store::leagues_held` over `Realm::ALL` and
   from the policy.
2. **What is named is read as named.** Only places that agree with it
   are candidates, are listed and are offered. A league named and held
   nowhere is read in the only realm held; several realms held, each is
   listed with that league. Where none agrees, the refusal (kind
   `refused`) says in words what is held and what the policy covers.
   Two rules hold every offer (C235). It answers: it is made only where
   the request it prints would be read, and what is still missing (the
   league of a character with none, in a realm that holds none; one
   place for targets held apart) is said in words. It says where it
   reads: the same request again fills only what was unnamed, and any
   other names its place, or every realm. Plans and statuses keep what
   was named; the `show` of a target where the facts hold it and the
   search for an id need not. One loop in the verbs' tests runs every
   offer that reads, of every case of `place.txt`; a write offered again
   is sent by the MCP's conflict test.
3. **A request that takes no league** resolves over the distinct
   realms of its candidates, each once, what holds it summed.
4. **Targets narrow together.** The places that
   agree and hold every target the facts know replace the candidates;
   a target the facts do not know does not narrow. Targets each held,
   and in no one place together, are `refused` with where each is, only
   where what the request names does not settle a place: with a league
   named, a target not held there is `not_found`, saying where it is.
5. **No new kind, none renamed.** `several_places` is the kind
   wherever several fit, from every verb, and gains `places` (`realm`,
   `league`, `tabs`, `characters`, `covered`), `total` and `left_out`. A
   job sent by hand with nothing held to name its realm is
   `realm_needed`, the searches' word: it offers each realm its route
   takes, or, lacking a league too, says so in words. A read with
   nothing held is `refused`: it answers an empty Standard today, so
   it has no kind to keep. It says what fills the store and offers the
   plan of each place the policy covers (2), or the policy shown.
   `Several`, `placing` and `league_of` go as code; `realm_of` keeps
   its check that an address and a realm agree.
6. **A price target held nowhere is `not_found`.** With one place to
   look in, today's answer and ways on. With several or none it says
   that no place holds it, offers the search for its id, and where it
   has a row of its own the price status that lists the row, in each
   place the request could mean: a tab's row is listed by its own
   realm's states alone. A character with no league, in a realm that
   holds none, is `refused`: `league` names one to read it in. Letting
   `several_places` stand is no smaller: a named realm that holds
   nothing needs the same scope-free `not_found`.
7. **The way is `Way::Again` with the realm and the league to fill.**
   The CLI spells it from the parsed command, replacing or adding the
   two options at the level that takes them, and every other word
   stands. The MCP sets the two arguments. A page offers nothing.
8. **Ten places are listed and offered (C53)**; past them, one more
   offer is the policy shown with every league on disk (`acq policy
   show --expand`, the MCP's `sync_policy`): `Way::PolicyShow` gains
   `expand`. One maker, `Places`, bounds every such list, in the words,
   the fields and the offers, `not_found`'s and a refused write's
   included: the offers made one a place are had only with their `total`
   and `left_out`, and past ten with the offer that lists the rest.

## Find first

- `git grep -nE 'league_of|realm_of|held_places|Way::Again|Way::PolicyShow|several_places' -- crates`
- The passing tests whose meaning moves, not the failing alone:
  `git grep -nE '"price", *"(show|list)"|pricing::(show|list)|several_places|not_found' -- 'crates/*/tests' 'crates/*/unit'`

## Done when

- A table in the plan crate holds the pure function: named whole, in
  half and not at all, with and without a league to take, over none,
  one and several; a league held nowhere over one realm and several; a
  realm that holds nothing; targets disjoint, partly overlapping and
  unknown; two leagues of one realm for a request that takes none.
- `price list` with nothing named reads the only place held, and over
  several is refused `several_places`; the CLI and the MCP each send
  every offer as printed and it answers in the place it named, as the
  account and with the filters it carried.
- A test over eleven places finds ten listed and offered, `total` 11,
  `left_out` 1, and the offer that lists every one.
- An orphan price row over two places held is `not_found` with each
  place's price status offered, which lists the row.
- A character with no league is read in the league named, in the only
  one its realm holds, and over several is refused with each.
- The refusal's words have one golden, in the verbs' tests.
- C235 and C236 name what pins them. The gate is green.

## Not in scope

Every other verb, its flags and help (`place-473-doors`). `acq web`'s
pages (#582): nothing under `crates/acquisition-cli/src/web*` changes.
The protocol. A remembered league ("Not doing").

## Rules

`TEMPLATE.md`; `acq` by hand, the mock-session skill.

## Report

`TEMPLATE.md`.
