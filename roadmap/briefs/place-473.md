# place-473 — One rule for a realm or a league left unnamed

Issue #473, whole: its close closes it. Builder: Opus.

## Goal

No verb outside `search` reads a fixed pc or Standard. One resolver
answers for the CLI, the MCP and the desktop's flag: what is named,
else the only place held, else a refusal that lists what is held, each
place the same request again, runnable as printed. A player of one
challenge league gets it from a bare `acq tabs`.

## Inputs

- The rule: the owner's two words on #473. The design:
  `roadmap/briefs/place-design.md`, but for decisions 2 to 5.
- C46 (shared semantics in Rust), C58 (realm above league; pc only at
  the decode boundary), C61 (a character with no league), C143 (shared
  words name no flag), C11 (the failure document), C53 (ten listed,
  the rest counted), C156 (printed commands quoted), C153 (one golden
  a wording), C122 (pinned once, lowest), C116 (no ids in user text).
- #366's rule: an offer runs as printed; a way with a hole is words.
- Read: `pricing.rs` in the plan crate; `refusal.rs` and `leagues.rs`
  in the verbs; `parsed_level` in the CLI's `terminal.rs`;
  `Spoken` in the MCP's `told.rs`; `Family::accepts` in the protocol.
- CI: `TEMPLATE.md`'s commands and its rule for a red run.

## Rulings, recorded first, in `decisions/frontends.md`

Take the next free ids (`bothy.py list`); part 1's tests fill *Pinned:*.

- **C235 — A realm or league a request leaves unnamed is the only one held, else the request is refused with what is held.** It holds for every verb outside `search`, on every frontend but `acq web`'s pages, and the answer's document says the place it took. A place is a realm and a league together. What is named is read as named, held or not, and only what is unnamed is resolved, so a league held nowhere is read in the only realm held. The refusal lists each place held as the same request with that place filled in. Where none is held, a job sent by hand is refused with the realms it takes. *Why:* a fixed pc and Standard answered a player of another league with an empty stash, and a choice made among several is one the reader cannot see. *Pinned:* nothing yet.
- **C236 — A place is held where the request could be answered from.** A read's places are those the store's facts hold a live tab or character in. A refresh compiled from the sync policy has the places the policy names. A job sent by hand and a refresh by selection have both. A target the request names narrows them to the places the facts hold it in, if any. *Why:* an account that just logged in holds no facts and may have a policy that names its league. *Pinned:* nothing yet.

In "Not doing", the remembered-default line's last clause ("and an
answer that read the fixed default …") becomes "and a request that
names none is refused with each place held (C235, the unnamed place)".

## Decisions

1. **The resolver is `acquisition-plan/src/place.rs`.** `price show`
   and `price list` resolve inside that crate, and the CLI and the MCP
   both link it. A pure function takes what was named and the
   candidates, which two readers make, from `Store::leagues_held` over
   `Realm::ALL` and from the policy. The verbs give the frontends one
   call on `Account`.
2. **Only what is unnamed is resolved.** A league named alone: the one
   place that holds it; held nowhere, the only realm held, so
   `stashes --league <new>` works the day a league opens; several
   realms, or none, refused.
3. **A selection is placed as a job sent by hand is.** The design
   note's table gives it the policy alone; `plan_selection` reads none.
4. **A target narrows, by one rule in the resolver**: `price
   show|list`, `stash <id>`, `character <name>`, `refresh
   --tabs|--characters`. The places the facts hold it in replace the
   candidates; held nowhere, the wider ones stand, but a price target
   is then `not_found`, saying no realm or league holds it.
5. **A request on tabs has no candidate in a realm
   `Family::Stashes` does not take**: PoE2 characters never make a
   bare `tabs`, `stashes` or `stash` ambiguous.
6. **One refusal, kind `place_needed`**, its fields `places` (`realm`,
   `league`, `tabs`, `characters`, `named`), `total` and `left_out`.
   It replaces `several_places`, whose retirement the commit says:
   `Several`, `placing` and `league_of` go, and `realm_of` keeps only
   its check that an address and a realm agree. The searches'
   `realm_needed` stay: `all` is an answer there.
7. **The way is `Way::Again` with the realm and league to fill**, no
   new variant. The CLI spells it from the parsed command, replacing
   or adding the two options at the level that takes them; bare
   `acq price` repeats as `acq price status`. The MCP sets the two
   arguments. A page offers nothing for it.
8. **Nothing held.** A read offers the refresh plan of each place the
   policy names, or with none the policy shown. A refresh keeps
   today's no-policy refusal. A job that lacks only a realm offers each
   realm its route takes; one that lacks a league says so in words.
9. **The place is resolved before a daemon is reached**, so a refusal
   starts none.
10. **The document says the place, as `realm` and `league`.** `tabs`,
   `price` and the plan do, and `shop render` under `listing`. The
   CLI's four jobs and its applies do not: one flattening wrapper,
   like `Held`, adds the keys, and the terminal's stderr line reads
   them.

## Parts, one sitting, a commit each

1. The rulings alone; then the resolver, the refusal, the way and its
   spellers, and `price show|list` through it.
2. The CLI: flags without defaults, their help, `CLI-REFERENCE.md`,
   the README's "Standard unless you name a league" and its tour.
3. The MCP: `tabs`, `refresh_plan`, `price_status`, `shop_render`,
   `price_list`, `realm_param`; `MCP-REFERENCE.md`.
4. The desktop's `--realm`, no longer defaulted: `--league` alone
   resolves as a read.

## Find first

- The sites: `git grep -n 'Realm::DEFAULT\|DEFAULT_LEAGUE' -- crates | grep /src/ | grep -v /tests/`
- The flags: `git grep -n 'default_value = "pc"\|default_value = acquisition_plan' -- crates`
- The words: `git grep -n 'pc (default)\|defaults to "Standard"\|Standard when\|several_places' -- crates README.md`
- The tests: run each crate once its default goes; a failing one
  names its place or, where the default was its subject, asserts the
  new rule.

## Done when

- The first command's lines are only: `acq web`'s six in
  `web/mod.rs`; the re-export in the plan crate's `lib.rs`, which only
  they need; the constant, and `held_places`' doc and use (C61); and
  `Realm::from_params` (C58). NEXT.md's 3 waits for the pages to go
  (#582). The close states the count and each reason.
- The second command prints nothing, and `git grep several_places --
  crates README.md '*REFERENCE.md'` nothing.
- `seeded.rs` has a variation holding facts in Settlers alone, with a
  policy naming it alone; over it a bare `tabs`, `price status`,
  `shop render` and `refresh --plan` answer Settlers, on the CLI and
  the MCP.
- A table test in the plan crate holds the resolver: each source,
  named whole, in half and not at all, over none, one and several.
- The refusal's words have one golden, in the verbs' tests. On each
  surface a test sends every offer of a refusal as printed and none
  is `place_needed`; the CLI's includes bare `acq price`.
- `acq characters` on an account with no facts and no policy is
  refused, offers four realms and starts no daemon.
- No diff under `crates/acquisition-cli/src/web*`, in the protocol
  crate or in the daemon's `src`. The gate is green.

## Not in scope

`acq web`'s pages (#582). The daemon's `Standard` literals and
`submit_job` with no realm (the protocol's decode boundary).
`POLICY_EXAMPLE`, which names its place. A read over every league. A
remembered league ("Not doing"). Every other way on (#366).

## Rules

`TEMPLATE.md`; `acq` by hand, the mock-session skill.

## Report

`TEMPLATE.md`.
