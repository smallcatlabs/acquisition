# A look at place-473 before it lands

Read at `0e11622fe` (branch `place-473-answer`, worktree `.claude/worktrees/place`),
against its fork point `4e6e754d6`. Every `file:line` below is in that tree,
paths under `crates/` unless they start elsewhere. I read and ran `git`, `grep`
and `bothy`; I built nothing and ran no test, so every line count of a proposed
cut is an estimate from line ranges, not a trial.

## 1. Recommendation

**Land it after one small round that only cuts. Do not land it as it stands, and
do not reshape it.**

The resolver is right and has been since the first build: no review found a
fault in `find` (`acquisition-plan/src/place.rs:124`) after the first round.
What three reviews kept finding is in code the fix rounds added around it, and
the last round (the answer round, which nothing has read) has one more fault of
the same family that would enter the JSON contract if it landed:

- **A count now stands in eleven documents with no list beside it.** `total` and
  `left_out` are written by `PerPlace::counted` (`acquisition-plan/src/place.rs:300-314`)
  for whatever list the offers were made from, and the list itself is written
  somewhere else (`acquisition-plan/src/pricing.rs:256,261,265,270`). So a
  `not_found` for an orphan row says `"total": 3` and means "pricing states that
  list the row"; a refused write says `"kind": "conflict", "revision": 1,
  "total": 11`; an empty store says `"total": 1` and means "places the policy
  covers". None of the three carries `places`
  (`acquisition-verbs/tests/fixtures/place.txt:14-27`, `:531-535`, `:1260-1266`;
  eleven cases in all). One key, three meanings, and a number that does not say
  what it counts. JSON changes are additive, so this is cheap to fix today and a
  ruling to fix after it lands.

The round I recommend, in order of worth (section 4 has the counts):

1. **A list of places is written with its count and its offers by one call.**
   Fuse `Places::fields`, `Places::each` and `PerPlace::counted`
   (`place.rs:254-261`, `:274-283`, `:286-315`) into one method that writes
   `places`, `total` and `left_out` into the document and returns the offers. A
   refusal then carries at most one list, and neither "offers without a count"
   (the third review's finding 1) nor "a count without a list" (mine) can be
   written.
2. **A write resolves no place, so a refused write's read-back is the bare show
   again**, as on `main`, and as this branch still does after a write that
   *succeeds* (`acquisition-cli/src/price_cmd.rs:1239`) and in a receipt that
   could not count (`acquisition-verbs/src/receipt.rs:62-79`, whose doc says
   "the receipt never guesses a scope"). Where several places hold the target,
   the bare show is refused by the rule itself, with the list. That is the
   owner's "refuse and list" doing its job, one request later.
3. **An orphan row's pricing state is offered only where one place was looked
   in**, as on `main`. Where none was, the words say that any league's state
   lists the row (a league to choose is words, by #366's rule for a hole).
   `listing_rows` (`pricing.rs:549-564`) goes, with the places it makes up
   (`poe2 Settlers` for a realm that holds nothing, `place.txt:641-660`).
4. **No offer where there is no way on.** Drop the fallback at
   `acquisition-verbs/src/refusal.rs:689-691`, which offers "the sync policy,
   and every league on disk" to a request whose two targets are held apart
   (`place.txt:275-286`) and to an account with no policy (`place.txt:1-12`).
5. **Take back the guard for the last revision an i64 holds** (`e29f46588`;
   `pricing.rs:321-336` and ten call sites). The reviewer called it effectively
   unreachable, the commit says only a row changed by hand is ever there, and
   the store already refuses that write in the price's words
   (`pricing.rs:1117-1121`). Accept the case and say so.
6. **Reword the sentence in C235 that all of this was built to satisfy**
   (`decisions/frontends.md:33`; section 2 says why): from "an offer is made
   only where it would be answered" to "an offer names a place only where the
   refusal read that the request is held there, and says the place; an offer
   that names none is settled by this rule when it is sent; what no offer can
   fill is said in words."

After that round: rebase, gate, land. I would not order a fourth review of it.
Items 2, 3 and 5 return behaviour to what `main` has and reviews have read;
item 1 is the only new code, about twenty lines; and the second half of #473
gets its own reviews, which read this code again.

If the owner would rather land today as it stands: do item 1 first all the
same. It is the one that touches the contract.

## 2. The pattern

### What the reviews found, sorted

Eighteen findings in three reviews, three leftovers on #609, and three of mine.

| Root | Findings |
| --- | --- |
| **A. Places a refusal made up.** A refusal is the case where no place was settled, and each maker of a way on worked out for itself "the places this could mean". | Review 1: 2 (plans and statuses of other leagues). Review 2: 2 (a show offered for a character with no league, refused), 3 (the search drops the league; declined), 6 (the ruling's sentence against the code). Review 3: 4 (a retry at the last revision). #609: retries of the policy and saved searches at the last revision. |
| **B. One list, three makers.** A list of places becomes words in one function, fields in a second and offers in a third, in two crates. | Review 1: 3 (the list unbounded), 6 (the help promised one request a place). Review 3: 1 (ten read-backs, no count). #609: the refresh of an uncovered league has no count in its JSON. Mine: the count with no list, above. |
| **C. A rule over every case, held by a sample.** "Every offer answers" is a claim about every refusal in every state of a store; the test is a table of states written from memory. | Review 1: 4. Review 2: 4. Review 3: 3. Mine: three offers the table never had (below). |
| **D. A sentence pinned twice.** | Review 1: 7. Review 2: 5. Review 3: 5. The same finding three times. |
| **Model corners.** | Review 1: 1 (a character with no league, priced in Standard; a real fault, fixed at its root by `Store::leagues_read`, `acquisition-store/src/lib.rs:2553-2567`). Review 3: 2 (targets held apart, with a league named; the code was right and the brief was silent). |
| **One-offs.** | Review 1: 5 (`--league=-` read as stdin). #609: a price row that is not JSON at all (on `main` too). |
| **Not a fault.** | Review 2: 1 (`named` was never on `main`). |

### Why it did not converge

The orchestrator's guess was: the place is resolved in one function, and its
consequences are composed by hand at each site, an offer being a string built
per call site. Half of that holds.

What does not hold: an offer is already a value. `Way`
(`acquisition-verbs/src/refusal.rs:60`) is spelled once per surface, by a
`match` the compiler forces to be complete (`acquisition-cli/src/terminal.rs:381-560`,
`acquisition-mcp/src/told.rs:206-370`). No review found a fault in a spelling.

What holds, more exactly: **the sites do not forget the resolved place. They
have none.** A refusal is where resolving failed, so each of its ways on is made
from a *list* of places, and the step grew six makers of such lists where the
owner's rule needs two.

- Read from the store or the policy, so an offer over them answers by
  construction: the places that fit (`place.rs:185`), the places that hold a
  target (`pricing.rs:382`), the places the policy covers (`place.rs:208`,
  filtered at `:423-428`).
- Worked out: "each place whose pricing state would list this row"
  (`pricing.rs:549`, which runs the resolver a second time and, for a realm that
  holds nothing, pairs it with leagues held elsewhere, `:553-561`); the read-back
  of a write (`pricing.rs:994-1016`, a second constructor of `Missing`); the
  league named, set beside a realm that does not hold it (`pricing.rs:391`).
- And one read list that goes round the shared maker: a refresh's covered
  leagues (`refusal.rs:478`).

Every finding under root A is an offer made from a worked-out place. Every
finding under root B is one of these lists turned into words, fields and offers
by three different functions: the words in `place.rs:351-452` and
`pricing.rs:629-679` and `:295-318`, the fields in `pricing.rs:241-278`, the
offers in `refusal.rs:621-750`.

Then the rule grew to cover them. C235 is the owner's two words, "refuse and
list" and "refused without a realm". Its last sentence, "an offer is made only
where it would be answered", was written by the session in the second fix round
(`951961cea`), to turn two reviews' findings into one rule. It is a rule about
every offer of every refusal, which is #366's subject, not this step's. The next
commit applied it to price writes (`7205361a2`), which resolve no place and had
offered a bare show since before the step. That one commit made the product the
third review walked: five refusals of a write (`pricing.rs:914`, `:945`,
`:1024-1074`, `:1092-1115`) times five answers to "where is the target"
(`pricing.rs:295-318`). Four of the third review's five findings are in it.

The numbers say the same. Source lines, production code only: the build added
763 and took 244; the first fix round added 454 and took 350; the second 292 and
163; the answer round 165 and 69. Each round's net is positive, and each review
found its faults in the lines the round before it had just written. #609 says so
in its own words. A step like this converges on a round that subtracts.

### The rule is not held on the branch even now

One enumerating read of "a read-back offered for a price target" finds three
sites, under two rules:

- after a write that lands: the bare show (`acquisition-cli/src/price_cmd.rs:1239`,
  account only, `:282`);
- in a receipt that could not count: the bare show, on purpose
  (`acquisition-verbs/src/receipt.rs:62-79`);
- after a write that is refused: the show in each place, ten at most, counted
  (`pricing.rs:994`, `refusal.rs:621-642`).

And `price status` offers the refresh plan of its own league without reading the
policy (`acquisition-verbs/src/ways.rs:61-79`), which the planner refuses where
the policy does not cover it; #366 already lists that. None of these is in the
table the loop runs, because the loop runs the offers of the refusals someone
thought to write down (`acquisition-verbs/tests/documents.rs:3598-3734`). So a
fourth review, told to hold "every offer answers", would find these.

## 3. Every site, as the branch stands

"Shared" means: goes through `Places` (`place.rs:224`) for its bound and count,
or through the one speller of a surface.

### The planner (`acquisition-plan/src`)

| Site | Makes | From | Shared? |
| --- | --- | --- | --- |
| `place.rs:124` `find` | the place, several, or nothing | what is held, each target's places | The resolver. One caller in production, `pricing.rs:492`; a second inside `listing_rows`, `pricing.rs:550`. |
| `place.rs:185` `of_facts` | the places the facts hold | `Store::leagues_held` over every realm | read |
| `place.rs:208` `of_policy`, filtered `:423-428` | the places the policy covers that agree with what is named | the policy | read; its own filter |
| `place.rs:351` `several` | a refusal's words, and its places | `find`'s several | words by hand: three arms `:361-373`, three `:374-378` |
| `place.rs:390` `apart` | a refusal's words; no list | each target's places | words by hand |
| `place.rs:409` `nothing` | a refusal's words, and the plans to offer | what is held, the policy | words by hand |
| `place.rs:264` `said`, `:274` `fields`, `:254` `each` with `:300` `counted` | a list as words, as fields, as offers | any `Places` | The shared maker, as three calls made from two crates |
| `pricing.rs:382` `held_places` | where the facts hold a target | `Store::places_of`, `leagues_read` | read; one arm worked out (`:391`) |
| `pricing.rs:461-526` `placed` | which of four refusals a `Found` becomes | | By hand, and the price verbs' own: the next verb to resolve writes it again |
| `pricing.rs:530` `whereabouts` | the two lists joined for their counts | | |
| `pricing.rs:549` `listing_rows` | the places whose pricing state lists an orphan row | worked out | no |
| `pricing.rs:597-692` `not_on_record` | `not_found`'s words: six arms `:629-643`, four `:644-658`, five `:659-679`; and `Missing` | | words by hand |
| `pricing.rs:994` `Asked::read_back` | a write's read-back, a second `Missing` | `whereabouts`, `listing_rows` | no |
| `pricing.rs:295` `ReadBack::says` | the read-back's words, five arms | | words by hand |
| `pricing.rs:914`, `:945`, `:1024`, `:1078` | five sentences of a refused write, each with the read-back's words and the last-revision words | | words by hand |
| `pricing.rs:241-278` `Refused::fields` | `places`, `total`, `left_out`, for four kinds | | calls `Places::fields` |

### The verbs (`acquisition-verbs/src`)

| Site | Makes | From | Shared? |
| --- | --- | --- | --- |
| `refusal.rs:660-692` `placing` | the same request in each place; the plan of each covered place; a fallback | `PlaceNeeded` | `each` and `counted`, twice into the same keys |
| `refusal.rs:630-642` `shows` | the show in each place that holds the target | `Missing.elsewhere` | yes |
| `refusal.rs:703-750` `finding` | those shows; a pricing state per place (`:710-722`); a search; the tabs | `Missing` | the lists yes; the search and the tabs are single |
| `refusal.rs:621-626` `showing` | a write's read-back | `Missing` | through the two above |
| `refusal.rs:646-654` `every_league` | what follows the tenth place | | one maker |
| `refusal.rs:466-539` `fault_ways` | the plan of each league a policy covers; the policy past ten | `Fault::NotCovered` | **No.** Its own `bounded` (`:478`), its own continuation (`:519-539`), no count in the JSON. #609's first leftover. |
| `ways.rs:61-79` `price_status` | the refresh plan of the status's league | the report's header | single; the policy is not read |
| `receipt.rs:62-79` | the bare show | no place | placeless on purpose |
| `saved.rs:1108-1170`; `acquisition-search/src/corpus.rs:3135` | `realm_needed`: the request in each realm | the realms held | their own makers, from before the step; not folded |
| `frontend.rs:509` `no_league_held` | the words for an empty store | | A second sentence for the same nothing as `place.rs:437`; the desktop reads this one |

### The surfaces

| Site | Makes | Shared? |
| --- | --- | --- |
| `acquisition-cli/src/terminal.rs:381-407` | the same request again: `--realm=` and `--league=` added only where the line gave none (`:393-397`) | one speller |
| `terminal.rs:418-484` | the tabs, a plan, a show, a pricing state, as commands | one speller, complete by the compiler |
| `acquisition-cli/src/price_cmd.rs:267` `scope_flags` | the scope of every `acq price` read the text prints | a string by hand, from the answer's own header (#366) |
| `price_cmd.rs:1239` | a write receipt's next step: the bare show | a string by hand (#366) |
| `plan_cmd.rs:245`, `:725`, `:1027`; `shop_cmd.rs:270`; `store_cmd.rs:378` | printed lines for the place the command read | through `way_words`; the place is still the default (the second half) |
| `cli.rs:107`, `:117`, `:169`, `:172`, `:203`, `:207`, `:222`, `:226`, `:537`, `:758`; `run.rs` (7 sites); `plan_cmd.rs` (2) | the defaults | the second half |
| `acquisition-cli/src/web/mod.rs` (6 sites) | the defaults | left alone, by the owner's word |
| `acquisition-mcp/src/told.rs:206-234` | the same request again: `realm` and `league` set in the arguments as sent | one speller. It overwrites where the CLI fills only what is absent; the same today, since `find` lists only places that agree with what is named. |
| `told.rs:244-296` | the tabs, a plan, a show, a pricing state, as tool calls | one speller, complete by the compiler |
| `acquisition-mcp/src/server.rs` (6 sites), `params.rs` (1) | the defaults | the second half |
| `acquisition-desktop/src/main.rs:115` | `--realm` defaults to pc beside `--league` | the second half. The window sends no offer: it has no `refusal::Surface`. |

### Do the tests enumerate these from the code?

- **The ways, yes.** A new `Way` fails to compile until the CLI, the MCP and the
  tests' surface spell it, and the loop refuses a way it does not know
  (`acquisition-verbs/tests/documents.rs:3969`).
- **The resolver, as a table of the pure function**: 27 hand-written rows
  (`acquisition-plan/unit/tests/place.rs:38-`). Good enough; no review faulted it.
- **The refusals and their states, no.** `place.txt`'s 45 cases are 45 lines
  someone typed (`documents.rs:3605-3734`). The loop under them is sound: it
  sends each offer that reads and checks each count
  (`documents.rs:3747-3796`, `:3869-3975`). But nothing forces a new arm of
  words, a new list or a new state into the table, and `counted` knows the
  per-place ways by a list of its own (`documents.rs:3776-3784`). Each review
  found a state the table did not have.
- The sweep #609 describes (13,560 reads over six stages, every offer sent) is
  the enumerating test, and it is not committed.

## 4. A framing that removes cases

**Only the resolver lists places. A way on names a place it has read, or none.**

In full: a refusal's offers come in two kinds. One names a whole place that the
refusing code read from the store or the policy (a place that fits, a place that
holds the target, a place the policy covers), and so answers there. The other
names no place and is settled by the same resolver when it is sent: it answers
where one place holds its target, and is refused with the list where several do.
No offer names a place that was worked out. What neither kind can fill, the
words ask for.

This is not a new type. It is the rule the code followed before the second fix
round and still follows in a receipt (`receipt.rs:62-79`), with one small
structural change (item 1) so a list cannot be half-written. It is also a rule
an offer can keep. "Would be answered" is true only of the facts at the moment
of the refusal: a daemon can land a refresh between a refusal and the request it
offered. An offer that names a place it read is the strongest claim a refusal
can make, and a bare offer that the rule settles is the honest form of the rest.

Is there a type that makes the class unrepresentable? For root B, yes: item 1.
For root A, no type can say "this request will be answered"; the framing avoids
the claim by not making offers that need it. For root C, the remaining class is
small enough to read: after the cut, three makers build an offer over places
(`placing`'s two and `shows`), all through one call.

### What each part deletes and costs

Source counts are production lines; golden counts are lines of
`acquisition-verbs/tests/fixtures/place.txt` (1,685 today).

| Part | Deletes | Costs |
| --- | --- | --- |
| **1. One call writes a list, its count and its offers** | `PerPlace` and its `counted` (`place.rs:286-315`), `Places::fields` and `each` as separate doors (`:254-261`, `:274-283`), four calls in `Refused::fields` (`pricing.rs:256,261,265,270`); about 30 lines net. `PlaceNeeded`'s two lists (`place.rs:321-329`) become one list and a word for what each place is offered. The test's `counted` (`documents.rs:3772-3796`) holds less by hand. `total` and `left_out` leave every document that has no `places`. | About 20 new lines. An empty store's refusal gains `places`, the covered ones, beside its count. |
| **2. A refused write's read-back is the bare show** | `ReadBack` (`pricing.rs:287-319`), `Asked::read_back` and `Asked.facts` (`:986-1016`), the conflict's and the blind write's `places` (`:255-257`, `:269-271`), `showing`'s branch (`refusal.rs:621-626`); about 100 lines. Five sentences become one ("its show reads it"). Twelve golden cases (`place.txt:1063-1685`, 623 lines) become three or four, about 530 lines fewer. The helpers that plant rows by SQL (`documents.rs:3798-3846`) mostly go. The arm for a clear whose facts cannot be read goes: a write no longer reads the facts for its refusal. | Where a target is held in two places, or in none, the read-back is one request more: the bare show is refused with the list. A target in two places is a tab or an item the store still holds in an ended league beside Standard. Two CLI goldens (`a_write_walk_refused`, `an_unreadable_row_refused_blind`) and the MCP's conflict test go back to the bare show. `Shown`, eight lines, comes back. |
| **3. An orphan's pricing state only where a place was looked in** | `listing_rows` (`pricing.rs:544-564`), `Missing.listed_in` (`:160-162`), the per-place states in `finding` (`refusal.rs:709-722`); about 40 lines. Twenty offers and their count in six golden cases, about 115 lines. The made-up places go. | With several places held and none named, `price show` of an id that is gone names the row's revision and says in words that any league's pricing state lists it. An agent that clears orphans gets them from `price status`, which is already in one place. |
| **4. No fallback offer** | `refusal.rs:689-691`; one offer in five golden cases, about 30 lines. | An account with no policy is told in words and offered nothing. `place.rs:440` already says the sync policy says which leagues a refresh fetches. |
| **5. No guard for the last revision** | `takes_another` and `onward` (`pricing.rs:321-336`) and ten uses; about 36 lines, and 53 of tests. Five sentences lose a branch. | A row someone set to the last revision by hand is offered a retry, which the store refuses in the price's own words (`pricing.rs:1117-1121`). |
| **6. C235's sentence** | The claim behind review 2's finding 2, review 3's findings 1, 3 and 4, and two of #609's leftovers. | It is a ruling's sentence, so the owner should see the new one. |

Together, roughly: 190 of the step's 850 net source lines, 700 of the golden's
1,685, about 120 of tests. One sitting for a builder; mostly deletions and a
golden read line by line.

### The two cases asked about

**A character with no league.** Real in the model, never seen. The store keeps
such a row (C61) and every league's pricing report of its realm carries it
(`acquisition-store/src/snapshot.rs:935`), so "held in each league its realm
holds" is the consistent reading and the fix was right. But ground truth N42
(`docs/design/network-ground-truth.md:828-842`) records that every character
entry carried `league`, ended leagues included. The case took two findings and
about 25 lines that stay after the cut (`pricing.rs:479-491`, `place.rs:237-239`,
`pricing.rs:635-638`, `:653`). I would keep it as built: it is true, it is
tested, and its last odd arm (in `ReadBack`) goes with item 2. It could be made
smaller by treating such a character, in a realm that holds no league, as held
nowhere; the words would then be less true in a state nobody has seen. Not worth
a round.

**Targets held apart.** An artifact for the price verbs, real for the second
half. `price list --in A --covered-by B` with A and B in different leagues is a
question with no rows in any place. But `refresh --tabs A,B` over two leagues is
a real request that one plan cannot serve. `apart` is fifteen lines
(`place.rs:390-404`) and its brief now says a league named comes first. Keep it,
without the fallback offer (item 4).

### What I would leave alone

- `find` and its table.
- The shows of a target where the facts hold it (`refusal.rs:630-642`). They
  were on `main`, they name places that were read, and item 1 gives them their
  count.
- `Way::Again` with a realm and a league, and both spellers.
- `realm_needed` in the search and in saved searches. The design note said to
  fold them only if it removes code. It would not.

## 5. Leftovers, weighed

| Case | Who meets it | Verdict |
| --- | --- | --- |
| A refresh of a league the policy does not cover: ten in the words, no count in the JSON (`refusal.rs:478`) | an account whose policy covers more than ten leagues | The second half's, as #609 says. With item 1 it is one call: give `Fault::NotCovered` a `Places`. |
| A price row that is not JSON at all | a store edited by hand | Accept. On `main` today. |
| Retries of the policy and of saved searches at the last revision | a store edited by hand | Accept, and with item 5 the price retry joins them, so the three writes behave alike. |
| A character with no league | nobody yet (N42) | Accept as built. |
| A bare show refused with a list after a write (items 2 and 3) | an account whose store holds a thing in an ended league and in Standard | Accept: one request more, and the refusal it meets is the best-tested path in the step. |
| The sweep is not committed | the next builder | Commit it in the cut round if it is cheap to run in the gate, and then cut `place.txt` to one case a sentence. If it is slow, leave the loop as it is. |
| Two sentences for an empty store (`place.rs:437`, `acquisition-verbs/src/frontend.rs:509`) | the second half's desktop part | Note it in that brief. |

## 6. What the next two steps need

**The second half of #473 (`place-473-doors`).**

- One call that returns the place or the refusal. Today `find` returns a `Found`
  and `pricing::placed` (`pricing.rs:461-526`, 65 lines) turns it into one of
  four refusals. Seven more verbs must not each write that. The brief's decision
  1 asks for the call; say that it is `placed`'s dispatch moved into `place.rs`,
  with "a target not held where named" left to the verb.
- One sentence in its brief: no verb makes a list of places of its own; a
  refusal for a place is the resolver's; any other offer names the place its
  answer read, or none.
- `Fault::NotCovered` through the one maker.
- Its done-when says "each offer of a refusal, sent as printed, answers with the
  place it named". With item 6 that reads: each offer that names a place answers
  there.

**#366 (every other next step as an offer).** It takes from this step:

- `Way::Again` with a realm and a league, the CLI's `ParsedLine`
  (`terminal.rs:267`) and the MCP's arguments as sent: the precedent for
  "this request with X" that its `--expand` and `--limit` need.
- `Way::PolicyShow { expand }`, the first `expand` on a way.
- One maker for any list it bounds.
- **A rule about offers it can keep.** This is the one that would strand it.
  #366 turns about sixty hand-spelled lines into offers. Under C235's sentence
  as it stands, each must be shown to answer in every state of a store, and the
  only test of that is a price table. Some of those lines name no place today
  (the bare show at `price_cmd.rs:1239`, a bare `acq price status` at
  `:1229-1232`): under item 6 each becomes a way with no place, as it is; under
  today's sentence each becomes a list per place with its count. The sentence about offers also
  belongs with #366's rule, not in C235. Moving it is that step's call.

## 7. For the owner

1. **The cut round before landing, or land as it stands.** I recommend the cut.
   If not, item 1 alone.
2. **C235's last sentence** (item 6). The session wrote it and may reword it;
   it is his ruling's text, so he should see it.
3. **Something he will meet on his first bare `acq price list`, and no review
   could.** A place is held where a tab *or a character* is live
   (`acquisition-store/src/lib.rs:1247-1254`), and N42 records characters still
   listed under ended leagues (Ancestors, Phrecia 2.0, an event, Runes of
   Aldur). An account whose store holds the character list therefore holds one
   place for each such league, and "the only place held" will seldom apply to a
   long-lived account: the bare read is refused with the list. That is the rule
   as ruled, and the list says what each place holds (`place.rs:72-88`), so it
   reads well. Two things follow that he may want to rule on after sitting at
   it: the list is in alphabetical order (`lib.rs:1254`) and cut at ten, so past
   ten the leagues left out are the last in the alphabet (Standard among them),
   where ordering by what each holds would keep the useful ones; and whether a
   place with one character and no tab should count for a price read at all. I
   would change neither before he has run it.
4. **No fourth review** of the cut round, on the grounds in section 1. That is
   past C176's count, so it is his word either way.

## What I did not do

I ran no build, test or gate. I did not read the uncommitted sweep. I ran one
`git fetch origin main` in the worktree, which changes no file; it left no ref I
used, and the comparison with `main` is `git diff 4e6e754d6..main` over the
files this branch touches (four of them, seven lines, so the rebase is light).
