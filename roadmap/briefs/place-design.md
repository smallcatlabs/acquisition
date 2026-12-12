# place-design — What is read when no realm or league is named

The design note #473 asks for. The rule is the owner's, on #473:
named, else the only one held, else a refusal that lists what is
held ("refuse and list"). This note says what "held" means, for a
read, a refresh, a job and a page, and where the one resolver sits.
It builds nothing. Its build waits on #366's first verb, whose
offers the refusal carries.

## The reframing

A realm and a league are one coordinate (C58, realm above league),
so the thing resolved is a **place**: a realm and a league together.
And "held" is not one set. It is **the places the request could be
answered from**, and each kind of request has one source for that:

| The request | Answers from | So its candidates are |
| --- | --- | --- |
| a read (`tabs`, `price status`, `shop render`, the pages) | the store's facts | the places with a live tab or a live character |
| a refresh (`--plan`, a selection, `--apply` with no file) | the sync policy | the places the policy names |
| a job sent by hand (`characters`, `character`, `stashes`, `stash`) | nothing stored | both sets together |

This answers the account that has just logged in. It holds no facts
and its policy names one league: a read finds nothing to read and
says so, and a refresh has exactly one place it could compile, and
compiles it. A refresh never needed the facts' places: a place the
policy does not name is refused as not covered today, whatever the
store holds (C36, the policy is the coverage).

`acq price show` already works this way for one target: it reads
where the facts hold the target, takes the only place, and refuses
several with one command a place (`several_places`). This rule is
that one, with the account where the target was.

## The rule, whole

1. **Fully named** (a realm and a league): read as named. No
   candidate is consulted, and a place nothing holds answers empty,
   as now.
2. **Otherwise** the candidates are narrowed by whatever was named
   (a realm alone, a league alone, or neither). **One left**: that
   place, and the answer says which it read, as the "leagues" line
   of `tabs` does now.
3. **Several left**: refused, listing each with what it holds (its
   tabs and characters, or "named by the policy"), each an offer of
   the same request with that place filled in. The list is bounded
   as every list is (C53, three output levels).
4. **None left**: refused in the same shape with an empty list, and
   words for what fills it. For a read, the refresh plan of each
   place the policy names is offered; with no policy, the sentence
   `Frontend::no_league_held` already says. For a refresh, the
   policy's own remedy. For a job sent by hand, the realms there
   are, as words: a value to choose is never a request with a blank
   (#366's rule for a hole).

A verb that takes a realm and no league (`characters`) resolves over
the realms of its candidates by the same four lines.

A character with no league is no place, and stays the other concept
it is (C61, a character with no league).

## What goes

- `Realm::DEFAULT` and `DEFAULT_LEAGUE` at every frontend site, the
  five `default_value = "pc"` flags and the five league ones, and
  `league_of` and `realm_of` in the pricing module, which the
  resolver replaces. What stays is the decode boundary (C58: an old
  row or a hand-sent job with no realm means pc) and the daemon's own
  literals, which need the protocol to require a league and are not
  this step's.
- The count: run
  `git grep -n 'Realm::DEFAULT\|DEFAULT_LEAGUE' -- crates | grep /src/ | grep -v /tests/ | wc -l`
  before and after; the build's brief states the target beside it.

## The pages

A page cannot refuse, and its form of "refuse and list" is the
chooser the desktop window already opens on: the places held, to
pick from.

- **The tabs, characters and plan pages** with no league in the
  address: the only place, else the chooser. They stop reading
  `Standard`.
- **The search form** stops selecting the league with the most
  tabs. A league is a term of a search, and a search with none
  spans every league of its realm (C96, place is terms). With one
  league held, "every league" and "the only league" are the same
  rows, so a fresh form selects "every league" always, and
  `fullest` goes with no successor.
- **The trade-site link** needs one league: the query's own, else
  the only one held, else words asking for one. No link is composed
  on a guess.
- **A fresh form's realm**: the only realm held, else the realm
  chooser, which is search's own `realm_needed` drawn as a page.

## One resolver

A pure function in the verbs crate, beside the account's (C46, one
semantics): what was named and a list of candidates in, a place or
the refusal out. Two readers make the list: the facts' places
(`Store::leagues_held` over the realms) and the policy's places.
Each verb says which list it answers from, which is the table above
and nothing more. The refusal is one kind on every surface, shaped
as search's `realm_needed` and pricing's `several_places` are; the
build decides whether those two fold into it, and takes the fold
only if it removes code.

## What this costs a player

- A player in one challenge league stops getting an empty Standard.
  That is the point.
- A player with Standard and a challenge league, which is most
  players in a league's first months, must name the league on every
  read and refresh, where a bare command read Standard. The refusal
  hands them the command for each. A remembered league stays
  declined (`decisions/frontends.md`, "Not doing") until someone
  reports what the naming cost.
- **A first contact gets longer.** `acq characters` on an account
  that holds nothing and has no policy is refused until a realm is
  named, where it fetched pc. This follows from the rule's third
  arm with nothing held. It is the one consequence here that the
  ruling's question did not put to the owner; the alternative is to
  keep pc for a job sent by hand when nothing at all is held, which
  keeps one silent default for the sake of the first command.

## For the build's brief

- The ruling's registry line, drafted with the brief, in
  `decisions/frontends.md`.
- The goldens and references that read a bare `tabs`, `price
  status`, `shop render` or `refresh` in a world with several
  leagues change, and each is read as what a user now reads.
- The seat table of what moved, and where a refusal made a task
  longer (`audits/whole-review-2026-11/NEXT.md`, step B1).
