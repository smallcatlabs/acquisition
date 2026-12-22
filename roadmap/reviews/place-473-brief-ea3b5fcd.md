`roadmap/briefs/place-473.md` at `ea3b5fcdd` — **A builder could not start as written.** The refusal contract and several resolution rules need settling first.

## Findings

1. **Decisions 6 and Done when — changes what gets built.** Retiring `several_places` contradicts C53’s additive JSON contract. `acquisition-plan/src/pricing.rs:261` emits that kind, and `acquisition-cli/tests/price_json.rs:2552,2693` consumes it. The proposed rulings do not authorize its removal. Keep the existing kind for that case and add the common fields, or obtain an explicit compatibility ruling before requiring its disappearance.

2. **Decisions 3, 4 and 8 — changes what gets built.** The first thing a builder must guess is how to combine multiple targets. `refresh --tabs A,B --characters C` can name targets held in different places, and `pricing.rs:634–638` accepts both `in` and `covered_by`. Union, intersection and first-target selection give different answers. Specify whether a place must hold every known target, what happens when none does, and how unknown targets participate. Pin disjoint and partially overlapping sets.

3. **Goal, Decision 10 and Done when — changes what gets built.** The brief requires a league where the request has none. `cli.rs:104–119` and `run.rs:208–232` show that `characters` and `character` take only a realm. Two leagues in one realm must still permit a bare `characters`, as the design note says. Define realm-only resolution as projection onto distinct realms, offer each realm once and require only `realm` in those jobs’ documents.

4. **Decision 4 and Done when — changes what gets built.** Keeping `held_places` unchanged silently preserves a Standard default that the goal excludes. `pricing.rs:340–355` assigns Standard to a league-less character and its equipment, and `price_json.rs:2660–2689` explicitly tests that result. C61 requires reporting a missing league as uncovered in refresh planning. It does not prescribe Standard for pricing. State whether pricing retains this exception and narrow the goal accordingly, or specify how a league-less target resolves without inventing a league.

5. **Decisions 2, 4 and 8 — changes what gets built.** The brief conflates an empty account with an empty result after narrowing. Given facts in `pc/Settlers` and `xbox/Standard`, `tabs --league New` has several realms and no matching place. Decision 2 refuses it, while Decision 8 leaves the builder to choose between unrelated policy plans and commands that replace the named league. Specify which candidates the refusal displays and whether an offer may change a named coordinate. Include the equivalent realm-only case.

6. **Decision 4 — changes what gets built.** The proposed `not_found` for a price target held nowhere loses the scope needed by the existing recovery path. `pricing.rs:433–459` and `refusal.rs:636` onward use a resolved realm and league to offer the status that displays an orphan price row, a search and tabs. An orphan with facts in two places has no such scope. Define the scope-free refusal and its runnable remedies, preserving access to the row and its revision.

7. **Decisions 6–8 and Done when — changes what gets built.** The brief never reconciles one offer per place with C53’s bound. Eleven held leagues exceed the default list, and `characters`, `stashes` and `stash` have no `--expand` for this purpose. `refusal.rs:502–524` already provides a way to inspect a policy beyond its bound. Specify how places and offers are bounded together and how a reader reaches omitted choices. Test eleven places.

8. **Decision 9 and Not in scope — changes what gets built.** Reviewed plan files need an explicit exemption from inference. `plan_cmd.rs:387–400,521–530` renders or applies the file’s own place, with apply flags asserting agreement. Resolving first can refuse a valid reviewed file when current facts or policy are ambiguous, contrary to the binding-plan rule C38. Limit resolution to fresh compilation and selection, and retain file validation unchanged.

9. **Done when — changes what gets built.** Every listed check can pass while a frontend reads the wrong source or prints unusable offers. The Settlers fixture makes policy and facts identical, and an offer rejected as `usage` still satisfies “none is `place_needed`.” Use differing facts and policy, require the expected resolved place on replay, and verify preservation of account, filters and budget. Add a desktop `--league` case with a sole non-pc match. Removing its clap default alone does not establish that it resolves correctly.

10. **Goal, Rulings and Not in scope — changes what gets built.** “Every verb outside `search`” includes existing operations with intentionally different scope. MCP `characters` explicitly lists every realm and league when omitted (`params.rs:93–97`), CLI `submit` documents raw defaults (`cli.rs:326–335`), and desktop startup without a league opens the chooser (`main.rs:51–53`). Restrict the ruling to requests requiring one place or one realm. Explicitly exclude existing unrestricted listings, both raw submission adapters and desktop startup without a league.

11. **Find first — wording.** The words command misses the README sentence it is meant to find, CLI `Defaults to Standard` and `else Standard` (`cli.rs:310,580`), and MCP `pc (the default)` and `else Standard` (`params.rs:85,383,422–424,459`). Replace it with a case-insensitive search for `Standard|pc.*default|default.*pc|several_places` over the named help sources, README and references, distinguishing examples and raw submission help. The sites and flags commands found the expected literal spellings, including the six web occurrences and desktop flag.

12. **Find first and Parts — wording.** Running tests after removing defaults does not find passing tests whose meaning changes, and the brief supplies no discovery command for the enumerated adapters or their callers. Add `git grep -nE 'realm_param|realm_of|league_of|held_places|Way::Again|plan_selection|connect_as' -- crates` and a corresponding search over tests for the affected verbs and refusal kinds. The existing pricing receipt tests demonstrate why searching only for failed tests is insufficient.

13. **Rulings, Parts and Done when — wording.** The proposed “Not doing” replacement says a request naming nothing is refused even when exactly one place is held. Also, “a commit each” conflicts with part 1’s instruction to commit the rulings separately. Qualify the refusal with the absence of a unique answer and identify the registry commit separately. Under C174, replace the unmeasured inventory of four jobs and the MCP adapter list with discovery commands. The six web occurrences already have a command.

## What I did not check

I did not build, run tests, invoke the gate or exercise offers, as requested. I did not independently verify the owner’s GitHub comments, issue labels or CI results because the review was confined to the named commit. I found no proposed bypass of the five network and credential invariants or forbidden crate dependency.

## What got in the way

**Brief.** The design note is incorporated with numbered exceptions, but those exceptions do not identify which parts of its resolution algorithm remain authoritative.

**Prompt.** The checkout was at a different commit, so I supplied `ea3b5fcdd` explicitly to the read-only Git searches to review the requested tree.
