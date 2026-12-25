//! The request and the answer (C100, C96, C98): a query bound to a scope
//! and a view in, one answer shape out — the canonical query, the scope,
//! the total, the rows and how to go on, then the terms block and the
//! basis, in that order on both surfaces (C115).
//!
//! The shapes are shown once, in *The worked example* below; the
//! invariants cited by number are the crate's doc's. This is the crate's
//! boundary: tests pin a
//! request in and an answer out, as JSON, and a frontend's text is a
//! function of that JSON (C53).
//!
//! # The worked example
//!
//! Seven pc items: rare rings r1 (life 95, res 65), r2 (20 implicit + 75
//! explicit, 60), r3 (100, 55), r6 (readable 95, implicit array unread, res
//! subtotal 65 incomplete), r7 (no life line, 65); r4 a *magic* ring (95,
//! 70); r5 rare, life 95, res 65, its base missing from the class table.
//! Two fetched locations, one never fetched. Every count below is worked by
//! hand from those facts.
//!
//! **The request** (shape, not the Rust layout; a request sends `text` *or*
//! `tree`, an answer returns both):
//!
//! ```json
//! { "scope":  { "account": "A", "realm": "pc", "membership": "live" },
//!   "query":  { "tree": { "all": [
//!       { "field": "league", "op": "=", "value": "Standard" },
//!       { "field": "class",  "op": "=", "value": "Rings" },
//!       { "field": "rarity", "op": "=", "value": "rare" },
//!       { "exists": "lines", "where": { "all": [
//!           { "attr": "template", "op": "=",  "value": "# to maximum Life" },
//!           { "attr": "arg1",     "op": ">=", "value": 90 } ] } },
//!       { "value": { "pseudo": "total_res" }, "op": ">=", "number": 60 } ] } },
//!   "view":   { "rows": { "limit": 20 } } }
//! ```
//!
//! **The answer**: its query, printed back, is `league=Standard
//! class=Rings rarity=rare line("# to maximum Life" arg1>=90)
//! pseudo.total_res>=60`; one match, r1, and two undecided, r5 and r6.
//! Each term is counted alone over the seven:
//!
//! ```text
//! 0  league=Standard                      7 matched
//! 1  class=Rings                          6 matched · 1 undecided
//! 2  rarity=rare                          6 matched · 1 failed
//! 3  line("# to maximum Life" arg1>=90)   5 matched · 1 failed · 1 lacked · 1 reaches 90 only together
//! 4  pseudo.total_res>=60                 5 matched · 1 failed · 1 undecided
//! ```
//!
//! Term 3's failed route is `line("# to maximum Life") -line("# to maximum
//! Life" arg1>=90)`, over the scope. What a terminal prints of an answer is
//! held by the CLI's goldens (`acquisition-cli/tests/goldens/search_json/`,
//! `answer_with_routes.txt` among them).
//!
//! The two undecided items say why and what might help: r5 — *class: base
//! not in the class table; a refresh will not help, a reference update
//! may*; r6 — *pseudo.total_res: implicit lines unread; a refresh may
//! help*. These are hints, never guarantees.
//!
//! **The same route under `--json`** — directly resubmittable, carrying its
//! count and its denominator; the basis it was counted at is the answer's,
//! stated once (B3). Run where its count has moved it reports
//! both counts, and a caller who sends the answer's `basis` beside it as
//! `counted_at` is told wherever the basis has moved:
//!
//! ```json
//! { "count": 1, "denominator": "scope",
//!   "request": { "scope": { "account": "A", "realm": "pc", "membership": "live" },
//!                "query": { "text": "line(\"# to maximum Life\") -line(\"# to maximum Life\" arg1>=90)" },
//!                "view":  { "rows": {} } } }
//! ```
//!
//! It returns r2. Appending it to the original query instead would return
//! nothing, which is why a route is a request and never a fragment. A
//! bucket of a count view routes *under the query*: counting every item by
//! class gives `ring 6 · undecided 1`, and the undecided bucket's request
//! has the query `undecided(class)` and returns r5, which no root-undecided
//! list would ever contain; a `none` bucket routes by `-has:<key>` (C105).
//! A crossed cell's route carries both keys. Paths (`0`…`4`, `3.1`) belong
//! to this exact returned query; after an edit, use the next answer's.
//!
//! # Rulings held here
//!
//! - **C113** (a site URL is a request): a bare id or the query JSON
//!   fills no scope; `--realm` beside a URL is a conflict; a sort, which
//!   only the JSON envelope carries, is reported, never applied.
//!
//! # As built
//!
//! - **A site search is a query's third spelling** (C113): `query.trade`
//!   holds it — a URL, an id or the query JSON as a string, or the JSON
//!   as an object — and every read translates it again
//!   ([`trade::translate`]), so the report an answer holds is this
//!   build's and no caller's. The query is the translation's text, bound;
//!   a text or a tree sent beside it, as a printed request and a
//!   continuation send one, must be that text, and one that is not —
//!   edited, or translated by another build's tables — is refused with
//!   the translation as its reading, never run under the site's label
//!   (the owner's choice, over the report carried as a label: "Site
//!   search, re-translated"). The answer's query carries the report,
//!   `trade`: the source, the fidelity, the remainder, every clause, and
//!   the versions of the catalogue and the stat table. They are the
//!   report's, not the basis's, which is the corpus's: a route's
//!   `counted_at` would otherwise move with no corpus moving, and the
//!   build the basis names digests both tables (`build.rs`). The URL's
//!   realm is the scope, and is in no term of the text, so a site search
//!   is read in a realm or not at all: [`QueryInput::read`] takes the
//!   realm its caller asks in — a request's scope, the realm of the item
//!   `show` holds — and refuses a URL that names another; a scope beside
//!   a URL is the resolved form an answer prints. It is the one reader of
//!   a site search, so none decodes one for itself and leaves the realm
//!   behind (a reader that read the query alone showed a pc item matching
//!   an xbox URL). A continuation and the start offered across a changed
//!   basis carry the site search; a route, an offer to explain and a
//!   forced query are queries of their own and carry none. A command made
//!   of a request that carries one is `--trade` and that search (the
//!   CLI's `printed.rs`), with no `--realm` where its URL names one.
//!
//! - **A scope may name places** (C204): `scope.places`, each a place's
//!   coordinate as a row's `place` spells its location ([`ScopePlace`]),
//!   its realm under all realms. Such an answer reads the items lying in
//!   those places alone — a range of the corpus each, a tab's pages
//!   beside it (`corpus.rs`, "The order") — and every count it holds, the
//!   scope block's, each term's, the total, the undecided, a count view's,
//!   an explanation's and a zero answer's suggestions, is of them alone.
//!   A place covers the items that lie in it and in its pages: within
//!   each realm the rows are those of the query with the places' terms,
//!   or-ed, before it (`counts::place_terms`), but for the one item those
//!   terms select and no range holds, an item whose own id is a place's
//!   id lying elsewhere, which an `id:` term selects and no GGG id space
//!   makes. The resolved scope
//!   is every route's, `next`'s and offer's, so nothing it hands on
//!   widens it; a count of one realm's under all realms keeps that
//!   realm's places. A place the store holds nothing at is listed as
//!   `scope.places_not_held` and refuses nothing.
//! - **The request** — `{account, realm | all, membership, places}`, the query, a
//!   view, and a basis when it continues (C98, C100; a route carries none, B3). A
//!   request naming another account than the one selected is refused at
//!   the door, by the account index, before the search is asked (the
//!   verbs' `Account::names`, #479). A door names one it admits by the
//!   words that pick the account alone there, or by none (the window, which
//!   knows its account by its id), and the answer keeps them as
//!   `scope.account.selector`, every route, `next` and offer repeating
//!   them, else the id; rebinding is deliberate and shown. A
//!   request always carries its realm resolved: at a terminal an omitted
//!   `--realm` over a store holding one realm resolves to it and the answer
//!   prints it; over a store holding more than one it is C96's error.
//! - **Every term is counted over the whole scope** — matched, failed,
//!   lacked, undecided — before composition and before the limit, with no
//!   short circuit (C93). A count that is not zero carries its **route**:
//!   the request that returns exactly its members, with its
//!   denominator, the scope (invariant 4); the basis it was counted at
//!   is the answer's, stated once (B3, `search/LEDGER.md`). A route is
//!   a request and never a fragment: a term's failed members are asked of
//!   the scope, not appended to the query that counted them.
//! - **The routes of a term**: matched is the term; undecided is
//!   `undecided(term)`; lacked is `-has:<field>`, or `-line(<selector>)`;
//!   failed is `has:<field> -term` — `-term` alone for `class`, which
//!   never lacks (`class.rs`) — or `line(<selector>) -term` — with
//!   `or undecided(line(<selector>))` where the selector asks a flag, which
//!   an occurrence with unread flags leaves open; a `linked( … )` lacks
//!   with `-has:links`, an item with no link group, and fails with
//!   `has:links -term` (`sockets.rs`); a sum of several values (C215)
//!   lacks with `-(has:a or has:b …)`, `has:` of each term and of a sum
//!   inside it each of its own, and fails with `(has:a or has:b …) -term`,
//!   and a line's sum among its terms, which nothing sums to zero, leaves
//!   it never lacked; a term that cannot lack fails by `-term`. The
//!   together count's is the failed route and the selector's sum against
//!   the bound.
//! - **The routes an answer carries** (C115): unasked, the ones a next
//!   step hangs on — what is undecided, at the root and of each term;
//!   what holds only together; what each term matched where nothing
//!   matched; what a count could not place, a key's `none` and
//!   `undecided` and a crossed cell holding either; an explained node's
//!   forced counts; what an ambiguous trade clause's other reading adds
//!   and drops, the translation's own undecided (C119) — and the requests
//!   that are no count's: a value list's
//!   rest, an id that left, a zero answer's offers, the rows' `next`.
//!   Every other count keeps its number and drops its request; the view's
//!   `routes` asks for every one, a terminal's `--routes`, and a
//!   continuation and the corpus offer keep it. A count with no request
//!   is still a count of the members its route would return: with every
//!   request in it the answer weighed 31 KB by default, over an agent
//!   harness's cut, and the terminal already printed these alone.
//! - **What is at stake in an ambiguous clause** (C119): where the clause
//!   carries its other reading (`translate.rs`, which says where one
//!   applies), the query with the conjunct the reading stands in for
//!   replaced by it is asked of every item by the one evaluator, and the
//!   clause's `other` counts the items it matches that the query as run
//!   fails — `adds` — and those the query matches that it fails —
//!   `drops`. Each count's route is the query with that conjunct replaced
//!   by what tells the two apart: the reading and not the conjunct, or
//!   the conjunct and not the reading, the shared part said once where
//!   the reading writes the conjunct inside it (`{term} or …` adds alone,
//!   `{term} -…` drops alone); it returns exactly the members counted, an
//!   item undecided either way in neither. A count of none is a number
//!   with no route, and a clause with no reading has no `other` (C93).
//!   Only where the site's search is the query run: under the corpus
//!   context it is set aside, and nothing is staked.
//! - **The report's clauses** (C100): an exact clause with a term of its
//!   own carries `at`, `status`, `term` and `path` alone, the text
//!   stating the rest; every other — not exact, or with no term of its
//!   own, a weighted sum's filter or a group, or one that matches nothing
//!   (`query.inverted`), whose term never says why — keeps the site's filter,
//!   its catalogue rows and what they say ([`ClauseOut`]).
//! - **A `:` or `~` selector is printed as authored with what it resolved
//!   to beside it** (invariant 2): the values its matched items carry,
//!   or — for a line's group, a `sum`'s too — the templates its selector
//!   picks over the scope, whatever its comparisons then make of them; the
//!   ten most carried listed and the rest counted. A quoted template
//!   resolves to itself and lists nothing, unless it found two spellings
//!   of one line, which any-case `=` can, and then both are listed — the
//!   spelling of the row, where it named a mod by a row (C90). The
//!   route to the rest is a count: the term alone over the scope — never
//!   the query, whose other terms would drop values the selector resolved
//!   to — counted by the field, or the vocabulary narrowed by the group's
//!   one template test (`counts.rs`); a `tab` selector has none, since a
//!   tab is counted by the tab and it resolved to names.
//! - **What a row shows of one term is bounded** and says how many it left
//!   out; the item whole is `show <id>` (invariant 5). Of lines and
//!   strings, six, a sum's value beside them. Of why an item is undecided,
//!   six of the item's unread parts in the item's order, each with every
//!   term that rests on it — so a block may hold more entries than six,
//!   and what it leaves out is counted in parts, never in entries
//!   (`eval::why`).
//! - **The undecided block is by reason, never by item** (C93's contract
//!   detail, V8, taken here): an answer shows its undecided items as one
//!   line per distinct reason — by what was unread, the kind a count
//!   tallies (C105) — each with one example item, the first met in the
//!   corpus's order, then the one route to them all; after the rows,
//!   before the routes; the first ten listed and the rest counted
//!   (invariant 5). No item list and no count per reason: no term selects
//!   a reason, so such a count would have no route. The JSON has the same
//!   shape. A per-reason count and its selector wait for someone missing
//!   the number. An item list of ten, each with every term's reason,
//!   printed one reason eighteen times under eighteen `class:` terms.
//! - **Rows** are the matching items in the corpus's order, as they lie
//!   in their place ([`PLACE_ORDER_WORDS`]; `corpus.rs`, "The order"), or
//!   by the sort scalar with items that have none last either way, ties
//!   in the corpus's order, or by an order word ([`ORDER_WORDS`]: the
//!   name, the base, the price, the place, when it was fetched), which is
//!   no value and joins none; past the limit they are counted, and the way
//!   on is the answer's `next`. No order comes from the query: where no
//!   sort is named the rows stand as they lie, and `sort: none`
//!   ([`PLACE_ORDER`]) names that order too. A counts
//!   view shows none: the matches are handed to `counts.rs` instead, with
//!   the one maker of a route (`Router`, private), so a bucket's route is
//!   made as a term's is.
//! - **A row carries values**: those the view names, or with none named
//!   the default list, those the query compares (`values.rs`) with
//!   [`STACK`] after them where a match carries a stack; at most
//!   [`VALUES`] with a value's sort among them, the sort joining them at their
//!   end where they lack it (a full list of the query's gives it its last
//!   place, the value displaced counted; a full list named, which a named
//!   sort would push past the bound, is refused); each in the shape a
//!   sort's number had, said once, so a row's sort is the entry
//!   `view.rows.sort` names. A continuation names what its request named
//!   — a sort, `none`, values — and names the default list by the query
//!   it carries (C100): it is a function of the canonical query, the
//!   build and the matches, which its basis fixes (C98), so it fills the
//!   list again the same and every page says it as the default.
//! - **A row is compact unless its view names fields** (C100: the caller
//!   may name fields): `icon`, the URL of the item's art, and `item`, the
//!   item as `show` gives it — five keys flat after the row's own,
//!   `item`, `class`, `category`, `price` and `lines`, made from the held
//!   item by `show`'s one maker (`show::ShownItem::of`), so no second
//!   maker of any of them stands here. A row's `place` stays its own: the
//!   corpus names what a socketed item sits in, `show` gives its id.
//!   Under `item` an answer holds at most
//!   `acquisition_store::bound::ITEM_ROWS` rows whatever its `limit`
//!   names, the limit applied said as `view.rows.limit` and the rest its
//!   continuation at that limit; a smaller limit stands, and an item is
//!   never cut (C53). A continuation asks the fields its answer asked;
//!   beside a count they are refused, as a sort is.
//! - **A continuation is a request with its basis and its place** (C98,
//!   C100): the answer's own request, scope resolved and query
//!   canonical, with the basis it was counted at and how many rows of
//!   the order came before. The place is what makes a request a
//!   continuation: with one, a basis that differs in any part from the
//!   corpus's is refused, both named part by part (`Basis::against`),
//!   and the offer is the request from its start; without one a basis
//!   is compared with nothing, since a route runs on any basis. No
//!   answer is held between asks: the order is a function of the basis,
//!   the corpus's total order or a stable sort over it, so a place in
//!   it needs nothing kept; a facts file deleted and refetched, or
//!   restored from a copy, to an id the basis already names is another
//!   basis by when that response was recorded (`corpus.rs`). Rows alone
//!   continue; a table's values past
//!   its limit are a larger limit's. The token a terminal carries is
//!   that request and nothing else, encoded ([`Request::token`]).
//! - **A route read back** ([`Asked`]) is the request inside it; the
//!   answer carries what it said when it was printed beside what it says
//!   now (the `then` line of the CLI's golden `answer_with_routes.txt`) —
//!   where the count has moved, or, for a caller who sent the answer's basis with it,
//!   wherever the basis has, each part named.
//! - **A zero total** prints, in place of rows — the coverage being the
//!   scope block's, as in every answer: the selectors that
//!   resolved to nothing in this scope — a group's bound selector picked
//!   no occurrence, a field's term matched no item — each with the values
//!   sharing its words — a suggestion to type, never a match made for the author
//!   (S107: never fuzzy-matched); an `id:` that matched nothing, with the
//!   note that an id is whole; the root's undecided route; and the
//!   offers — never their output: explain of each
//!   part of the query — a child of the root, a root that is no and its
//!   one part — the part fewest items match first and by path where two
//!   are equal, ten listed and the rest counted (invariant 5), then the
//!   corpus context beside the view the request had, where a query was
//!   typed. An offer is a request, made by the one maker of a route's
//!   (`Router::request`), and a command only as every route is one
//!   (the CLI's `printed.rs`): the block computes no forced count.
//! - **Explain is a view**: it travels in the request as the rows and the
//!   counts do, so it stands beside neither, and an adapter's flag is an
//!   encoding of it. The path names a node of the query as returned
//!   (`tree::nodes`, the one walk that numbers them); the substitution
//!   is that walk's too, the one node replaced by `true()` or `false()`
//!   and nothing around it touched (invariant 1). Each transformed query
//!   is then bound and answered as any query is — this module asks
//!   itself, as the request it is, and reads the total — so a forced
//!   count is a count the build gives a query a user could type, by the
//!   one evaluator, and its route is that query. A path the query lacks
//!   is an authoring error whose readings list the nodes with their
//!   paths; a substitution the binder refuses is the binder's error;
//!   both are said before any item is read. The answer keeps its terms
//!   block and its total, shows no rows, and no zero block: its three
//!   pairs of counts stand where the rows would. Inside a member group
//!   the substitution is per member: it never creates a member, and an
//!   unread collection is not a population. Opt-in, one node at a time.
//! - **The corpus context**: the answer is the empty query's under whatever view the
//!   request has, and the query typed is carried as set aside — read
//!   first, so that one that does not bind is the error it is in any
//!   context, and counted nowhere: no term, no route and no bucket holds
//!   it. Nothing typed, nothing set aside.
//! - **A row says what each value is** (without it, a sort on a line the
//!   query did not name shows the number alone): the field by its
//!   name, the occurrence whose slot is the largest, a sum's
//!   contributors, a computed value's inputs — shown as a matched term's
//!   evidence is, bounded the same way (`eval::sorted_by`).
//! - **Membership is the corpus's**, a scope value beside realm and never
//!   a term — `is:removed` is refused toward it (`bind.rs`) (`corpus.rs`;
//!   C108): `live`; `all`, where the store's read hands over every item
//!   at the place it was last seen; or `removed`, the removed of that
//!   read alone. A request naming another than the corpus holds is
//!   refused, as a realm is. Under `all` and `removed` a removed item is
//!   a row like any other, marked with when it left and counted by every
//!   term; the scope block counts the live and the removed apart,
//!   whichever of them was searched; its price is lacked (`price.rs`);
//!   every route and every command carries the membership. No count of an
//!   answer under `all` says how many of its items are removed: the same
//!   request under `removed` does. Under `live` an `id:` term that
//!   matches nothing says whether the id is among what the read left out
//!   — an item removed, a tab or a character retired — with what it was,
//!   when it left and the route under `all`, whatever the total; under
//!   `all` and `removed` the same is said of a retired tab or character
//!   that held no item, with no route, there being nothing more to find.
//!   Never of an id that is also a live location's, and never of a live
//!   item's asked under `removed`.

use std::collections::{HashMap, HashSet};

use acquisition_store::age;
use acquisition_store::corpus::ListingSeen;
use acquisition_store::coverage;
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use crate::bind::{self, Atom, Query, Term, Thing};
use crate::corpus::{
    Basis, Corpus, Coverage, FetchSpan, FetchedLocation, Fx, ItemRef, Place, Realm, Within,
};
use crate::counts;
use crate::error::{LanguageError, SearchError};
use crate::eval::{self, Outcome, Scalar, Truth};
pub use crate::eval::{Evidence, Reason};
use crate::group;
use crate::readings::{self, Readings};
use crate::trade::translate::{Clause, Fidelity, Reading, Status, Translation};
use crate::trade::{self, Decoded, Source};
use crate::tree::{Collection, Node, Op, Probe, Value, ValueRef};
use crate::{json, parse, print};

/// The register's wording for a line the search cannot name (C102, S107).
pub const S107: &str = "a line the search cannot name is shown as unknown, with what it knows of it, and never fuzzy-matched";
/// The zero answer's wording where a term's near values are offered: a
/// suggestion stands beside "never fuzzy-matched" and is said to be one
/// (a value offered under a promise of no guessing reads as a wrong
/// lead).
pub const SUGGESTED_SAID: &str = "a line the search cannot name is shown as unknown, with what it knows of it, and never fuzzy-matched; a value that shares a word with the term is offered beside it as a suggestion with its own count, never as a match";

/// What a zero answer says of an `id:` term that matched nothing: the
/// help's rule, where the reader is.
pub const ID_WHOLE: &str =
    "an id is matched whole, as an answer printed it: a part of one finds nothing";

// How many rows an answer returns when the request names no limit, and
// how many of a bounded block's entries are listed before the rest are
// counted, is the store's one number (C53, the read economy's bound:
// `acquisition_store::bound::LISTED`); how many rows carrying the item an
// answer holds, whatever its limit names, is the store's other
// (`acquisition_store::bound::ITEM_ROWS`) — never a second one here.
use acquisition_store::bound::{ITEM_ROWS, LISTED, bounded};
/// How many near values a zero answer offers beside a term: offers, not a
/// list of entities, so not the read economy's bound.
const SUGGESTED: usize = 5;

// ---- the request ------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    #[serde(default)]
    pub scope: Scope,
    #[serde(default)]
    pub query: QueryInput,
    #[serde(default)]
    pub view: View,
    /// What the answer is of: the query's matches, or the corpus — the
    /// empty query over the same scope, the query typed set aside.
    #[serde(default, skip_serializing_if = "Context::is_matches")]
    pub context: Context,
    /// The basis a continuation was counted at (C98, C100): what its
    /// place in the rows is a place in. Beside no place it is carried
    /// and compared with nothing — a route runs on any basis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basis: Option<Basis>,
}

/// What an answer is of (the clap help):
/// `matches`, what every answer is unless it says otherwise, or `corpus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Context {
    #[default]
    Matches,
    Corpus,
}

impl Context {
    fn is_matches(&self) -> bool {
        *self == Context::Matches
    }

    /// The word an adapter's flag carries.
    pub fn parse(word: &str) -> Result<Context, LanguageError> {
        match word {
            _ if word.eq_ignore_ascii_case("matches") => Ok(Context::Matches),
            _ if word.eq_ignore_ascii_case("corpus") => Ok(Context::Corpus),
            _ => Err(LanguageError::new(
                crate::error::ErrorKind::View,
                format!(
                    "`{word}` is no context: `matches`, what every answer is of, or `corpus`, the empty query over the same scope with the query typed set aside"
                ),
            )
            .with_readings(vec!["matches".to_string(), "corpus".to_string()])),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    /// The account's uuid or name; the door that selected the store
    /// refuses a request naming another, and names the request by the
    /// words that pick the account alone in its index (#479).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// Resolved in every answer and every route; omitted only by an
    /// author over a store holding one realm (C96).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub realm: Option<Realm>,
    #[serde(default)]
    pub membership: Membership,
    /// The places searched, where the scope names any (C204): only the
    /// items they hold are read and counted. Absent, the realm whole.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub places: Vec<ScopePlace>,
}

/// One place a scope names (C204), by its coordinate (C54): a stash
/// location — a tab, or a page of one — with the league it is listed
/// under, or a character; and its realm under a scope of all realms,
/// none under one. Spelled as a row's `place` spells the location it
/// lies in, and a row's `place` is read back whole as one (`PlaceRead`),
/// so the rows of an answer name the places to ask again. A place covers
/// the items that lie in it and in its pages: what its terms select
/// (`counts::place_terms`), but for an item whose own id is the place's
/// id, which an `id:` term selects wherever it lies and which no GGG id
/// space makes. The league is exact: one id listed under two spellings
/// of a league is two places.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(from = "PlaceRead")]
pub struct ScopePlace {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub realm: Option<String>,
    pub kind: PlaceKind,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub league: Option<String>,
}

/// A scope's place as a request sends it: the coordinate, and beside it
/// what a row's `place` carries (`corpus::Place`'s keys, a closed list),
/// read and set aside, so a row's place is sent back unchanged; any
/// other key is refused. A character's league is no part of its
/// coordinate, and is set aside too.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
// the row's own keys are read to be set aside, never used
#[allow(dead_code)]
struct PlaceRead {
    #[serde(default)]
    realm: Option<String>,
    kind: PlaceKind,
    id: String,
    #[serde(default)]
    league: Option<String>,
    #[serde(default)]
    name: Option<serde::de::IgnoredAny>,
    #[serde(default)]
    tab_type: Option<serde::de::IgnoredAny>,
    #[serde(default)]
    parent: Option<serde::de::IgnoredAny>,
    #[serde(default)]
    container: Option<serde::de::IgnoredAny>,
    #[serde(default)]
    socketed_in: Option<serde::de::IgnoredAny>,
    #[serde(default)]
    cell: Option<serde::de::IgnoredAny>,
    #[serde(default)]
    fetched_at: Option<serde::de::IgnoredAny>,
    #[serde(default)]
    fetched_at_age: Option<serde::de::IgnoredAny>,
}

impl From<PlaceRead> for ScopePlace {
    fn from(read: PlaceRead) -> ScopePlace {
        let PlaceRead {
            realm,
            kind,
            id,
            league,
            ..
        } = read;
        ScopePlace {
            realm,
            kind,
            id,
            league: match kind {
                PlaceKind::Stash => league,
                PlaceKind::Character => None,
            },
        }
    }
}

/// What a scope's place is: `stash` (a tab or a page) or `character`,
/// the corpus's words for a location's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaceKind {
    Stash,
    Character,
}

impl PlaceKind {
    /// The word a request, a row's place and a terminal spell it by.
    pub fn as_str(self) -> &'static str {
        match self {
            PlaceKind::Stash => "stash",
            PlaceKind::Character => "character",
        }
    }

    /// A request's or a terminal's word for one, or none.
    pub fn parse(word: &str) -> Option<PlaceKind> {
        [PlaceKind::Stash, PlaceKind::Character]
            .into_iter()
            .find(|kind| kind.as_str() == word)
    }
}

impl ScopePlace {
    /// What is wrong with the place in a scope of `realm` — a word of
    /// its coordinate missing or one it cannot have — or none.
    fn fault(&self, realm: Option<&Realm>) -> Option<String> {
        let named = || format!("the place `{}`", self.id);
        if self.id.trim().is_empty() {
            return Some("a place names its id".to_string());
        }
        if (self.kind, &self.league) == (PlaceKind::Stash, &None) {
            return Some(format!(
                "{} is a stash location and names no league: a tab's id is its listing's within a league, so a stash place names its league",
                named()
            ));
        }
        match (realm, &self.realm) {
            (Some(Realm::All), None) => Some(format!(
                "{} names no realm, and the search is of all realms: under all realms each place names its own",
                named()
            )),
            (_, Some(word)) => match Realm::parse(word) {
                Ok(Realm::One(of)) => match realm {
                    Some(Realm::One(asked)) if *asked != of => Some(format!(
                        "{} is of `{of}`, and the search is of `{asked}`: a place is searched in its own realm — ask in `{of}`, or of all realms",
                        named()
                    )),
                    _ => None,
                },
                _ => Some(format!(
                    "{} names the realm `{word}`: a place names one of {}",
                    named(),
                    crate::corpus::REALMS.join(", ")
                )),
            },
            _ => None,
        }
    }
}

/// Read from a request by its word ([`Membership::parse`]), so a word
/// that is none of the three is refused in [`Membership::unknown`]'s
/// words on every surface, not serde's (C143, the request's words).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Membership {
    #[default]
    Live,
    /// Removed items too, each row marked with when it left.
    All,
    /// The removed items alone: what has left, and nothing live.
    Removed,
}

impl Membership {
    /// The word a request, an answer and a terminal's flag spell it by.
    pub fn as_str(self) -> &'static str {
        match self {
            Membership::Live => "live",
            Membership::All => "all",
            Membership::Removed => "removed",
        }
    }

    /// A request's or a terminal's word for one, or none where it is no
    /// membership.
    pub fn parse(word: &str) -> Option<Membership> {
        [Membership::Live, Membership::All, Membership::Removed]
            .into_iter()
            .find(|m| m.as_str() == word)
    }

    /// What a word that is no membership is refused in, wherever it was
    /// sent: the three, each with what it searches.
    pub fn unknown(word: &str) -> String {
        format!(
            "`{word}` is no membership: live, the items in the stash; all, the removed beside them; or removed, the removed alone"
        )
    }

    /// The store's read that hands its items over: the removed alone are
    /// the removed of the read that holds every item.
    pub(crate) fn read(self) -> acquisition_store::Membership {
        match self {
            Membership::Live => acquisition_store::Membership::Live,
            Membership::All | Membership::Removed => acquisition_store::Membership::All,
        }
    }
}

impl<'de> Deserialize<'de> for Membership {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Membership, D::Error> {
        let word = String::deserialize(d)?;
        Membership::parse(&word).ok_or_else(|| serde::de::Error::custom(Membership::unknown(&word)))
    }
}

/// The query as text or as a tree; an answer returns both (C104). Or a
/// trade site search (C113), its third spelling: a URL, an id or the
/// query JSON as a string, or the query JSON as an object, translated at
/// every read — and a text or a tree beside it is held to be the one the
/// site's search translates to (the module doc).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QueryInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tree: Option<Json>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trade: Option<Json>,
}

/// What an answer shows of its matches, and whether every count it holds
/// carries its route (C115). On the wire it is the shape's one key —
/// `{"rows": …}`, `{"counts": …}` — with `"routes": true` beside it where
/// every route is asked: a terminal's `--routes`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct View {
    pub shape: Shape,
    /// Every count's route. Unasked, an answer carries the routes a next
    /// step hangs on and no other (the module doc, "The routes an answer
    /// carries").
    pub routes: bool,
}

/// The shape of a view: rows, or counts of them — one table for each key,
/// or one crossed table of two (C95) — or, of one node of the query, the
/// root's counts with it forced true and forced false, and no rows (the
/// module doc). One of the four.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    Rows(Rows),
    Counts(Counts),
    Cross(Counts),
    Explain(Explain),
}

impl From<Shape> for View {
    fn from(shape: Shape) -> View {
        View {
            shape,
            routes: false,
        }
    }
}

impl Serialize for View {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Wire<'a> {
            #[serde(flatten)]
            shape: &'a Shape,
            #[serde(skip_serializing_if = "std::ops::Not::not")]
            routes: bool,
        }
        Wire {
            shape: &self.shape,
            routes: self.routes,
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for View {
    /// Strict, as the request's every part is: `routes` a boolean, and
    /// beside it one shape or none — none being the default, rows.
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<View, D::Error> {
        use serde::de::Error as _;
        let mut map = serde_json::Map::<String, Json>::deserialize(deserializer)?;
        let routes = match map.shift_remove("routes") {
            None => false,
            Some(Json::Bool(routes)) => routes,
            Some(other) => {
                return Err(D::Error::custom(format!(
                    "`routes` is true or false, not {other}"
                )));
            }
        };
        let shape = if map.is_empty() {
            Shape::default()
        } else {
            Shape::deserialize(Json::Object(map)).map_err(D::Error::custom)?
        };
        Ok(View { shape, routes })
    }
}

/// The node explained, by its path in the query as an answer returns it
/// (`tree::nodes`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Explain {
    pub path: String,
}

impl Default for Shape {
    fn default() -> Shape {
        Shape::Rows(Rows::default())
    }
}

/// A counts view: the keys, as `counts.rs` binds them — a field, `line`,
/// `line:<text>`, `line~<pattern>` — and the one value summed beside each
/// count, a value's text as `--sort` takes one.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Counts {
    pub keys: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sum: Option<String>,
    /// How many values a table lists, or cells a crossed one; the rest are
    /// counted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rows {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
    /// A value's text: a number field, `line(P).<slot>`, `sum( … )`; or
    /// `none`, the items as they lie in their place, as naming none gives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    /// The values each row carries, by their texts as `sort` takes one,
    /// in this order: at most [`VALUES`], a value's sort among them. None
    /// named: the default list, the values the query compares and `stack`
    /// where a match carries one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub desc: bool,
    /// A continuation's place: how many rows of this order the answers
    /// before it returned. It is what makes a request a continuation,
    /// refused across a changed basis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<usize>,
    /// What each row carries past its compact fields, by name (C100, a
    /// caller may name fields): `icon`, the URL of the item's art, and
    /// `item`, the item as `show` gives it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<RowField>,
}

/// A field a rows view may ask of each row beyond the compact ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RowField {
    /// The URL of the item's art on GGG's CDN, as its body gives it: a
    /// page names it and the user's browser fetches it (C140).
    Icon,
    /// The item as `show` gives it, made by the one maker `show` calls
    /// ([`crate::show::ShownItem`]): the item without its lines, its
    /// class, its category, its price and its lines with their slots,
    /// five keys flat after the row's own.
    Item,
}

impl RowField {
    /// Every field, in the order a reader is told them.
    pub const ALL: [RowField; 2] = [RowField::Icon, RowField::Item];

    /// The field's word, as a request spells it.
    pub fn word(self) -> &'static str {
        match self {
            RowField::Icon => "icon",
            RowField::Item => "item",
        }
    }

    /// A field by its word, in any case; any other word is refused naming
    /// both fields (the frontends' one reader of a typed list).
    pub fn parse(word: &str) -> Result<RowField, LanguageError> {
        RowField::ALL
            .into_iter()
            .find(|field| field.word().eq_ignore_ascii_case(word))
            .ok_or_else(|| {
                LanguageError::new(
                    crate::error::ErrorKind::UnknownName,
                    format!(
                        "`{word}` is no field a row carries: `icon`, the URL of the item's art, or `item`, the item as `show` gives it"
                    ),
                )
            })
    }

    /// A list of fields as a frontend types it, comma-separated: each
    /// word read by [`RowField::parse`], a word named twice once, in the
    /// order first named; an empty piece beside a word names nothing. A
    /// list that names no field is refused, as an unknown word is: a
    /// typed list left empty is a mistake to say, never the compact row
    /// it would read as.
    pub fn list(text: &str) -> Result<Vec<RowField>, LanguageError> {
        let mut fields = Vec::new();
        for word in text.split(',').map(str::trim).filter(|w| !w.is_empty()) {
            let field = RowField::parse(word)?;
            if !fields.contains(&field) {
                fields.push(field);
            }
        }
        if fields.is_empty() {
            return Err(LanguageError::new(
                crate::error::ErrorKind::UnknownName,
                "`fields` names no field: `icon`, the URL of the item's art, or `item`, the item as `show` gives it",
            ));
        }
        Ok(fields)
    }
}

/// A query input read in a realm ([`QueryInput::read`]): the query, the
/// realm it is asked in, and the translation where it was a site search.
#[derive(Debug, Clone)]
pub struct Read {
    pub query: Query,
    /// The realm asked in, or the one the site search's URL names where
    /// none was: none where neither names one.
    pub realm: Option<Realm>,
    pub translation: Option<Translation>,
}

impl QueryInput {
    /// The query read in a realm, and the translation it is where the
    /// input carries a site search: the translation's text, bound, with a
    /// text or a tree beside it held to be that text. One that is not was
    /// edited after the translation, or translated by another build: it
    /// is refused, never run under the site's label.
    ///
    /// A site search is a request, its URL's realm its scope (C113), and
    /// the realm is in no term of its text: so it is read in a realm or
    /// not at all. `realm` is the one the caller asks in — a request's
    /// scope, the realm of the item `show` holds — and none where the
    /// caller states none; a URL that names another is refused here, the
    /// one place a site search's realm is read, so no reader can leave
    /// it behind.
    pub fn read(&self, realm: Option<&Realm>) -> Result<Read, LanguageError> {
        let given = match (&self.text, &self.tree) {
            (Some(_), Some(_)) => {
                return Err(LanguageError::new(
                    crate::error::ErrorKind::Tree,
                    "a request sends `text` or `tree`, never both: an answer returns both",
                ));
            }
            (Some(text), None) => Some(bind::parse_query(text)?),
            (None, Some(tree)) => Some(bind::bind(&json::from_json(tree)?)?),
            (None, None) => None,
        };
        let Some(decoded) = self.decoded()? else {
            return Ok(Read {
                query: match given {
                    Some(query) => query,
                    None => bind::parse_query("")?,
                },
                realm: realm.cloned(),
                translation: None,
            });
        };
        let realm = match (realm, &decoded.realm) {
            (Some(asked), Some(url)) if asked.as_str() != url => {
                return Err(LanguageError::new(
                    crate::error::ErrorKind::Trade,
                    format!(
                        "the site search's URL names the realm `{url}`, and this is asked in `{}`: a URL's realm is the search's scope, which nothing outside it is in — ask in `{url}`, or send the search's id, which names no realm",
                        asked.as_str()
                    ),
                ));
            }
            (Some(asked), _) => Some(asked.clone()),
            (None, url) => url.clone().map(Realm::One),
        };
        let mut translation = trade::translate::translate_in(&decoded, realm.as_ref())?;
        // asked in no realm, a text beside the search may be the one an
        // answer in PoE2 printed, whose reading is its own
        if realm.is_none()
            && let Some(given) = &given
            && given.text() != translation.text
        {
            let poe2 = trade::translate::translate_in(
                &decoded,
                Some(&Realm::One(crate::properties::POE2.to_string())),
            )?;
            if given.text() == poe2.text {
                translation = poe2;
            }
        }
        if let Some(given) = given
            && given.text() != translation.text
        {
            return Err(LanguageError::new(
                crate::error::ErrorKind::Trade,
                format!(
                    "the query beside `trade` is not the text this build translates the site's search to — `{}`: a request that carries `trade` runs the site's search, so drop `trade` to run the edit as a query of your own, labelled as yours",
                    translation.text
                ),
            )
            .with_readings(vec![translation.text.clone()]));
        }
        Ok(Read {
            query: bind::parse_query(&translation.text)?,
            realm,
            translation: Some(translation),
        })
    }

    /// The site search the query carries, decoded with no network (C113):
    /// a string is a URL, an id or the query JSON, an object the query
    /// JSON. Read by [`QueryInput::read`] alone.
    fn decoded(&self) -> Result<Option<Decoded>, LanguageError> {
        match &self.trade {
            None => Ok(None),
            Some(Json::String(input)) => trade::decode(input).map(Some),
            Some(value @ Json::Object(_)) => trade::decode_json(value).map(Some),
            Some(_) => Err(LanguageError::new(
                crate::error::ErrorKind::Trade,
                "`trade` is a site search URL, its id or its query JSON as a string, or the query JSON as an object",
            )),
        }
    }

    /// The site search as one word: its URL, its id or its query JSON.
    pub fn trade_word(&self) -> Option<String> {
        match self.trade.as_ref()? {
            Json::String(input) => Some(input.clone()),
            other => Some(other.to_string()),
        }
    }
}

/// The empty query: every item in scope.
fn is_empty(root: &Node) -> bool {
    matches!(root, Node::All(children) if children.is_empty())
}

impl Request {
    /// The request's query, read in its scope ([`QueryInput::read`]).
    pub fn read(&self) -> Result<Read, LanguageError> {
        self.query.read(self.scope.realm.as_ref())
    }

    /// The query of a request as typed, parsed or read, and bound.
    pub fn bind(&self) -> Result<Query, LanguageError> {
        self.read().map(|read| read.query)
    }

    /// The realm the request is asked in: the scope's, or the one its
    /// site search's URL names, which is the search's scope (C113) — a
    /// scope beside a URL being the resolved form an answer prints, and
    /// one that names another realm, or all, refused.
    pub fn realm(&self) -> Result<Option<Realm>, LanguageError> {
        self.read().map(|read| read.realm)
    }

    /// The query the answer in `realm` is of, and the one set aside:
    /// under `corpus` the empty query, the typed one beside it — still
    /// read, so that one that does not bind is the error it is in any
    /// context. Explain is
    /// of the query typed, so beside `corpus` it is the view's error.
    /// The site search's translation, where the query is one, is the
    /// typed query's, and stands with it.
    fn asked(&self, realm: Option<&Realm>) -> Result<Asking, LanguageError> {
        if self.context == Context::Corpus && matches!(self.view.shape, Shape::Explain(_)) {
            return Err(LanguageError::new(
                crate::error::ErrorKind::View,
                "`explain` is of the query typed, and the `corpus` context sets it aside: ask one or the other",
            ));
        }
        let Read {
            query: typed,
            translation,
            ..
        } = self.query.read(realm)?;
        Ok(match self.context {
            Context::Matches => Asking {
                query: typed,
                set_aside: None,
                translation,
            },
            Context::Corpus => Asking {
                query: bind::parse_query("")?,
                set_aside: (!is_empty(&typed.root) || translation.is_some()).then_some(typed),
                translation,
            },
        })
    }

    /// A continuation's place, where the request is one: a place names
    /// the basis it is a place in.
    fn place(&self) -> Result<Option<(usize, &Basis)>, LanguageError> {
        match (&self.view.shape, &self.basis) {
            (
                Shape::Rows(Rows {
                    after: Some(after), ..
                }),
                Some(basis),
            ) => Ok(Some((*after, basis))),
            (Shape::Rows(Rows { after: Some(_), .. }), None) => Err(LanguageError::new(
                crate::error::ErrorKind::View,
                "a place in the rows is a place at a basis: a continuation names the basis its answer was counted at, as an answer's `next` does",
            )),
            _ => Ok(None),
        }
    }

    /// The request as a token a terminal carries: `--next` takes it.
    pub fn token(&self) -> String {
        use base64::Engine as _;
        let json = serde_json::to_vec(self).unwrap_or_default();
        format!(
            "{TOKEN_PREFIX}{}",
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(json)
        )
    }

    /// The continuation a token is: a request with its basis and its
    /// place, and nothing that is not one.
    pub fn from_token(token: &str) -> Result<Request, LanguageError> {
        use base64::Engine as _;
        let no_token = || {
            LanguageError::new(
                crate::error::ErrorKind::Token,
                "this is no token an answer printed: a continuation takes one whole, as an answer's `next` gives it",
            )
        };
        let encoded = token
            .trim()
            .strip_prefix(TOKEN_PREFIX)
            .ok_or_else(no_token)?;
        let json = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(encoded)
            .map_err(|_| no_token())?;
        let request: Request = serde_json::from_slice(&json).map_err(|_| no_token())?;
        match request.place() {
            Ok(Some(_)) => Ok(request),
            _ => Err(no_token()),
        }
    }

    /// The corpus the request is asked of: its realm's, under its
    /// membership. A refusal that offers a realm offers this request in
    /// it (`error::Offered`).
    pub fn corpus(
        &self,
        store: &acquisition_store::Store,
        intent: &acquisition_store::Annotations,
    ) -> Result<Corpus, SearchError> {
        let realm = self.realm()?;
        Corpus::load_of(store, intent, realm.as_ref(), self.scope.membership)
            .map_err(|e| e.asked_by(self))
    }

    /// Every authoring error the request holds — the query's, the sort's,
    /// the view's, a path the query lacks, a realm its site search's URL
    /// contradicts — with no store read: what an adapter asks before it
    /// opens one.
    pub fn check(&self) -> Result<(), LanguageError> {
        self.place()?;
        let realm = self.realm()?;
        if let Some(fault) = self
            .scope
            .places
            .iter()
            .find_map(|place| place.fault(realm.as_ref()))
        {
            return Err(LanguageError::new(crate::error::ErrorKind::Tree, fault));
        }
        let asking = self.asked(realm.as_ref())?;
        self.view
            .shape
            .bound()?
            .filled(&asking.query.root)?
            .of(&asking.query)
            .map(|_| ())
    }
}

/// What a request asks: the query answered, the one set aside under the
/// corpus context, and the typed query's translation where it was a
/// site search.
struct Asking {
    query: Query,
    set_aside: Option<Query>,
    translation: Option<Translation>,
}

/// What a token starts with: the format, so that another is told apart.
const TOKEN_PREFIX: &str = "acq1.";

/// What `--request` reads: a request, or what an answer holds one in —
/// a count's route, the request with its count, and beside them the
/// basis it was counted at where the caller sends the answer's
/// (the module doc); a `next`; an offer.
#[derive(Debug, Clone, PartialEq)]
pub struct Asked {
    pub request: Request,
    pub before: Option<Before>,
}

/// What a route said when it was printed: its count, and the basis
/// where the caller sent one with it — an answer states its basis once,
/// and a route cut out of one carries none (B3, `search/LEDGER.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Before {
    pub count: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counted_at: Option<Basis>,
}

impl Asked {
    /// A request, or an object with the request inside it, beside
    /// which nothing of a request stands — and where
    /// that object says a count it is a route, with the basis it was
    /// counted at where one is sent; a basis beside no count labels
    /// nothing, and what is neither is the tree's error, as a request
    /// that does not read is.
    pub fn read(value: &Json) -> Result<Asked, LanguageError> {
        let unread = |e: serde_json::Error| {
            LanguageError::new(
                crate::error::ErrorKind::Tree,
                format!("this is no request and no route an answer printed: {e}"),
            )
        };
        if !value.is_object() {
            return Err(LanguageError::new(
                crate::error::ErrorKind::Tree,
                "this is no request and no route an answer printed: a request is an object",
            ));
        }
        // what is read from inside its holder is whole (K7): a part of
        // a request written beside it would be dropped unread
        if value.get("request").is_some()
            && let Some(beside) = ["scope", "query", "view", "context", "basis"]
                .into_iter()
                .find(|key| value.get(key).is_some())
        {
            return Err(LanguageError::new(
                crate::error::ErrorKind::Tree,
                format!(
                    "`{beside}` has nowhere to stand beside `request`: a request an answer held is whole, its scope, its query and its view — write `{beside}` inside it, or send the request alone"
                ),
            ));
        }
        match value.get("request") {
            Some(request) => Ok(Asked {
                request: serde_json::from_value(request.clone()).map_err(unread)?,
                before: match (value.get("count"), value.get("counted_at")) {
                    (Some(count), None) => Some(
                        serde_json::from_value(serde_json::json!({ "count": count }))
                            .map_err(unread)?,
                    ),
                    (Some(count), Some(counted_at)) => Some(
                        serde_json::from_value(serde_json::json!({
                            "count": count,
                            "counted_at": counted_at,
                        }))
                        .map_err(unread)?,
                    ),
                    (None, Some(_)) => {
                        return Err(LanguageError::new(
                            crate::error::ErrorKind::Tree,
                            "this is no request and no route an answer printed: a basis beside no count labels nothing",
                        ));
                    }
                    (None, None) => None,
                },
            }),
            None if value.get("count").is_some() || value.get("counted_at").is_some() => {
                Err(LanguageError::new(
                    crate::error::ErrorKind::Tree,
                    "this is no request and no route an answer printed: a route holds its request",
                ))
            }
            None => Ok(Asked {
                request: serde_json::from_value(value.clone()).map_err(unread)?,
                before: None,
            }),
        }
    }

    /// The answer, and beside it what the route said when it was
    /// printed: where its basis was sent, wherever the basis has moved
    /// since, the count the same or not; where none was, wherever the
    /// count has.
    pub fn answer(&self, corpus: &Corpus) -> Result<Answer, SearchError> {
        let mut answered = unaged(corpus, &self.request)?;
        let matched = answered.total.matched;
        answered.before = self
            .before
            .clone()
            .filter(|before| match &before.counted_at {
                Some(basis) => *basis != corpus.basis,
                None => before.count != matched,
            });
        Ok(answered.aged(acquisition_store::now()))
    }
}

/// A view with its names bound.
enum BoundView {
    Rows {
        sort: Option<(String, Order)>,
        desc: bool,
        /// `sort: none`: the order items lie in their place, named.
        place_order: bool,
        /// The values each row carries, by text, in order: as named, or
        /// the query's once [`BoundView::filled`] has run.
        values: Vec<(String, bind::SortKey)>,
        /// What the request named, carried by a continuation: the query
        /// fills what it did not, again, the same (C98, the basis names
        /// the build).
        named: ViewNamed,
        /// The query's values past [`VALUES`].
        values_left_out: usize,
        values_from_query: bool,
        /// The sort joined the values, at their end, the list lacking it.
        sort_joined: bool,
        limit: usize,
        /// The limit the request named, where the item rows' bound
        /// lowered it.
        asked: Option<usize>,
        fields: Vec<RowField>,
    },
    Counts(counts::BoundCounts),
    Cross(counts::BoundCounts),
    Explain(String),
}

/// What a rows view orders by: a value, or an order word
/// ([`ORDER_WORDS`]), which is no value and joins none.
#[derive(Clone)]
enum Order {
    Value(Box<bind::SortKey>),
    Word(&'static OrderWord),
}

/// What a rows view named of its values and its order.
#[derive(Clone, Copy)]
struct ViewNamed {
    values: bool,
    sort: bool,
}

/// The most values a row carries: a list named longer is refused, and
/// the query's own past it are counted. Not the six of a row's evidence
/// (`eval.rs`): a trade search filters on more stats than six, and each
/// is a column its table shows.
pub const VALUES: usize = 12;

/// The value a stackable item's count is: the default list carries it
/// wherever a match has one (`BoundView::stacked`).
pub const STACK: &str = "stack";

/// The sort word for the order items lie in their places
/// ([`PLACE_ORDER_WORDS`]), which naming no sort gives too: a second
/// spelling of it, kept so a request that names it answers.
pub const PLACE_ORDER: &str = "none";

/// That order in words, held once: every text that says the order an
/// answer's rows stand in unsorted embeds it (`corpus.rs`, "The
/// order"). A text about the order of locations or of characters says
/// its own.
pub const PLACE_ORDER_WORDS: &str = "as they lie in their place, top row first and left to right";

fn is_place_order(text: &str) -> bool {
    text.trim().eq_ignore_ascii_case(PLACE_ORDER)
}

/// The order word of the items' names ([`ORDER_WORDS`]).
pub const NAME_ORDER: &str = "name";

/// The order word of the items' prices ([`ORDER_WORDS`]).
pub const PRICE_ORDER: &str = "price";

/// What an order word compares, each read from what a row prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum By {
    /// The name a person reads an item by: GGG's name and its type
    /// line, or the one it has.
    Name,
    /// GGG's base type.
    Base,
    /// The place as a row prints it (`words::place_parts`): its league,
    /// then the tab a page is of, then the tab, the page or the
    /// character, each by its name or the id that stands in for one.
    Place,
    /// When the item's place was last fetched.
    Fetched,
    /// The price (`price.rs`, `PriceOrder`).
    Price,
}

/// A word `sort` takes that orders the rows by what each row shows and
/// is no value: no row carries it among its values, and `values` refuses
/// it. Its words for each direction are the ones a reader is told the
/// standing order in, ascending first, and `first_desc` is the direction
/// a person's first choice of it takes.
#[derive(Debug)]
pub struct OrderWord {
    pub word: &'static str,
    by: By,
    /// What it orders by, as `describe` says it.
    pub describe: &'static str,
    pub first_desc: bool,
    says: [&'static str; 2],
}

impl OrderWord {
    /// The order an answer stands in by it, ascending or `desc`, as one
    /// phrase: what an answer's order line says, and what a frontend
    /// says of a head the rows stand ordered by.
    pub fn said(&self, desc: bool) -> &'static str {
        self.says[usize::from(desc)]
    }

    /// Whether `held` stands last under it because what it compares of
    /// the item was not read (C93): an unread price, as a sort by a value
    /// says an unread number. An item that lacks it stands last unsaid.
    fn unread(&self, held: ItemRef<'_>) -> bool {
        self.by == By::Price && matches!(held.price().rank(), crate::price::PriceRank::Unread)
    }
}

/// The order words, in the order the columns of a table of rows stand
/// (`words::Line`: the name, the base, the price, the place, when it was
/// fetched): every place that asks whether a text is an order word asks
/// [`order_word`], and every text that lists them lists this. A text compares with case aside,
/// then as written; an item that lacks what a word compares stands last
/// either way, and ties stand as the items lie, either way.
pub const ORDER_WORDS: [OrderWord; 5] = [
    OrderWord {
        word: NAME_ORDER,
        by: By::Name,
        describe: "the item's name, GGG's name and type line, case aside, then as written; no name last either way",
        first_desc: false,
        says: ["by name, A to Z, case aside", "by name, Z to A, case aside"],
    },
    OrderWord {
        word: "base",
        by: By::Base,
        describe: "GGG's base type, case aside, then as written; no base last either way",
        first_desc: false,
        says: ["by base, A to Z, case aside", "by base, Z to A, case aside"],
    },
    OrderWord {
        word: PRICE_ORDER,
        by: By::Price,
        describe: "the price's currency, in the currency table's order, then the amount for one item, a lot's wanted over its lot, so 3/2 and 1.5 tie; the currencies stand in that order either way, and no price is set against another currency's; an unpriced item last, and a price not read last and said so",
        first_desc: false,
        says: [
            "by price: its currency first, then the amount, smallest first",
            "by price: its currency first, then the amount, largest first",
        ],
    },
    OrderWord {
        word: "place",
        by: By::Place,
        describe: "where the item lies as a row prints it: its league, no league last either way, then the tab a page is of, then the tab, the page or the character, each by its name, or its id where it has none, case aside, then as written; a cell, a slot or what an item is socketed in breaks no tie",
        first_desc: false,
        says: [
            "by place, A to Z, case aside",
            "by place, Z to A, case aside",
        ],
    },
    OrderWord {
        word: "fetched",
        by: By::Fetched,
        describe: "when the item's place was last fetched; a place never fetched last either way",
        first_desc: true,
        says: [
            "by when its place was fetched, oldest first",
            "by when its place was fetched, newest first",
        ],
    },
];

/// The order word `text` is, with case aside: the one test of whether a
/// text is one.
pub fn order_word(text: &str) -> Option<&'static OrderWord> {
    let text = text.trim();
    ORDER_WORDS
        .iter()
        .find(|word| text.eq_ignore_ascii_case(word.word))
}

/// What a row's value says of a number not read, and a row an order word
/// stands last for the same reason ([`Row::order_status`]).
const INCOMPLETE: &str = "incomplete";

/// The values a request names, each by its canonical text and once;
/// their bound is held on the resolved list ([`BoundView::filled`]).
fn bound_values(texts: &[String]) -> Result<Vec<(String, bind::SortKey)>, LanguageError> {
    let mut out: Vec<(String, bind::SortKey)> = Vec::new();
    for text in texts {
        if let Some(word) = order_word(text) {
            return Err(LanguageError::new(
                crate::error::ErrorKind::View,
                format!(
                    "`{0}` orders the rows and is no value a row carries: name it as `sort`, and name values a row carries as `values`",
                    word.word
                ),
            ));
        }
        let value = parse::parse_value(text)?;
        let printed = print::print_value(&value);
        if !out.iter().any(|(seen, _)| *seen == printed) {
            out.push((printed, bind::bind_sort(&value)?));
        }
    }
    Ok(out)
}

/// One node of a query, and the query with it forced each way.
struct Explained {
    node: crate::tree::Pathed,
    forced: [Node; 2],
}

impl BoundView {
    /// A rows view with what the request left to the query filled from
    /// it (`values.rs`): the values it compares where none were named,
    /// and the sort among the values where the list lacks it.
    fn filled(mut self, root: &Node) -> Result<BoundView, LanguageError> {
        if let BoundView::Rows {
            sort,
            values,
            values_left_out,
            values_from_query,
            sort_joined,
            ..
        } = &mut self
        {
            let compared = crate::values::compared(root);
            // the list: named, or the query's
            let named = !values.is_empty();
            if !named {
                for one in &compared {
                    values.push((one.text.clone(), bind::bind_sort(&one.value)?));
                }
                *values_from_query = !values.is_empty();
            }
            // the sort among them, at their end where they lack it: a
            // value's, never an order word's, which is no value
            if let Some((text, Order::Value(key))) = sort.as_ref()
                && !values.iter().any(|(seen, _)| seen == text)
            {
                values.push((text.clone(), (**key).clone()));
                *sort_joined = true;
            }
            // the bound, held once, on the list a row carries (held on
            // several paths, it was missed on one): named past it is
            // refused; the query's is cut from its end and counted, the
            // sort kept
            if values.len() > VALUES {
                if named {
                    // an order word is no value and joins none: the
                    // values named alone come past the bound
                    let message = match sort {
                        Some((_, Order::Word(_))) => format!(
                            "`values` come to {} values, and a row carries at most {VALUES}: name fewer",
                            values.len()
                        ),
                        _ => format!(
                            "`values` and the sort come to {} values, and a row carries at most {VALUES}, the sort among them: name fewer, the sort among them, or `sort` `none`",
                            values.len()
                        ),
                    };
                    return Err(LanguageError::new(crate::error::ErrorKind::View, message));
                }
                let sort_text = sort
                    .as_ref()
                    .filter(|(_, order)| matches!(order, Order::Value(_)))
                    .map(|(text, _)| text.clone());
                let mut kept = Vec::with_capacity(VALUES);
                let mut room = VALUES - usize::from(sort_text.is_some());
                for (text, key) in values.drain(..) {
                    if Some(&text) == sort_text.as_ref() {
                        kept.push((text, key));
                    } else if room > 0 {
                        room -= 1;
                        kept.push((text, key));
                    }
                }
                *values = kept;
                *values_left_out = compared
                    .iter()
                    .filter(|one| !values.iter().any(|(seen, _)| *seen == one.text))
                    .count();
            }
        }
        Ok(self)
    }

    /// A rows view's default list with `stack` at its end ([`STACK`];
    /// `values.rs`, "The default list"): where the request named no
    /// values, the list has room under [`VALUES`] and lacks it, and some
    /// match carries a stack (`carries`, asked over every match and
    /// never over the rows shown, so a window's columns do not change as
    /// it scrolls). The list is then the default one,
    /// `values_from_query`, though `stack` alone stands in it. A
    /// continuation names no values and comes to the same list: the
    /// matches are its basis's.
    fn stacked(
        mut self,
        carries: impl FnOnce(&bind::SortKey) -> bool,
    ) -> Result<BoundView, LanguageError> {
        if let BoundView::Rows {
            values,
            named,
            values_from_query,
            ..
        } = &mut self
            && !named.values
            && values.len() < VALUES
            && !values.iter().any(|(text, _)| text == STACK)
        {
            let key = bind::bind_sort(&parse::parse_value(STACK)?)?;
            if carries(&key) {
                values.push((STACK.to_string(), key));
                *values_from_query = true;
            }
        }
        Ok(self)
    }

    /// The view of one query: for explain, the node its path names and
    /// the two transformed queries, each bound as any query is — a path
    /// the query lacks is an authoring error whose readings list the
    /// query's nodes with their paths, and a substitution the binder
    /// refuses is refused with the binder's own error.
    fn of(&self, query: &Query) -> Result<Option<Explained>, LanguageError> {
        let BoundView::Explain(path) = self else {
            return Ok(None);
        };
        let nodes = crate::tree::nodes(&query.root);
        let lacking = |nodes: Vec<crate::tree::Pathed>| {
            let message = if nodes.is_empty() {
                format!("the query has no node at `{path}`: the empty query has none")
            } else {
                format!(
                    "the query has no node at `{path}`: a path names a term, a group of terms, or a condition inside line( … ) or linked( … ), as this query numbers them"
                )
            };
            LanguageError::new(crate::error::ErrorKind::NoSuchPath, message).with_readings(
                nodes
                    .into_iter()
                    .map(|node| format!("{}  {}", node.path, node.text))
                    .collect(),
            )
        };
        let (Some(forced_true), Some(forced_false)) = (
            crate::tree::forced(&query.root, path, true),
            crate::tree::forced(&query.root, path, false),
        ) else {
            return Err(lacking(nodes));
        };
        let Some(node) = nodes.iter().find(|node| node.path == *path).cloned() else {
            return Err(lacking(nodes));
        };
        bind::bind(&forced_true)?;
        bind::bind(&forced_false)?;
        Ok(Some(Explained {
            node,
            forced: [forced_true, forced_false],
        }))
    }
}

impl Shape {
    /// The view an adapter's flat arguments name: rows unless a count, a
    /// crossed table or an explained path is asked for, and never two of
    /// them. A sort orders rows and a sum stands beside a count, so either
    /// with the other view is an authoring error and not a flag ignored,
    /// as a row's fields are beside a count; explain shows counts and no
    /// rows, so beside a count, a crossed table, a sort or a row's fields
    /// it is one too. A limit bounds what a view lists,
    /// and explain lists nothing: the one an adapter always sends is no
    /// conflict.
    pub fn of(
        count: Option<Vec<String>>,
        cross: Option<Vec<String>>,
        sum: Option<String>,
        explain: Option<String>,
        rows: Rows,
    ) -> Result<Shape, LanguageError> {
        let view_error =
            |message: &str| Err(LanguageError::new(crate::error::ErrorKind::View, message));
        if let Some(path) = explain {
            let beside = [
                ("count", count.is_some()),
                ("cross", cross.is_some()),
                ("sum", sum.is_some()),
                ("sort", rows.sort.is_some()),
                ("values", !rows.values.is_empty()),
                ("fields", !rows.fields.is_empty()),
            ];
            if let Some((flag, _)) = beside.iter().find(|(_, typed)| *typed) {
                return view_error(&format!(
                    "`explain` shows the root's counts with one node forced true and forced false, and no rows: `{flag}` has nothing to stand beside — an answer has one view"
                ));
            }
            return Ok(Shape::Explain(Explain { path }));
        }
        let limit = rows.limit;
        let keys = match (count, cross) {
            (Some(_), Some(_)) => {
                return view_error(
                    "`count` is a table for each key and `cross` one table of two: an answer has one view",
                );
            }
            (None, None) if sum.is_some() => {
                return view_error(
                    "`sum` stands beside a count: name what to count by, a `count` key or two `cross` keys",
                );
            }
            (None, None) => return Ok(Shape::Rows(rows)),
            (Some(keys), None) => (keys, false),
            (None, Some(keys)) => (keys, true),
        };
        if rows.sort.is_some() {
            return view_error(
                "`sort` orders rows, and a count shows none: a table is ranked by its counts",
            );
        }
        if !rows.values.is_empty() {
            return view_error(
                "`values` names what each row carries, and a count shows none: a table counts items and lists none",
            );
        }
        if !rows.fields.is_empty() {
            return view_error(
                "`fields` names what each row carries, and a count shows none: a table counts items and lists none",
            );
        }
        let counts = Counts {
            keys: keys.0,
            sum,
            limit,
        };
        Ok(if keys.1 {
            Shape::Cross(counts)
        } else {
            Shape::Counts(counts)
        })
    }

    fn bound(&self) -> Result<BoundView, LanguageError> {
        Ok(match self {
            Shape::Rows(rows) => BoundView::Rows {
                sort: match &rows.sort {
                    Some(text) if is_place_order(text) => None,
                    Some(text) => match order_word(text) {
                        Some(word) => Some((word.word.to_string(), Order::Word(word))),
                        None => {
                            let value = parse::parse_value(text)?;
                            Some((
                                print::print_value(&value),
                                Order::Value(Box::new(bind::bind_sort(&value)?)),
                            ))
                        }
                    },
                    None => None,
                },
                desc: match rows.sort.as_deref().is_some_and(is_place_order) && rows.desc {
                    true => {
                        return Err(LanguageError::new(
                            crate::error::ErrorKind::View,
                            format!(
                                "`sort` `none` stands the rows {PLACE_ORDER_WORDS}, and `desc` puts a value's largest first: name the value to sort by"
                            ),
                        ));
                    }
                    false => rows.desc,
                },
                place_order: rows.sort.as_deref().is_some_and(is_place_order),
                values: bound_values(&rows.values)?,
                named: ViewNamed {
                    values: !rows.values.is_empty(),
                    sort: rows.sort.is_some(),
                },
                values_left_out: 0,
                values_from_query: false,
                sort_joined: false,
                // under `item` at most the item rows' bound, whatever the
                // limit names: the limit applied is the view's, said in the
                // answer, and the continuation goes on at it (C53)
                limit: match rows.fields.contains(&RowField::Item) {
                    true => rows.limit.unwrap_or(LISTED).min(ITEM_ROWS),
                    false => rows.limit.unwrap_or(LISTED),
                },
                asked: rows
                    .limit
                    .filter(|asked| rows.fields.contains(&RowField::Item) && *asked > ITEM_ROWS),
                fields: rows.fields.clone(),
            },
            Shape::Counts(c) => {
                BoundView::Counts(counts::bind(&c.keys, false, c.sum.as_deref(), c.limit)?)
            }
            Shape::Cross(c) => {
                BoundView::Cross(counts::bind(&c.keys, true, c.sum.as_deref(), c.limit)?)
            }
            Shape::Explain(explain) => BoundView::Explain(explain.path.clone()),
        })
    }
}

// ---- the answer ---------------------------------------------------------------------------------

/// The answer, its fields in the order a reader needs them (C115): what
/// was asked and over what, the total, the view and how to go on, and
/// only then the terms block, each term counted alone over the scope, and
/// the basis. An agent reads the JSON as text, so the order is the
/// serialized order too (a reader otherwise scrolls for `total`).
#[derive(Debug, Clone, Serialize)]
pub struct Answer {
    pub query: QueryOut,
    /// Under the corpus context, the query typed beside it: read, set
    /// aside, and counted nowhere.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set_aside: Option<QueryOut>,
    pub scope: ScopeOut,
    pub total: Total,
    /// What a route said when it was printed, where it is run on a later
    /// basis (`Asked::answer`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<Before>,
    pub rows: Vec<Row>,
    pub view: ViewOut,
    /// In place of rows, when the total is zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zero: Option<Zero>,
    pub terms: Vec<TermOut>,
    pub basis: Basis,
    /// C163 (every time a document carries has its words beside it):
    /// `basis.snapshot.at` in words at the answer's time, at the path the
    /// answer declares for it — the basis is identity (C98) and carries
    /// no words, nor does the copy a continuation carries whole
    /// (`view.rows.next.request.basis`), whose time this is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot_at_age: Option<String>,
    /// C163: `before.counted_at.snapshot.at` in words at the answer's
    /// time, where a route was read back with the basis it was counted
    /// at: a `before` stands as the route said it, so its words stand
    /// here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before_snapshot_at_age: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct QueryOut {
    /// Where the query is a site search translated (C113): the report,
    /// first, as a terminal opens with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade: Option<TradeOut>,
    pub text: String,
    pub tree: Json,
}

/// A site search's translation as the answer reports it (C113): what
/// the input was, every clause with its status, the remainder and the
/// fidelity, the link that asks the site the search (C195), and the
/// versions of the three tables it was read by — the catalogue, the stat
/// table and the forms table, which the build named in the basis digests
/// (`build.rs`). The text and the tree are the query's own.
#[derive(Debug, Clone, Serialize)]
pub struct TradeOut {
    pub source: Source,
    pub fidelity: Fidelity,
    /// The `at` of every unsupported clause: what the text does not say.
    pub remainder: Vec<String>,
    pub link: Link,
    pub clauses: Vec<ClauseOut>,
    pub catalogue: u32,
    pub stats: String,
    pub forms: u32,
}

impl TradeOut {
    /// The report of a translation run in `realm`, the answer's resolved
    /// scope or the realm of the item `show` holds: the search that ran,
    /// never a form's unsent edits (C195).
    pub fn of(t: Translation, realm: &Realm) -> TradeOut {
        let link = Link::of(&t, realm);
        TradeOut {
            source: t.source,
            fidelity: t.fidelity,
            remainder: t.remainder,
            link,
            clauses: t.clauses.into_iter().map(ClauseOut::from).collect(),
            catalogue: t.catalogue,
            stats: t.stats,
            forms: t.forms,
        }
    }
}

/// A site search's link back to the site (C195): the URL that asks the
/// site the query object as it was asked, with what stands beside it
/// that the site cannot be asked and what a reader must know of what it
/// asks; or none, and the one sentence that says why.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Link {
    Url {
        url: String,
        /// The names of what stands beside the query object that the
        /// site cannot be asked: `defences` where the displayed reading
        /// was asked (C142), `sort`, and any other key.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        left_out: Vec<String>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        notes: Vec<String>,
    },
    None {
        none: String,
    },
}

/// What a link says where a clause of the query object did not run here.
pub const LINK_RUNS_THERE: &str =
    "the link carries the query as asked: the clauses not run here run there";

/// What a link says where its query names no status.
pub const LINK_NO_STATUS: &str = "the search names no status, and the site fills what a search leaves unsaid with its own, its status among them";

impl Link {
    fn of(t: &Translation, realm: &Realm) -> Link {
        Link::asked(&t.asked, &t.remainder, realm.as_str())
    }

    /// The link a decoded site search makes in `realm` (C195), with what
    /// beside its query the site cannot be asked and its notes, the
    /// clauses not run here being `remainder` (a translation's): what an
    /// answer reports, made for a search a frontend asks in another
    /// league than the answer's (C195, a link may carry a league a person
    /// names for it alone), so its words are the answer's own.
    pub fn asked(asked: &trade::Decoded, remainder: &[String], realm: &str) -> Link {
        let url = match trade::link(asked, realm) {
            Ok(url) => url,
            Err(none) => return Link::None { none },
        };
        // beside the query: a key the site sends null is absent, as the
        // translation reads it
        let mut left_out = Vec::new();
        if asked.defences == trade::Defences::Displayed {
            left_out.push("defences".to_string());
        }
        if asked.sort.as_ref().is_some_and(|s| !s.is_null()) {
            left_out.push("sort".to_string());
        }
        left_out.extend(
            asked
                .beside
                .iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, _)| k.clone()),
        );
        let mut notes = Vec::new();
        if remainder.iter().any(|at| trade::translate::of_query(at)) {
            notes.push(LINK_RUNS_THERE.to_string());
        }
        if asked.query.get("status").is_none_or(Json::is_null) {
            notes.push(LINK_NO_STATUS.to_string());
        }
        Link::Url {
            url,
            left_out,
            notes,
        }
    }
}

/// One clause of a site search as the answer reports it (C113): where
/// it stands in the site's request, its status, and its term and path —
/// and, where it is not exact, what the site wrote, the catalogue's rows
/// read for it and what they say; for an ambiguous clause whose row
/// carries its other reading, what is at stake (C119).
///
/// An exact clause with a term of its own is that term (C100: one
/// shape, its evidence once): the text states it, the terms block counts
/// it by its path, and its `site`, `rows` and `notes` would say again
/// what the term says, a pseudo stat's sentence once a filter (on a ring
/// search, its report was 2.7 KB of a 7.9 KB answer of three rows).
/// A clause with no term of its own — a filter inside a weighted sum,
/// whose sum is its group's term, or a group that writes none — or one
/// that matches nothing, which its term never says why (a range that runs
/// backwards, its row `query.inverted`), is not stated by the text, and
/// keeps its whole row, as every clause that differs from the text does;
/// the catalogue's sentences stay in `describe trade`.
#[derive(Debug, Clone, Serialize)]
pub struct ClauseOut {
    pub at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site: Option<Json>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<String>,
    pub status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub term: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// What the clause's other reading would change, counted over the
    /// scope (C119): absent where its row carries none (C93).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other: Option<Stake>,
    /// The reading the stake is counted from; the answer's alone.
    #[serde(skip)]
    reading: Option<Reading>,
}

impl ClauseOut {
    /// Whether the clause matches nothing, a range that runs backwards:
    /// known by its row, never by its term's spelling.
    pub fn matches_nothing(&self) -> bool {
        self.rows
            .iter()
            .any(|r| r == crate::trade::translate::INVERTED)
    }
}

impl From<Clause> for ClauseOut {
    fn from(c: Clause) -> ClauseOut {
        // slimmed only where the text states it: exact, with a term of
        // its own — a filter inside a weighted sum, or a group, has none —
        // and not one that matches nothing, whatever its term's spelling
        // (`false()`, or `-L or false()` under `if`): no term says why
        let exact = c.status == Status::Exact && c.term.is_some() && !c.matches_nothing();
        ClauseOut {
            at: c.at,
            site: (!exact).then_some(c.site),
            rows: if exact { Vec::new() } else { c.rows },
            status: c.status,
            term: c.term,
            path: c.path,
            notes: if exact { Vec::new() } else { c.notes },
            other: None,
            reading: c.other,
        }
    }
}

/// What an ambiguous clause's other reading would change (C119): the
/// reading, and the items in scope it would add to the answer and drop
/// from it, against the query as run — each a count with its route.
#[derive(Debug, Clone, Serialize)]
pub struct Stake {
    pub reading: String,
    pub adds: Count,
    pub drops: Count,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScopeOut {
    pub account: Account,
    pub realm: Realm,
    pub membership: Membership,
    #[serde(flatten)]
    pub coverage: Coverage,
    /// A named realm this store has nothing under.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub realm_not_held: bool,
    /// The places searched (C204), as the request's scope names them
    /// resolved: absent where it names none, the realm whole. The
    /// coverage beside them is theirs alone.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub places: Vec<ScopePlace>,
    /// The named places this store holds no location or item of, as a
    /// realm not held is said: nothing is refused, and they hold nothing.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub places_not_held: Vec<ScopePlace>,
    /// C188: the game the reference tables were exported from, the class
    /// table's header as written.
    pub tables_game: String,
    /// C188: for each realm of the scope that the tables name and whose
    /// live characters state a game, the newest release they state —
    /// one entry at most under one realm, one per such realm under all.
    /// [`ScopeOut::releases_apart`] compares each with the tables.
    pub store_games: Vec<StoreGame>,
}

/// C188: the game a realm's characters state, as the store reads it
/// (`acquisition_store::GameSeen`): the newest release among them, as
/// the version the most recently fetched character of it states.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StoreGame {
    pub realm: String,
    /// GGG's `metadata.version`, verbatim (`3.30.0b`).
    pub version: String,
    pub fetched_at: i64,
    /// C163: `fetched_at` in words at the answer's time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetched_at_age: Option<String>,
}

/// C188: which way a realm's game stands from the tables' release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Apart {
    /// A character was fetched from a release after the tables'.
    StoreAhead,
    /// The newest character was fetched from a release before the
    /// tables'.
    StoreBehind,
}

/// C188: the sentence of a store ahead of its tables, `{r}` the tables'
/// release, `{s}` the store's and `{age}` its fetch's age. Every text
/// surface prints it through [`ScopeOut::releases_words`], and the
/// describe entry `scope.store_games` quotes it.
pub const STORE_AHEAD: &str = "these tables read release {r} and a character here was fetched from {s} ({age}): an item of {s} may read undecided, or lack a line the tables do not know, until a newer acq";

/// C188: the sentence of a store behind its tables, as [`STORE_AHEAD`].
pub const STORE_BEHIND: &str = "these tables read release {r} and no character here was fetched from it, the newest from {s} ({age}): items may show earlier wording the tables do not read; a fetch cures it";

/// C188: a version's release as text, its first two numbers as written.
fn release_text(version: &str) -> String {
    version.split('.').take(2).collect::<Vec<_>>().join(".")
}

impl ScopeOut {
    /// C188: each realm's game whose release is not the tables', with
    /// which way it stands, in `store_games`' order — the one comparison
    /// every surface reads. None where the tables' game names no release.
    pub fn releases_apart(&self) -> Vec<(&StoreGame, Apart)> {
        let Some(tables) = acquisition_store::release(&self.tables_game) else {
            return Vec::new();
        };
        self.store_games
            .iter()
            .filter_map(|game| {
                let store = acquisition_store::release(&game.version)?;
                match store.cmp(&tables) {
                    std::cmp::Ordering::Greater => Some((game, Apart::StoreAhead)),
                    std::cmp::Ordering::Less => Some((game, Apart::StoreBehind)),
                    std::cmp::Ordering::Equal => None,
                }
            })
            .collect()
    }

    /// C188: a sentence for each of [`ScopeOut::releases_apart`], its age
    /// said at `now`, opening with its realm where the scope holds more
    /// than one: what every text surface prints under the total.
    pub fn releases_words(&self, now: i64) -> Vec<String> {
        let several = self.realm == Realm::All && self.coverage.realms_held.len() > 1;
        self.releases_apart()
            .into_iter()
            .map(|(game, apart)| {
                let sentence = match apart {
                    Apart::StoreAhead => STORE_AHEAD,
                    Apart::StoreBehind => STORE_BEHIND,
                }
                .replace("{r}", &release_text(&self.tables_game))
                .replace("{s}", &release_text(&game.version))
                .replace("{age}", &age::ago(now, Some(game.fetched_at)));
                if several {
                    format!("on {}: {sentence}", game.realm)
                } else {
                    sentence
                }
            })
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Account {
    pub uuid: String,
    pub name: Option<String>,
    /// The words the request named the account by, which every request
    /// and command this answer hands on repeats (#479): a door that
    /// selected the store names the request by the words that pick the
    /// account alone in its index. Absent where the request named none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
}

/// A count, and — when it is not zero — the request that returns exactly
/// its members (invariant 4).
#[derive(Debug, Clone, Serialize)]
pub struct Count {
    pub count: usize,
    #[serde(flatten)]
    pub route: Option<Route>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Route {
    /// What the count is a part of: always the scope.
    pub denominator: &'static str,
    pub request: Request,
}

#[derive(Debug, Clone, Serialize)]
pub struct TermOut {
    pub path: String,
    pub term: String,
    pub matched: Count,
    pub failed: Count,
    pub lacked: Count,
    pub undecided: Count,
    /// C92: items no occurrence of which meets the lower bound, and whose
    /// occurrences do together. Absent where it does not apply.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub together: Option<Together>,
    /// What a `:` or `~` selector resolved to (invariant 2).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved: Option<Resolved>,
    /// Of an `id:` term that matches nothing live: that the id is among
    /// what left, when, and the route to it under membership `all`.
    /// Under `all` and `removed`, of a retired place's that held nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removed: Option<Removed>,
}

/// An id the scope held and holds no longer: a handle from an earlier
/// answer never reads as an item that did not exist.
#[derive(Debug, Clone, Serialize)]
pub struct Removed {
    /// `item`, `tab` or `character`.
    pub what: &'static str,
    pub removed_at: i64,
    /// C53: `removed_at` in words at the answer's time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removed_at_age: Option<String>,
    /// Under `live`, the request that finds it under `all`. None under
    /// `all`, where a retired tab or character that matches nothing held
    /// no item.
    #[serde(flatten)]
    pub route: Option<Route>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Together {
    #[serde(flatten)]
    pub count: Count,
    pub slot: String,
    pub bound: Json,
}

#[derive(Debug, Clone, Serialize)]
pub struct Resolved {
    /// `template`, or the field's name.
    pub of: String,
    pub values: Vec<Carried>,
    /// Values past the listed ones.
    pub more: usize,
    /// The count that lists every value, the listed ones too: none where
    /// no count does (the module doc).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rest: Option<Route>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Carried {
    pub value: String,
    pub items: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Total {
    pub matched: usize,
    /// The locations the matches sit in, each once: a socketed match's is
    /// its holder's, a tab's carries its league and a character's none,
    /// as the corpus keys a location.
    pub places: usize,
    /// C118, C162: the matches' fetch span, the store's one derivation
    /// over their places' last fetches and the lists that name those
    /// places — a stash place's realm-and-league tab list, the realm's
    /// character list where a character is among them. Present whenever
    /// there is a match, its fetch epochs null where no matched location
    /// was fetched; flattened, so `oldest_fetch` stands beside `matched`.
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub span: Option<FetchSpan>,
    pub undecided: Count,
    /// Why items are undecided at the root: one entry per distinct reason
    /// — by what was unread, the kind a count tallies (C105) — with one
    /// example item, the first met; the first ten, the rest counted (the
    /// module doc, V8).
    pub undecided_reasons: Vec<UndecidedReason>,
    #[serde(skip_serializing_if = "is_zero")]
    pub reasons_left_out: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct UndecidedReason {
    /// The example's own: its problem names the item's part.
    #[serde(flatten)]
    pub reason: Reason,
    pub example: Example,
}

/// An item named where a whole row is too much.
#[derive(Debug, Clone, Serialize)]
pub struct Example {
    pub id: String,
    pub name: Option<String>,
}

/// The view as answered: the rows' bounds, the tables (`counts.rs`), or
/// the node explained.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ViewOut {
    /// Boxed, as the explained node is: the continuation it carries holds
    /// a request, the basis among it.
    Rows(Box<RowsOut>),
    Counts(counts::CountsOut),
    Cross(counts::CrossOut),
    Explain(Box<ExplainOut>),
}

/// One node explained (the module doc): the root's matched and
/// undecided counts as given, with the node forced true and with it
/// forced false, each forced pair beside its transformed query. The
/// words are literal: forced, never removed, never a contribution.
#[derive(Debug, Clone, Serialize)]
pub struct ExplainOut {
    pub path: String,
    /// The node, as the canonical text prints it.
    pub node: String,
    pub given: Given,
    pub forced_true: Forced,
    pub forced_false: Forced,
}

/// The root's counts as the query was given: the answer's own total.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Given {
    pub matched: usize,
    pub undecided: usize,
}

/// The root's counts of the transformed query, each with its route: the
/// transformed query, asked as a request of its own.
#[derive(Debug, Clone, Serialize)]
pub struct Forced {
    pub query: QueryOut,
    pub matched: Count,
    pub undecided: Count,
}

/// A continuation (C100): the request that returns the rows after
/// these, naming the basis, the query, the view and the order it
/// continues, and refused across a change (C98). The token a terminal
/// carries is that request encoded ([`Request::token`]), made where a
/// command is printed and never a second copy in the JSON (C115).
#[derive(Debug, Clone, Serialize)]
pub struct Next {
    pub request: Request,
}

#[derive(Debug, Clone, Serialize)]
pub struct RowsOut {
    /// The value the rows are ordered by, one of `values`; or `none`,
    /// the items as they lie in their place, asked. Absent: that order,
    /// none named.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub desc: bool,
    /// The values each row carries, in this order, by text: as named, or
    /// the default list, the ones the query compares and `stack` where a
    /// match carries one; a value's sort among them. Absent where none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
    /// The values are the default list, none having been named: the
    /// ones the query compares and `stack` where a match carries one,
    /// though `stack` stands alone in it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub values_from_query: bool,
    /// The query's values past the most a row carries ([`VALUES`]).
    #[serde(skip_serializing_if = "is_zero")]
    pub values_left_out: usize,
    /// What each row carries past its compact fields, as the view asked
    /// them: the view as it ran, so a reader sees why `limit` is the item
    /// rows' bound where more was asked. Absent where none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<RowField>,
    pub limit: usize,
    /// The limit the request named, where it was more than the item rows'
    /// bound and the answer holds that many in its place (C53: the answer
    /// says the limit it applied, `limit`, and here what was asked);
    /// absent where the limit asked stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_asked: Option<usize>,
    pub returned: usize,
    /// Where this answer's rows begin in the order: a continuation's
    /// place, absent on a first answer.
    #[serde(skip_serializing_if = "is_zero")]
    pub after: usize,
    /// Matching items past these rows.
    pub left_out: usize,
    /// How to go on, where rows are left out: the continuation as a
    /// request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<Next>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Row {
    pub id: String,
    pub name: Option<String>,
    pub typeline: Option<String>,
    pub base: Option<String>,
    pub rarity: Option<String>,
    /// The URL of the item's art, where the view asked for it: null where
    /// the body gives none, absent where it was not asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<Option<String>>,
    pub place: Place,
    /// When the item left, under membership `all` or `removed`: a fetch
    /// of its place no longer had it, or the place was retired.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removed_at: Option<i64>,
    /// C53: `removed_at` in words at the answer's time, where the item
    /// left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removed_at_age: Option<String>,
    /// What the trade site's search of a seller's items shows of the item
    /// (C117, the field `site`): `search` or `none`. Absent where it is
    /// undecided, which `site_undecided` says, and where the item left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site: Option<&'static str>,
    /// Why `site` is undecided, in words, where it is; absent elsewhere,
    /// so a row carries one of the two, or neither where the item left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site_undecided: Option<String>,
    pub matched: Vec<Touched>,
    /// The view's values, in the order `view.rows.values` names them,
    /// the sort's among them. Absent where the view has none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<Valued>,
    /// Under an order word, `incomplete` where what it compares of the
    /// item was not read — a price not read — so the row stands last, as
    /// a value's `status` says a number not read; absent elsewhere, and
    /// where the item lacks it, which a sort by a value leaves unsaid in
    /// the order as well.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_status: Option<&'static str>,
    /// The item as `show` gives it, where the view asked `item`: five
    /// keys flat after the row's own — `item`, `class`, `category`,
    /// `price`, `lines` — made by `show`'s one maker; absent where it was
    /// not asked. The compact keys above stay (C53, additive).
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub shown: Option<crate::show::ShownItem>,
}

/// What a row shows of one term it matched: the term by its path in the
/// terms block, and what it touched. The term's text is the terms
/// block's, said once there (C53, C115: otherwise a row of a ring search
/// carries each of its four terms whole, every row).
#[derive(Debug, Clone, Serialize)]
pub struct Touched {
    pub path: String,
    pub shows: Vec<Evidence>,
    /// What the term touched past what is shown — lines or strings, or,
    /// of reasons, unread parts of the item: `show <id>` has the item whole
    /// (invariant 5).
    #[serde(skip_serializing_if = "is_zero")]
    pub left_out: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// An item's number for one value, as the sort reads it, or why it has
/// none (C92), and what it is: the field with its
/// name, the occurrence whose slot is the largest, a sum's contributors,
/// a computed value's inputs — as a matched term's `shows` are, bounded
/// the same way.
#[derive(Debug, Clone, Serialize)]
pub struct Valued {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<Json>,
    /// `no satisfying occurrence`, or `incomplete` beside what was readable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub shows: Vec<Evidence>,
    #[serde(skip_serializing_if = "is_zero")]
    pub left_out: usize,
}

impl Valued {
    fn of(key: &bind::SortKey, held: ItemRef<'_>) -> Valued {
        let (shows, left_out) = eval::sorted_by(key, held);
        let (value, status) = match eval::scalar(key, held, &mut Readings::afresh()) {
            Scalar::Value(n) => (Some(eval::number_json(n.as_f64())), None),
            Scalar::None => (None, Some("no satisfying occurrence")),
            Scalar::Incomplete(n) => (n.map(|n| eval::number_json(n.as_f64())), Some(INCOMPLETE)),
        };
        Valued {
            value,
            status,
            shows,
            left_out,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Zero {
    /// Selectors nothing in this scope carries, with what shares their
    /// words.
    pub resolved_to_nothing: Vec<Nothing>,
    pub said: &'static str,
    pub undecided: Count,
    /// What a zero answer offers (the module doc, "A zero total"): each a
    /// request, never its output.
    pub offers: Offers,
}

/// What a zero answer offers: explain of each part of the query — a
/// child of the root — the part fewest items match first and by path
/// where two are equal, the first ten and the rest counted (invariant
/// 5); then the corpus context, where a query was typed.
#[derive(Debug, Clone, Serialize)]
pub struct Offers {
    pub explain: Vec<ExplainOffer>,
    #[serde(skip_serializing_if = "is_zero")]
    pub explain_left_out: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<Offer>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExplainOffer {
    pub path: String,
    pub node: String,
    pub request: Request,
}

#[derive(Debug, Clone, Serialize)]
pub struct Offer {
    pub request: Request,
}

#[derive(Debug, Clone, Serialize)]
pub struct Nothing {
    pub path: String,
    pub term: String,
    pub of: String,
    pub suggestions: Vec<Suggestion>,
    /// Why nothing could carry it, where that is not S107's: an `id:`
    /// that is no whole id ([`ID_WHOLE`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Suggestion {
    pub value: String,
    pub items: usize,
    /// The exact term that selects it.
    pub term: String,
}

// ---- answering -----------------------------------------------------------------------------------

/// Whether `query` is true of `held`, as an answer counts a match: every
/// term over the item, then the tree at its root. The places document
/// tries a place's own terms by it against a match whose id is the
/// place's (`places.rs`); a query is evaluated by [`matched_at`].
pub(crate) fn is_true(query: &Query, held: ItemRef<'_>) -> bool {
    let mut outcomes = Vec::with_capacity(query.terms.len());
    eval::asked(&query.terms, held, &mut Readings::afresh(), &mut outcomes);
    eval::truth(&query.bound, &outcomes) == Truth::True
}

/// Answer a request from a held corpus. The corpus is the scope: a
/// request naming another realm than it holds is refused, and one naming
/// another account is the door's to refuse before it asks (#479).
/// Every age the text prints is said beside its epoch at the answer's
/// own time, the clock read now ([`Answer::aged`]): a corpus is held
/// across answers, so its places are aged by each answer, never by the
/// load.
pub fn answer(corpus: &Corpus, request: &Request) -> Result<Answer, SearchError> {
    unaged(corpus, request).map(|answered| answered.aged(acquisition_store::now()))
}

impl Answer {
    /// C53 (an age the text prints stands in words beside its epoch,
    /// made at the answer's own time) and C163 (every time a document
    /// carries has its words beside it): the basis's snapshot and a
    /// `before`'s, each at the path the answer declares, the scope's and
    /// the matches' fetch and list ages, each store game's fetch (C188),
    /// each row's place and removal and
    /// its item's sightings where it carries the item (by `show`'s one
    /// function, [`crate::show::item_aged`]), and each term's removed id,
    /// said at `now`. Said again at another
    /// `now`, the words are that time's.
    pub fn aged(mut self, now: i64) -> Answer {
        self.snapshot_at_age = Some(snapshot_age(&self.basis, now));
        self.before_snapshot_at_age = self
            .before
            .as_ref()
            .and_then(|before| before.counted_at.as_ref())
            .map(|basis| snapshot_age(basis, now));
        self.scope.coverage.span.aged(now);
        for game in &mut self.scope.store_games {
            game.fetched_at_age = Some(age::ago(now, Some(game.fetched_at)));
        }
        if let Some(span) = &mut self.total.span {
            span.aged(now);
        }
        for row in &mut self.rows {
            row.place.aged(now);
            row.removed_at_age = row.removed_at.map(|at| age::ago(now, Some(at)));
            if let Some(shown) = &mut row.shown {
                shown.aged(now);
            }
        }
        for term in &mut self.terms {
            if let Some(removed) = &mut term.removed {
                removed.removed_at_age = Some(age::ago(now, Some(removed.removed_at)));
            }
        }
        self
    }
}

/// C163: a basis's snapshot time in words at `now`, `never` before any
/// response landed (a revision's `at` is 0 then).
pub fn snapshot_age(basis: &Basis, now: i64) -> String {
    let at = basis.snapshot.at;
    age::ago(now, (at > 0).then_some(at))
}

/// The answer's subject (C162: every answer applies the one derivation
/// to the set it is about): the matches at `at` in `corpus`, in order,
/// counted by their places, each once and the first kept, and their fetch
/// span over those places and the listing bases that name them, none
/// where nothing matched.
fn subject(corpus: &Corpus, at: &[usize]) -> (usize, Option<FetchSpan>) {
    // each matched location by its number, with the first match lying in
    // it, in the store's order of locations, so a tie names the location
    // the scope's span names
    let mut marked: Vec<(usize, usize)> = corpus
        .table
        .by_location(at)
        .map(|(number, run)| (number, run[0]))
        .collect();
    marked.sort_by_key(|&(number, _)| number);
    marked.dedup_by_key(|&mut (number, _)| number);
    if marked.is_empty() {
        return (0, None);
    }
    let places: Vec<crate::corpus::PlaceRef<'_>> = marked
        .iter()
        .map(|&(_, first)| corpus.item(first).place())
        .collect();
    let fetched: Vec<(i64, crate::corpus::PlaceRef<'_>)> = places
        .iter()
        .filter_map(|p| Some((p.fetched_at()?, *p)))
        .collect();
    // the lists that name a place in the set: a tab's, by its realm and
    // league; the character list of a realm one of its characters is from
    let bases: Vec<ListingSeen> = corpus
        .listings
        .iter()
        .filter(|l| {
            places.iter().any(|p| {
                p.realm() == l.realm
                    && p.kind() == l.kind
                    && (p.kind() != "stash" || p.league() == l.league.as_deref())
            })
        })
        .cloned()
        .collect();
    let located = |p: &crate::corpus::PlaceRef<'_>| FetchedLocation {
        kind: p.kind().to_string(),
        id: p.id().to_string(),
        name: p.name().map(str::to_string),
        realm: p.realm().to_string(),
        league: p.league().map(str::to_string),
    };
    (
        places.len(),
        Some(coverage::span_of(&fetched, &bases, located)),
    )
}

/// The matches' order, each an index into `matches`, each a place in the
/// corpus: by `sort`'s value, largest first where `desc`, or by an order
/// word ([`ORDER_WORDS`]), turned round where `desc`; an item lacking the
/// value, or what the word compares, after every item that has it either
/// way, ties in the corpus's order; with none, the corpus's order, as
/// items lie in their places (`corpus.rs`, "The order"). A text word
/// ranks its distinct texts and sorts the matches by their ranks
/// ([`ranked`]).
fn ordered(corpus: &Corpus, matches: &[usize], sort: Option<&Order>, desc: bool) -> Vec<usize> {
    let mut order: Vec<usize> = (0..matches.len()).collect();
    let held = |m: usize| corpus.item(matches[m]);
    match sort {
        None => {}
        Some(Order::Value(key)) => {
            let scalars: Vec<Option<crate::exact::Exact>> = (0..matches.len())
                .map(
                    |m| match eval::scalar(key, held(m), &mut Readings::afresh()) {
                        Scalar::Value(x) => Some(x),
                        Scalar::None | Scalar::Incomplete(_) => None,
                    },
                )
                .collect();
            lacking_last(&mut order, &scalars, desc);
        }
        Some(Order::Word(word)) => match word.by {
            By::Name => {
                let keys: Vec<Option<u64>> = (0..matches.len())
                    .map(|m| held(m).body().header_key(false))
                    .collect();
                let names = ranked(&keys, |m| {
                    let body = held(m).body();
                    Written::of(match (body.name(), body.typeline()) {
                        (Some(name), Some(typeline)) => format!("{name} {typeline}"),
                        (name, typeline) => name.or(typeline).unwrap_or("").to_string(),
                    })
                });
                lacking_last(&mut order, &names, desc);
            }
            By::Base => {
                let keys: Vec<Option<u64>> = (0..matches.len())
                    .map(|m| held(m).body().header_key(true))
                    .collect();
                let bases = ranked(&keys, |m| {
                    Written::of(held(m).body().base().unwrap_or("").to_string())
                });
                lacking_last(&mut order, &bases, desc);
            }
            By::Place => {
                // whether it has no league, then the league and the parts a
                // row prints after it (`words::place_parts`), part by part,
                // each settled before the next is looked at: the items of
                // one location and one league alike, so a place is ranked
                // by the two (a removed character item keeps the league it
                // left in)
                let keys: Vec<Option<u64>> = (0..matches.len())
                    .map(|m| Some(held(m).place().order_key()))
                    .collect();
                let places = ranked(&keys, |m| {
                    let place = held(m).place();
                    let parts: Vec<Written> = place
                        .league()
                        .map(str::to_string)
                        .into_iter()
                        .chain(crate::words::parts_of(
                            place.parent(),
                            place.name(),
                            place.id(),
                        ))
                        .map(Written::of)
                        .collect();
                    (place.league().is_none(), parts)
                });
                let keys: Vec<(bool, Option<u32>)> = (0..matches.len())
                    .map(|m| (held(m).place().league().is_none(), places[m]))
                    .collect();
                directed(
                    &mut order,
                    &keys,
                    |(x, _), (y, _)| x.cmp(y),
                    |(_, x), (_, y)| x.cmp(y),
                    desc,
                );
            }
            By::Fetched => {
                let fetched: Vec<Option<i64>> = (0..matches.len())
                    .map(|m| held(m).place().fetched_at())
                    .collect();
                lacking_last(&mut order, &fetched, desc);
            }
            By::Price => {
                use crate::price::PriceRank;
                let prices: Vec<PriceRank> =
                    (0..matches.len()).map(|m| held(m).price().rank()).collect();
                // the currencies in the table's order either way, an
                // unpriced and an unread price after them all
                let currency = |rank: &PriceRank| match rank {
                    PriceRank::Read(price) => (false, price.currency()),
                    PriceRank::Unpriced | PriceRank::Unread => (true, 0),
                };
                directed(
                    &mut order,
                    &prices,
                    |x, y| currency(x).cmp(&currency(y)),
                    |x, y| match (x, y) {
                        (PriceRank::Read(x), PriceRank::Read(y)) => x.amount_cmp(y),
                        _ => std::cmp::Ordering::Equal,
                    },
                    desc,
                );
            }
        },
    }
    order
}

/// The ids a rows request lists, in [`ordered`]'s order made plainly:
/// each match's whole key, compared match by match, no group and no
/// rank, as the order was before it ranked groups. The reference a
/// grouped order is held to (`tests`, `every_order_is_its_plain_comparison`).
#[cfg(test)]
fn ordered_plainly(corpus: &Corpus, request: &Request) -> Vec<String> {
    let prepared = prepare(corpus, request).expect("a rows request the corpus answers");
    let scope = prepared.at(corpus);
    let BoundView::Rows { sort, desc, .. } = &prepared.view else {
        panic!("a rows request");
    };
    let Matching { matches, .. } = matching(
        corpus,
        &prepared.asking.query,
        &scope,
        None,
        readings::Reading::Once,
    );
    let held = |m: usize| corpus.item(matches.at[m]);
    let n = matches.len();
    let mut order: Vec<usize> = (0..n).collect();
    match sort.as_ref().map(|(_, key)| key) {
        Some(Order::Word(word)) if matches!(word.by, By::Name | By::Base | By::Place) => {
            match word.by {
                By::Name => {
                    let names: Vec<_> = (0..n).map(|m| label(held(m)).map(Written::of)).collect();
                    lacking_last(&mut order, &names, *desc);
                }
                By::Base => {
                    let bases: Vec<_> = (0..n)
                        .map(|m| held(m).body().base().map(|b| Written::of(b.to_string())))
                        .collect();
                    lacking_last(&mut order, &bases, *desc);
                }
                _ => {
                    let places: Vec<(bool, Vec<Written>)> = (0..n)
                        .map(|m| {
                            let place = held(m).place();
                            let parts = place
                                .league()
                                .map(str::to_string)
                                .into_iter()
                                .chain(crate::words::parts_of(
                                    place.parent(),
                                    place.name(),
                                    place.id(),
                                ))
                                .map(Written::of)
                                .collect();
                            (place.league().is_none(), parts)
                        })
                        .collect();
                    directed(
                        &mut order,
                        &places,
                        |(x, _), (y, _)| x.cmp(y),
                        |(_, x), (_, y)| x.cmp(y),
                        *desc,
                    );
                }
            }
        }
        // no order groups these: the order itself is the plain one
        sort => order = ordered(corpus, &matches.at, sort, *desc),
    }
    order.iter().map(|&m| held(m).id().to_string()).collect()
}

/// Each match's rank by its text, none where `keys` gives it none: the
/// matches are grouped by their keys, numbers equal where the texts are,
/// and each group's text made once, by `written` of one of its matches,
/// not a match's (`transients.md`, A3). Groups are ranked by their texts,
/// so two written alike rank alike, and a match's rank orders it as its
/// text would.
fn ranked<W: Ord>(keys: &[Option<u64>], written: impl Fn(usize) -> W) -> Vec<Option<u32>> {
    // the matches with a key, by it: each group's first match once
    let mut by: Vec<u32> = (0..keys.len() as u32)
        .filter(|&m| keys[m as usize].is_some())
        .collect();
    by.sort_unstable_by_key(|&m| keys[m as usize]);
    let mut first: Vec<u32> = Vec::new();
    let mut ranks: Vec<Option<u32>> = vec![None; keys.len()];
    for (n, &m) in by.iter().enumerate() {
        if n == 0 || keys[by[n - 1] as usize] != keys[m as usize] {
            first.push(m);
        }
        ranks[m as usize] = Some(first.len() as u32 - 1);
    }
    drop(by);
    // each group's text, and its rank among them: alike, alike
    let texts: Vec<W> = first.iter().map(|&m| written(m as usize)).collect();
    let mut sorted: Vec<u32> = (0..texts.len() as u32).collect();
    sorted.sort_by(|a, b| texts[*a as usize].cmp(&texts[*b as usize]));
    let mut rank_of: Vec<u32> = vec![0; texts.len()];
    let mut rank = 0u32;
    for (n, group) in sorted.iter().enumerate() {
        if n > 0 && texts[sorted[n - 1] as usize] != texts[*group as usize] {
            rank = n as u32;
        }
        rank_of[*group as usize] = rank;
    }
    for r in ranks.iter_mut().flatten() {
        *r = rank_of[*r as usize];
    }
    ranks
}

/// A text as every text order compares it ([`ORDER_WORDS`]): case aside,
/// then as written, one text settled before the next is looked at, so a
/// list of them (a place's parts) compares part by part. The fields'
/// order is the comparison's.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Written {
    lowered: String,
    text: String,
}

impl Written {
    fn of(text: String) -> Written {
        Written {
            lowered: text.to_lowercase(),
            text,
        }
    }
}

/// `order` sorted by `keys`, each an index's: an item with none after
/// every item with one, either way, ties as they stood.
fn lacking_last<K: Ord>(order: &mut [usize], keys: &[Option<K>], desc: bool) {
    directed(
        order,
        keys,
        |x, y| x.is_none().cmp(&y.is_none()),
        |x, y| match (x, y) {
            (Some(x), Some(y)) => x.cmp(y),
            _ => std::cmp::Ordering::Equal,
        },
        desc,
    );
}

/// `order` sorted, stably, by `keys`, each an index's: by `fixed` the
/// same way either way, then by `by`, turned round where `desc`; ties as
/// they stood, which is the corpus's order.
fn directed<K>(
    order: &mut [usize],
    keys: &[K],
    fixed: impl Fn(&K, &K) -> std::cmp::Ordering,
    by: impl Fn(&K, &K) -> std::cmp::Ordering,
    desc: bool,
) {
    order.sort_by(|a, b| {
        let (x, y) = (&keys[*a], &keys[*b]);
        fixed(x, y).then_with(|| match desc {
            true => by(x, y).reverse(),
            false => by(x, y),
        })
    });
}

/// Each id's index in the whole order of a rows request: the place
/// [`answer`] lists its row at, its `after` and `limit` aside, so a
/// window with `after` that index and `limit` one is that row; none where
/// the order holds no such id, and none for each id where the view lists
/// no rows. Refused as [`answer`] refuses the request. One matching and
/// one order with [`answer`]'s.
pub fn indices(
    corpus: &Corpus,
    request: &Request,
    ids: &[&str],
) -> Result<Vec<Option<usize>>, SearchError> {
    let prepared = prepare(corpus, request)?;
    let scope = prepared.at(corpus);
    let Prepared {
        asking: Asking { query, .. },
        view,
        ..
    } = prepared;
    let BoundView::Rows { sort, desc, .. } = &view else {
        return Ok(vec![None; ids.len()]);
    };
    let Matching { matches, .. } = matching(corpus, &query, &scope, None, readings::Reading::Once);
    let order = ordered(
        corpus,
        &matches.at,
        sort.as_ref().map(|(_, key)| key),
        *desc,
    );
    let mut at: HashMap<&str, usize> = HashMap::with_capacity(ids.len());
    for (n, m) in order.iter().enumerate() {
        let id = corpus.item(matches.at[*m]).id();
        if let Some(asked) = ids.iter().find(|asked| id == **asked) {
            at.insert(asked, n);
        }
    }
    Ok(ids.iter().map(|id| at.get(id).copied()).collect())
}

/// The matches of a [`Matching`], in the corpus's order: each one's place
/// in the corpus, and its terms' outcomes, `terms` a match, in one column
/// (`transients.md`, A1): a match is a number and a run of outcomes, never
/// a vector of its own.
struct Matches {
    at: Vec<usize>,
    outcomes: Vec<Outcome>,
    terms: usize,
}

impl Matches {
    /// Room for every item of a run of `items` to match, `terms` terms
    /// each: a run's columns are sized once.
    fn of(items: usize, terms: usize) -> Matches {
        Matches {
            at: Vec::with_capacity(items),
            outcomes: Vec::with_capacity(items * terms),
            terms,
        }
    }

    fn push(&mut self, at: usize, outcomes: &[Outcome]) {
        self.at.push(at);
        self.outcomes.extend_from_slice(outcomes);
    }

    fn len(&self) -> usize {
        self.at.len()
    }

    fn is_empty(&self) -> bool {
        self.at.is_empty()
    }

    /// The `m`th match's terms' outcomes.
    fn outcomes(&self, m: usize) -> &[Outcome] {
        &self.outcomes[m * self.terms..(m + 1) * self.terms]
    }
}

/// Every term of `query` over every item of `corpus` in scope — `at`, its
/// indexes in the corpus's order (C204: the places a scope names, or
/// every item) — then the tree: the matches, each with its terms'
/// outcomes, in the corpus's order, and what an answer counts beside
/// them; `truths` is each item's of `at`, in its order. [`unaged`] and
/// [`indices`] share it, so an index is a place in the order an answer
/// lists.
struct Matching {
    matches: Matches,
    tallies: Vec<[usize; 4]>,
    together: Vec<usize>,
    picked: Vec<bool>,
    carried: Vec<Option<HashMap<String, usize>>>,
    reasons: Vec<UndecidedReason>,
    n_undecided: usize,
    truths: Vec<Truth>,
    part_matched: Vec<usize>,
}

#[cfg(test)]
thread_local! {
    /// How many times this thread has evaluated a query over a corpus
    /// ([`matching`]): what a test counts a places document's
    /// evaluations by (`places.rs`).
    pub(crate) static EVALUATIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// [`Matching`] of `query` over the items at `at`, each run of
/// [`on_runs`] evaluated as one pass evaluates it ([`evaluated`]) and the
/// runs joined in their order ([`Matching::join`]), which gives what one
/// pass over `at` gives, field by field. A scope of no item is one run of
/// nothing, so what comes back has the query's shape. Each value is read
/// as `reading` says (`readings.rs`). Counted once a call on the caller's
/// thread (`EVALUATIONS`).
fn matching(
    corpus: &Corpus,
    query: &Query,
    at: &[usize],
    workers: Option<usize>,
    reading: readings::Reading,
) -> Matching {
    #[cfg(test)]
    EVALUATIONS.with(|n| n.set(n.get() + 1));
    // each worker's readings its own, held over the runs it takes
    // (`readings.rs`)
    let mut runs = on_runs(
        at,
        workers,
        || Readings::new(reading),
        |readings, _, run| evaluated(corpus, query, run, readings),
    );
    if runs.len() < 2 {
        return runs
            .pop()
            .unwrap_or_else(|| evaluated(corpus, query, at, &mut Readings::new(reading)));
    }
    // the joined columns made once, of the runs' sum (`transients.md`, A1)
    let matched = runs.iter().map(|run| run.matches.len()).sum();
    let mut joined = Matching {
        matches: Matches {
            at: Vec::with_capacity(matched),
            outcomes: Vec::with_capacity(matched * query.terms.len()),
            terms: query.terms.len(),
        },
        truths: Vec::with_capacity(at.len()),
        ..evaluated(corpus, query, &[], &mut Readings::new(reading))
    };
    runs.into_iter().for_each(|run| joined.join(run));
    joined
}

/// `each` of the runs of consecutive items `at` is cut into, with where
/// the run starts in `at` and the state its worker made by `state` for
/// the runs it takes, in the runs' order: on `workers` workers, or
/// on as many as [`workers_for`] gives where none is named, `at` cut into
/// [`RUNS_A_WORKER`] runs a worker, none empty ([`runs`]). A scope of no
/// item is one run of nothing.
///
/// - **One worker** is the caller's thread, one run, which spawns nothing.
/// - **More**: the caller and a thread for each other worker, of a scope
///   that ends with this call, each take the next run of the queue until
///   none is left, so a slow core holds up the whole by one short run,
///   never by a share of it. A worker whose thread the system refuses is
///   no panic: the others take its runs. A worker's panic is the
///   caller's, at the join.
///
/// Each run is given its own items alone and handed back in its place,
/// so what comes back is the same however the threads were scheduled.
pub(crate) fn on_runs<S, T: Send>(
    at: &[usize],
    workers: Option<usize>,
    state: impl Fn() -> S + Sync,
    each: impl Fn(&mut S, usize, &[usize]) -> T + Sync,
) -> Vec<T> {
    let workers = workers
        .unwrap_or_else(|| workers_for(at.len()))
        .clamp(1, at.len().max(1));
    if workers == 1 {
        return vec![each(&mut state(), 0, at)];
    }
    let runs: Vec<(usize, &[usize])> = runs(at, workers * RUNS_A_WORKER)
        .into_iter()
        .scan(0, |start, run| {
            let at = *start;
            *start += run.len();
            Some((at, run))
        })
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    // the runs a worker took, each by its place in the queue
    let take = || {
        let mut taken: Vec<(usize, T)> = Vec::new();
        let mut own = state();
        loop {
            let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let Some(&(start, run)) = runs.get(n) else {
                return taken;
            };
            taken.push((n, each(&mut own, start, run)));
        }
    };
    let mut taken = std::thread::scope(|scope| {
        let spawned: Vec<_> = (1..workers)
            .filter_map(|_| {
                std::thread::Builder::new()
                    .name("evaluate".into())
                    .spawn_scoped(scope, take)
                    .ok()
            })
            .collect();
        let mut taken = take();
        for worker in spawned {
            taken.extend(
                worker
                    .join()
                    .unwrap_or_else(|panicked| std::panic::resume_unwind(panicked)),
            );
        }
        taken
    });
    taken.sort_unstable_by_key(|(n, _)| *n);
    taken.into_iter().map(|(_, run)| run).collect()
}

/// How many runs a worker of [`on_runs`] takes from the queue, the
/// scope over: enough that the last run a slow core takes is short
/// beside the whole.
const RUNS_A_WORKER: usize = 8;

/// The fewest items a run is given by [`workers_for`]: a scope of fewer
/// than twice as many is one pass.
const LEAST_RUN: usize = 2048;

/// How many workers evaluate a query over `items` items in scope
/// ([`matching`]): the lesser of what a load decodes that many places on
/// (`kept::workers_for`) and the runs of [`LEAST_RUN`] the items fill,
/// and never under one. Every evaluation takes this but one a test or the
/// measurement gives its own count ([`answer_on`]).
fn workers_for(items: usize) -> usize {
    crate::kept::workers_for(items)
        .min(items / LEAST_RUN)
        .max(1)
}

/// `at` cut into `runs` runs of consecutive items, clamped to one run
/// an item and to one run at least: the first runs one item longer than
/// the rest where the items do not divide evenly, none empty but the one
/// run of a scope of no item.
fn runs(at: &[usize], runs: usize) -> Vec<&[usize]> {
    let runs = runs.clamp(1, at.len().max(1));
    let (each, longer) = (at.len() / runs, at.len() % runs);
    let mut rest = at;
    (0..runs)
        .map(|n| {
            let (run, after) = rest.split_at(each + usize::from(n < longer));
            rest = after;
            run
        })
        .collect()
}

impl Matching {
    /// This run's matching followed by `later`'s, the run after it: what
    /// one pass over both gives. Counts are added; a selector picked
    /// where either picked; each resolved value's items added; the
    /// matches and the truths end to end; a reason kept where none before
    /// it has its kind, so its example is the earliest item; and the
    /// parts counted until the first match, which one pass stops at, so
    /// `later`'s only while this holds no match.
    fn join(&mut self, later: Matching) {
        let Matching {
            matches,
            tallies,
            together,
            picked,
            carried,
            reasons,
            n_undecided,
            truths,
            part_matched,
        } = later;
        if self.matches.is_empty() {
            for (mine, theirs) in self.part_matched.iter_mut().zip(part_matched) {
                *mine += theirs;
            }
        }
        for (mine, theirs) in self.tallies.iter_mut().zip(tallies) {
            for (mine, theirs) in mine.iter_mut().zip(theirs) {
                *mine += theirs;
            }
        }
        for (mine, theirs) in self.together.iter_mut().zip(together) {
            *mine += theirs;
        }
        for (mine, theirs) in self.picked.iter_mut().zip(picked) {
            *mine |= theirs;
        }
        for (mine, theirs) in self.carried.iter_mut().zip(carried) {
            if let (Some(mine), Some(theirs)) = (mine, theirs) {
                for (value, items) in theirs {
                    *mine.entry(value).or_default() += items;
                }
            }
        }
        for reason in reasons {
            if !self
                .reasons
                .iter()
                .any(|r| r.reason.unread == reason.reason.unread)
            {
                self.reasons.push(reason);
            }
        }
        self.n_undecided += n_undecided;
        self.matches.at.extend(matches.at);
        self.matches.outcomes.extend(matches.outcomes);
        self.truths.extend(truths);
    }
}

/// One pass of [`matching`] over a run of `at`: every term of `query`
/// over every item, in the query's order, then the tree.
fn evaluated<'q>(
    corpus: &Corpus,
    query: &'q Query,
    at: &[usize],
    readings: &mut Readings<'q>,
) -> Matching {
    // every term over every item, then the tree
    let n_terms = query.terms.len();
    let mut tallies = vec![[0usize; 4]; n_terms];
    let mut together = vec![0usize; n_terms];
    // whether a group's selector picked any occurrence in the scope: what
    // the zero block means by a selector that resolved to nothing
    let mut picked = vec![false; n_terms];
    let mut carried: Vec<Option<HashMap<String, usize>>> = query
        .terms
        .iter()
        .map(|t| resolves(t).map(|_| HashMap::new()))
        .collect();
    let mut matches = Matches::of(at.len(), n_terms);
    let mut reasons: Vec<UndecidedReason> = Vec::new();
    let mut n_undecided = 0usize;
    let mut outcomes: Vec<Outcome> = Vec::with_capacity(n_terms);
    // each item's outcome at the root, for what an ambiguous clause's
    // other reading would change (C119)
    let mut truths: Vec<Truth> = Vec::with_capacity(at.len());
    // the query's parts — the children of the root, a root that is no and
    // its one part — and how many items each holds on: what a zero answer
    // orders its offers by, counted while nothing has matched
    let parts = eval::parts(&query.bound);
    let mut part_matched = vec![0usize; parts.len()];
    for &at in at {
        let held = corpus.item(at);
        eval::asked(&query.terms, held, readings, &mut outcomes);
        if matches.is_empty() {
            for (n, part) in parts.iter().enumerate() {
                if eval::truth(part, &outcomes) == Truth::True {
                    part_matched[n] += 1;
                }
            }
        }
        for (i, term) in query.terms.iter().enumerate() {
            let outcome = outcomes[i];
            tallies[i][outcome as usize] += 1;
            if let (Atom::Lines(group), Outcome::Failed) = (&term.atom, outcome)
                && eval::together(held, group, readings)
            {
                together[i] += 1;
            }
            if !picked[i]
                && let Atom::Lines(group) | Atom::Sum { group, .. } = &term.atom
            {
                picked[i] = eval::selected_in(held, group, readings).next().is_some();
            }
            if let Some(carried) = &mut carried[i] {
                for value in resolved_values(term, held, outcome, readings) {
                    *carried.entry(value).or_default() += 1;
                }
            }
        }
        let truth = eval::truth(&query.bound, &outcomes);
        truths.push(truth);
        match truth {
            Truth::True => matches.push(at, &outcomes),
            Truth::Undecided => {
                n_undecided += 1;
                // one entry per kind of reason, the first item met its
                // example (V8): the whole list, so the rest can be counted
                let mut blamed = Vec::new();
                eval::blame(&query.bound, &outcomes, &mut blamed);
                for reason in eval::distinct_reasons(&query.terms, &blamed, held) {
                    if !reasons.iter().any(|r| r.reason.unread == reason.unread) {
                        reasons.push(UndecidedReason {
                            reason,
                            example: Example {
                                id: held.id().to_string(),
                                name: label(held),
                            },
                        });
                    }
                }
            }
            Truth::False => {}
        }
    }
    Matching {
        matches,
        tallies,
        together,
        picked,
        carried,
        reasons,
        n_undecided,
        truths,
        part_matched,
    }
}

/// What [`unaged`] and [`indices`] read of a request before any item:
/// the scope checked against the corpus, the query, the view bound and
/// filled, what explain asks, the scope resolved, and the place a
/// continuation starts at, refused across a moved basis.
struct Prepared {
    asking: Asking,
    view: BoundView,
    explained: Option<Explained>,
    typed: String,
    resolved: Scope,
    after: usize,
    /// What the scope's places hold of the corpus, where it names any.
    within: Option<Within>,
}

impl Prepared {
    /// The items in scope, as indexes into the corpus in its order: the
    /// places' (C204), or every item.
    fn at(&self, corpus: &Corpus) -> Vec<usize> {
        match &self.within {
            Some(within) => within.at.clone(),
            None => (0..corpus.len()).collect(),
        }
    }
}

fn prepare(corpus: &Corpus, request: &Request) -> Result<Prepared, SearchError> {
    if request.scope.membership != corpus.membership {
        return Err(SearchError::scope(
            "membership_mismatch",
            format!(
                "this corpus holds {} and the request names membership `{}`",
                match corpus.membership {
                    Membership::Live => "live items",
                    Membership::All => "all items",
                    Membership::Removed => "the removed items alone",
                },
                request.scope.membership.as_str(),
            ),
        ));
    }
    if let Some(realm) = &request.realm()?
        && *realm != corpus.realm
    {
        return Err(SearchError::scope(
            "realm_mismatch",
            format!(
                "this corpus holds `{}` and the request names `{}`",
                corpus.realm.as_str(),
                realm.as_str()
            ),
        ));
    }
    // in the corpus's realm, which a request that names none is answered in
    let Asking {
        query,
        set_aside,
        translation,
    } = request.asked(Some(&corpus.realm))?;
    let view = request.view.shape.bound()?.filled(&query.root)?;
    let explained = view.of(&query)?;
    let typed = set_aside.as_ref().unwrap_or(&query).text();
    let resolved = Scope {
        // the words the request named the account by, else its id (#479):
        // a door that selected this store judged the request's words and
        // named it by the words that pick the account alone in its index,
        // so every route, `next` and offer this hands on runs as its own;
        // a request that names none is filled with the id, which picks it
        // alone, where the name the facts hold may be another's or no one's
        account: Some(
            request
                .scope
                .account
                .clone()
                .unwrap_or_else(|| corpus.basis.account.clone()),
        ),
        realm: Some(corpus.realm.clone()),
        membership: corpus.membership,
        places: placed(corpus, request)?,
    };
    let within = (!resolved.places.is_empty()).then(|| {
        corpus.within(resolved.places.iter().map(|place| {
            corpus.table.number(
                place.realm.as_deref().unwrap_or(corpus.realm.as_str()),
                place.kind.as_str(),
                &place.id,
                place.league.as_deref(),
            )
        }))
    });
    // a continuation is a place in one basis's order: across a change it
    // is refused, both named, and the way on is the request from its start
    let after = match request.place()? {
        Some((_, basis)) if *basis != corpus.basis => {
            let mut start = request.clone();
            start.scope = resolved;
            start.query = QueryInput {
                text: Some(typed),
                tree: None,
                trade: request.query.trade.clone(),
            };
            start.basis = None;
            if let Shape::Rows(rows) = &mut start.view.shape {
                rows.after = None;
            }
            return Err(SearchError::scope(
                "basis_changed",
                format!(
                    "this continues an answer counted at another basis, and its place is no place in this one — {}: ask again from the start",
                    basis.against(&corpus.basis)
                ),
            )
            .offering(vec![(start, "the same request from its start".to_string())]));
        }
        Some((after, _)) => after,
        None => 0,
    };
    Ok(Prepared {
        asking: Asking {
            query,
            set_aside,
            translation,
        },
        view,
        explained,
        typed,
        resolved,
        after,
        within,
    })
}

/// The places a request's scope names, as the answer's scope names them
/// over `corpus` (C204): each refused as [`Request::check`] refuses it,
/// so an answer asked unchecked refuses it the same; under one realm
/// each with no realm of its own, one that names another than the
/// corpus's refused; under all realms each with its realm as the corpus
/// spells it; each once, in the order named.
fn placed(corpus: &Corpus, request: &Request) -> Result<Vec<ScopePlace>, SearchError> {
    let asked = request.realm()?;
    let mut out: Vec<ScopePlace> = Vec::with_capacity(request.scope.places.len());
    for place in &request.scope.places {
        if let Some(fault) = place.fault(asked.as_ref()) {
            return Err(LanguageError::new(crate::error::ErrorKind::Tree, fault).into());
        }
        let named = place.realm.as_deref().map(Realm::parse).transpose()?;
        let realm = match (&corpus.realm, named) {
            (Realm::One(asked), Some(Realm::One(of))) if *asked != of => {
                return Err(SearchError::scope(
                    "realm_mismatch",
                    format!(
                        "this corpus holds `{asked}` and the place `{}` is of `{of}`",
                        place.id
                    ),
                ));
            }
            (Realm::One(_), _) => None,
            (Realm::All, Some(Realm::One(of))) => Some(of),
            (Realm::All, _) => {
                return Err(SearchError::Language(LanguageError::new(
                    crate::error::ErrorKind::Tree,
                    format!(
                        "the place `{}` names no realm, and the search is of all realms: under all realms each place names its own",
                        place.id
                    ),
                )));
            }
        };
        let place = ScopePlace {
            realm,
            ..place.clone()
        };
        out.push(place);
    }
    // each once, the first kept
    let first: Vec<bool> = {
        let mut seen: HashSet<&ScopePlace, Fx> =
            HashSet::with_capacity_and_hasher(out.len(), Fx::default());
        out.iter().map(|place| seen.insert(place)).collect()
    };
    let mut first = first.into_iter();
    out.retain(|_| first.next().unwrap_or(false));
    Ok(out)
}

pub(crate) fn unaged(corpus: &Corpus, request: &Request) -> Result<Answer, SearchError> {
    matched_at(corpus, request).map(|(answer, _)| answer)
}

/// The answer to `request` and where its matches lie: each match's index
/// in the corpus, in the corpus's order, from the one matching the answer
/// counts its total by. The places document tallies its places from
/// these (`places.rs`), so it evaluates the query nowhere else.
pub(crate) fn matched_at(
    corpus: &Corpus,
    request: &Request,
) -> Result<(Answer, Vec<usize>), SearchError> {
    matched_on(corpus, request, None, readings::Reading::Once)
}

/// The answer to `request` evaluated on `workers` workers, honoured down
/// to one item a run and clamped to the items in scope, its ages said at
/// `now` ([`Answer::aged`]): one worker is the one pass, and every count
/// gives the same answer. For the tests and the measurement alone; every
/// other caller is [`answer`], whose count is the crate's own rule.
pub fn answer_on(
    corpus: &Corpus,
    request: &Request,
    workers: usize,
    now: i64,
) -> Result<Answer, SearchError> {
    matched_on(corpus, request, Some(workers), readings::Reading::Once)
        .map(|(answer, _)| answer.aged(now))
}

/// The answer to `request` with every value read afresh wherever an item
/// has it (`readings.rs`), on the crate's own count of workers, its ages
/// said at `now`: what the crate's answer is held to, whole. For the tests
/// and the measurement alone; every other caller is [`answer`].
pub fn answer_afresh(corpus: &Corpus, request: &Request, now: i64) -> Result<Answer, SearchError> {
    matched_on(corpus, request, None, readings::Reading::Afresh).map(|(answer, _)| answer.aged(now))
}

/// [`matched_at`] on `workers` workers, the rule's where none is named
/// ([`matching`]), each value read as `reading` says.
fn matched_on(
    corpus: &Corpus,
    request: &Request,
    workers: Option<usize>,
    reading: readings::Reading,
) -> Result<(Answer, Vec<usize>), SearchError> {
    let prepared = prepare(corpus, request)?;
    let scope = prepared.at(corpus);
    let Prepared {
        asking:
            Asking {
                query,
                set_aside,
                translation,
            },
        view,
        explained,
        typed,
        resolved,
        after,
        within,
    } = prepared;

    let router = Router {
        scope: &resolved,
        root: &query.root,
    };
    let count = |n: usize, node: Option<&Node>| router.count(n, node);

    let Matching {
        matches,
        tallies,
        together,
        picked,
        mut carried,
        reasons,
        n_undecided,
        truths,
        part_matched,
    } = matching(corpus, &query, &scope, workers, reading);
    let view = view.stacked(|key| {
        matches.at.iter().any(|at| {
            matches!(
                eval::scalar(key, corpus.item(*at), &mut Readings::afresh()),
                Scalar::Value(_)
            )
        })
    })?;

    let terms: Vec<TermOut> = query
        .terms
        .iter()
        .enumerate()
        .map(|(i, term)| {
            let routes = routes(term);
            let tally = tallies[i];
            TermOut {
                removed: match &term.atom {
                    Atom::Id(id) if tally[Outcome::Matched as usize] == 0 => {
                        corpus.gone.get(id).map(|left| Removed {
                            what: match left.kind.as_str() {
                                "item" => "item",
                                "stash" => "tab",
                                _ => "character",
                            },
                            removed_at: left.removed_at,
                            removed_at_age: None,
                            route: (corpus.membership == Membership::Live).then(|| {
                                let mut route = router.route(&term.node, None);
                                route.request.scope.membership = Membership::All;
                                route
                            }),
                        })
                    }
                    _ => None,
                },
                path: term.path.clone(),
                term: print::print(&term.node),
                matched: count(tally[Outcome::Matched as usize], Some(&term.node)),
                failed: count(tally[Outcome::Failed as usize], routes.failed.as_ref()),
                lacked: count(tally[Outcome::Lacked as usize], routes.lacked.as_ref()),
                undecided: count(tally[Outcome::Undecided as usize], Some(&routes.undecided)),
                together: routes.together.as_ref().map(|(node, lower)| Together {
                    count: count(together[i], Some(node)),
                    slot: lower.slot.clone(),
                    bound: eval::number_json(lower.bound.as_f64()),
                }),
                resolved: carried[i]
                    .take()
                    .filter(|carried| !exact_only(term) || carried.len() > 1)
                    .zip(resolves(term))
                    .map(|(carried, of)| {
                        let mut values: Vec<Carried> = carried
                            .into_iter()
                            .map(|(value, items)| Carried { value, items })
                            .collect();
                        values.sort_by(|a, b| {
                            b.items.cmp(&a.items).then_with(|| a.value.cmp(&b.value))
                        });
                        // every pick of a category term is printed: the
                        // ids are a closed set, and no count lists the rest
                        let whole = matches!(
                            &term.atom,
                            Atom::Closed {
                                thing: Thing::Category,
                                ..
                            }
                        );
                        let (values, more) = bounded(values, None, whole);
                        let rest = (more > 0)
                            .then(|| rest_of(term))
                            .flatten()
                            .map(|(node, key)| router.continuation(&node, key));
                        Resolved {
                            of,
                            values,
                            more,
                            rest,
                        }
                    }),
            }
        })
        .collect();

    // the empty query has no term for `undecided( … )` to ask about, and
    // nothing on an item can leave it open
    let root_undecided = (!is_empty(&query.root))
        .then(|| Node::Undecided(Probe::Term(Box::new(query.root.clone()))));
    let (reasons, reasons_left_out) = bounded(reasons, None, false);
    let at = &matches.at;
    let (places, span) = subject(corpus, at);
    let total = Total {
        matched: matches.len(),
        places,
        span,
        undecided: count(n_undecided, root_undecided.as_ref()),
        undecided_reasons: reasons,
        reasons_left_out,
    };

    // the view: counts of the matches, or the rows — the order, then the
    // limit
    let counted = counts::Matches {
        corpus,
        at,
        scope: &scope,
        router: &router,
        workers,
    };
    let (sort, desc, limit, asked, fields, values) = match &view {
        BoundView::Rows {
            sort,
            desc,
            limit,
            asked,
            fields,
            values,
            ..
        } => (
            sort.as_ref(),
            *desc,
            *limit,
            *asked,
            fields.as_slice(),
            values.as_slice(),
        ),
        // a count shows no rows (AQ1), and explain none
        BoundView::Counts(_) | BoundView::Cross(_) | BoundView::Explain(_) => {
            (None, false, 0, None, &[][..], &[][..])
        }
    };
    let icon = fields.contains(&RowField::Icon);
    // a row's item is made by `show`'s one maker from the held item
    let categories = match fields.contains(&RowField::Item) {
        true => Some(crate::corpus::category_tables()?),
        false => None,
    };
    // an answer that lists no row orders none: explain's forced counts
    // ask with a limit of nothing
    let order = ordered(
        corpus,
        &matches.at,
        sort.filter(|_| limit > 0).map(|(_, key)| key),
        desc,
    );
    let rows: Vec<Row> = order
        .iter()
        .skip(after)
        .take(limit)
        .map(|&m| {
            let outcomes = matches.outcomes(m);
            let held = corpus.item(matches.at[m]);
            // a row is printed: the item as a document
            let item = held.document();
            let mut touched = Vec::new();
            eval::touched(&query.bound, outcomes, true, &mut touched);
            Row {
                id: item.facts.id.clone(),
                name: item.name.clone(),
                typeline: item.typeline.clone(),
                base: item.base.clone(),
                rarity: item.rarity.clone(),
                icon: icon.then(|| item.icon.clone()),
                place: held.place().made(),
                removed_at: item.facts.removed_at,
                removed_at_age: None,
                site: held.site().word(),
                site_undecided: held.site().unread().map(|u| u.problem.clone()),
                matched: touched
                    .into_iter()
                    .map(|i| {
                        let term = &query.terms[i];
                        let (shows, left_out) = eval::evidence(&query.terms, term, held, outcomes);
                        Touched {
                            path: term.path.clone(),
                            shows,
                            left_out,
                        }
                    })
                    .filter(|t| !t.shows.is_empty())
                    .collect(),
                values: values
                    .iter()
                    .map(|(_, key)| Valued::of(key, held))
                    .collect(),
                order_status: match sort {
                    Some((_, Order::Word(word))) if word.unread(held) => Some(INCOMPLETE),
                    _ => None,
                },
                shown: categories.map(|tables| crate::show::ShownItem::of(held, tables)),
            }
        })
        .collect();

    // explain shows counts in place of rows, a zero among them: the zero
    // block is the other views'
    let zero = (total.matched == 0 && explained.is_none()).then(|| {
        let resolved_to_nothing: Vec<Nothing> = query
            .terms
            .iter()
            .enumerate()
            .filter_map(|(i, term)| {
                nothing(
                    corpus,
                    &scope,
                    term,
                    picked[i],
                    tallies[i][Outcome::Matched as usize],
                )
            })
            .collect();
        let suggested = resolved_to_nothing
            .iter()
            .any(|n| !n.suggestions.is_empty());
        Zero {
            resolved_to_nothing,
            said: if suggested { SUGGESTED_SAID } else { S107 },
            undecided: count(n_undecided, root_undecided.as_ref()),
            offers: offers(&router, &query, &part_matched, request),
        }
    });
    let left_out = total.matched.saturating_sub(after + rows.len());
    let view = match &view {
        BoundView::Rows {
            place_order,
            named,
            values_left_out,
            values_from_query,
            sort_joined,
            ..
        } => ViewOut::Rows(Box::new(RowsOut {
            limit,
            limit_asked: asked,
            returned: rows.len(),
            after,
            left_out,
            // a limit of nothing returns nothing from any place: the way
            // on is a larger limit, never a continuation that stands still
            next: (left_out > 0 && limit > 0).then(|| {
                let request = Request {
                    scope: resolved.clone(),
                    query: QueryInput {
                        text: Some(typed.clone()),
                        tree: None,
                        trade: request.query.trade.clone(),
                    },
                    // a continuation goes on as the answer it continues:
                    // the routes asked of it too. It names the order it
                    // continues (C100) by what its request named — a sort,
                    // `none`, values — and, for the values the request left
                    // to the query, by the query itself: they are a
                    // function of the canonical query, the build and the
                    // matches (`values.rs`), which the basis fixes (C98)
                    view: View {
                        shape: Shape::Rows(Rows {
                            limit: Some(limit),
                            sort: match *place_order {
                                true => Some(PLACE_ORDER.to_string()),
                                false => sort.map(|(text, _)| text.clone()),
                            },
                            desc: named.sort && desc,
                            // the values named, without the sort that joined
                            // them: it joins them again
                            values: match named.values {
                                true => values[..values.len() - usize::from(*sort_joined)]
                                    .iter()
                                    .map(|(text, _)| text.clone())
                                    .collect(),
                                false => Vec::new(),
                            },
                            after: Some(after + rows.len()),
                            fields: fields.to_vec(),
                        }),
                        routes: request.view.routes,
                    },
                    context: request.context,
                    basis: Some(corpus.basis.clone()),
                };
                Next { request }
            }),
            sort: match *place_order {
                true => Some(PLACE_ORDER.to_string()),
                false => sort.map(|(text, _)| text.clone()),
            },
            desc,
            values: values.iter().map(|(text, _)| text.clone()).collect(),
            values_from_query: *values_from_query,
            values_left_out: *values_left_out,
            fields: fields.to_vec(),
        })),
        BoundView::Counts(bound) => ViewOut::Counts(counts::tables(bound, &counted)),
        BoundView::Cross(bound) => ViewOut::Cross(counts::crossed(bound, &counted)),
        BoundView::Explain(_) => {
            let Some(Explained {
                node,
                forced: [forced_true, forced_false],
            }) = explained
            else {
                // `BoundView::of` gives an explain view its node or its error
                return Err(SearchError::Language(LanguageError::new(
                    crate::error::ErrorKind::NoSuchPath,
                    "the explained node was not resolved",
                )));
            };
            ViewOut::Explain(Box::new(ExplainOut {
                path: node.path,
                node: node.text,
                given: Given {
                    matched: total.matched,
                    undecided: total.undecided.count,
                },
                forced_true: forced(corpus, &router, request, forced_true)?,
                forced_false: forced(corpus, &router, request, forced_false)?,
            }))
        }
    };
    // the site's search is the typed query's: its report stands with it,
    // and what each ambiguous clause's other reading would change, where
    // that search is the query run (C119)
    let mut trade = translation.map(|t| TradeOut::of(t, &corpus.realm));
    if let (Some(report), None) = (&mut trade, &set_aside) {
        for clause in &mut report.clauses {
            if let Some(reading) = &clause.reading {
                clause.other = Some(stake(
                    corpus,
                    &scope,
                    &router,
                    &query.root,
                    &truths,
                    reading,
                )?);
            }
        }
    }
    let (trade, set_aside_trade) = match set_aside {
        Some(_) => (None, trade),
        None => (trade, None),
    };
    // the lists the query reads: the league it fixes and the characters',
    // else the realm's — the age the scope line says (C118)
    let tree = json::to_json(&query.root);
    let tables = crate::corpus::class_table()?;
    // under places, the places' own coverage and listing age alone: what
    // the query names reads no list of a place outside them (C204)
    let coverage = match &within {
        Some(within) => corpus.coverage_of(within),
        None => {
            let mut coverage = corpus.coverage.clone();
            if let Some(seen) = fixed_league(&tree).and_then(|league| corpus.list_seen_in(league)) {
                coverage.span.list_seen = Some(seen);
            }
            coverage
        }
    };
    let mut answer = Answer {
        before: None,
        snapshot_at_age: None,
        before_snapshot_at_age: None,
        query: QueryOut {
            text: query.text(),
            tree,
            trade,
        },
        set_aside: set_aside.map(|typed| QueryOut {
            text: typed.text(),
            tree: json::to_json(&typed.root),
            trade: set_aside_trade,
        }),
        scope: ScopeOut {
            account: Account {
                uuid: corpus.basis.account.clone(),
                name: corpus.account_name.clone(),
                selector: request.scope.account.clone(),
            },
            realm: corpus.realm.clone(),
            membership: corpus.membership,
            realm_not_held: match &corpus.realm {
                Realm::One(realm) => !corpus.coverage.realms_held.contains(realm),
                Realm::All => false,
            },
            places_not_held: resolved
                .places
                .iter()
                .zip(within.iter().flat_map(|w| w.held.iter()))
                .filter(|(_, held)| !**held)
                .map(|(place, _)| place.clone())
                .collect(),
            places: resolved.places,
            tables_game: tables.game().to_string(),
            store_games: corpus
                .games
                .iter()
                .filter(|g| tables.realms().contains(&g.realm))
                .map(|g| StoreGame {
                    realm: g.realm.clone(),
                    version: g.version.clone(),
                    fetched_at: g.fetched_at,
                    fetched_at_age: None,
                })
                .collect(),
            coverage,
        },
        basis: corpus.basis.clone(),
        terms,
        total,
        view,
        rows,
        zero,
    };
    if !request.view.routes {
        answer.shed_routes();
    }
    Ok((answer, matches.at))
}

/// What an ambiguous clause's other reading would change (C119): the
/// query with the conjunct it stands in for replaced by it, asked of
/// every item by the one evaluator; an item it matches that the query as
/// run fails is one it adds, one the query matches that it fails one it
/// drops. Each count's route is the query with that conjunct replaced by
/// what tells the two apart — the reading and not the conjunct, or the
/// conjunct and not the reading, the shared part said once where the
/// reading writes the conjunct inside it — which returns exactly the
/// members counted (invariant 4).
fn stake(
    corpus: &Corpus,
    scope: &[usize],
    router: &Router<'_>,
    root: &Node,
    truths: &[Truth],
    reading: &Reading,
) -> Result<Stake, SearchError> {
    let defect = |what: &str| {
        SearchError::Language(LanguageError::new(
            crate::error::ErrorKind::Trade,
            format!("the other reading `{}` stands in for {what}", reading.text),
        ))
    };
    let conjunct = conjunct_at(root, &reading.path)
        .ok_or_else(|| defect(&format!("`{}`, no conjunct of the query", reading.path)))?;
    let other = bind::bind(&replaced(root, &reading.path, vec![reading.node.clone()]))?;
    let (mut adds, mut drops) = (0usize, 0usize);
    let mut outcomes = Vec::with_capacity(other.terms.len());
    for (held, truth) in scope.iter().map(|at| corpus.item(*at)).zip(truths) {
        eval::asked(&other.terms, held, &mut Readings::afresh(), &mut outcomes);
        match (eval::truth(&other.bound, &outcomes), truth) {
            (Truth::True, Truth::False) => adds += 1,
            (Truth::False, Truth::True) => drops += 1,
            _ => {}
        }
    }
    let (added, dropped) = parted(conjunct, &reading.node);
    let route = |n: usize, part: Option<Vec<Node>>| match part {
        Some(part) => router.count(n, Some(&replaced(root, &reading.path, part))),
        None => router.count(n, None),
    };
    Ok(Stake {
        reading: reading.text.clone(),
        adds: route(adds, added),
        drops: route(drops, dropped),
    })
}

/// The conjunct of the query at a path: the root's child, or the root
/// itself, `""` or the one path a root that is no and has.
fn conjunct_at<'a>(root: &'a Node, path: &str) -> Option<&'a Node> {
    match root {
        _ if path.is_empty() => Some(root),
        Node::All(children) => children.get(path.parse::<usize>().ok()?),
        other => (path == crate::tree::child_path("", 0)).then_some(other),
    }
}

/// The query with the conjunct at a path replaced by the nodes given,
/// each a conjunct in its place (invariant 7: the grouping alone moves).
fn replaced(root: &Node, path: &str, with: Vec<Node>) -> Node {
    let one = |mut with: Vec<Node>| match with.len() {
        1 => with.remove(0),
        _ => Node::All(with),
    };
    match root {
        Node::All(children) if !path.is_empty() => {
            let at = path.parse::<usize>().unwrap_or(usize::MAX);
            Node::All(
                children
                    .iter()
                    .enumerate()
                    .flat_map(|(n, child)| match n == at {
                        true => with.clone(),
                        false => vec![child.clone()],
                    })
                    .collect(),
            )
        }
        _ => one(with),
    }
}

/// What tells a conjunct and its other reading apart, as the conjuncts
/// that stand in for it: the items the reading adds, then those it drops;
/// none where the reading cannot change it that way — a reading that is
/// the conjunct or more adds alone, one that is the conjunct and more
/// drops alone, and the shared conjunct is said once.
fn parted(conjunct: &Node, reading: &Node) -> (Option<Vec<Node>>, Option<Vec<Node>>) {
    let not = |n: &Node| match n {
        Node::Not(inner) => (**inner).clone(),
        other => Node::Not(Box::new(other.clone())),
    };
    let rest = |members: &[Node], or: bool| {
        let mut rest: Vec<Node> = members.iter().filter(|m| *m != conjunct).cloned().collect();
        match (rest.len(), or) {
            (1, _) => rest.remove(0),
            (_, true) => Node::Any(rest),
            (_, false) => Node::All(rest),
        }
    };
    match reading {
        Node::Any(members) if members.contains(conjunct) => {
            (Some(vec![rest(members, true), not(conjunct)]), None)
        }
        Node::All(members) if members.contains(conjunct) => (
            None,
            Some(vec![conjunct.clone(), not(&rest(members, false))]),
        ),
        _ => (
            Some(vec![reading.clone(), not(conjunct)]),
            Some(vec![conjunct.clone(), not(reading)]),
        ),
    }
}

/// The root's counts of a transformed query: the query bound and answered
/// as any query is, by the one evaluator — this function asks it as the
/// request it is, and reads its total (the module doc, "Explain is a view").
fn forced(
    corpus: &Corpus,
    router: &Router<'_>,
    request: &Request,
    transformed: Node,
) -> Result<Forced, SearchError> {
    let tree = json::to_json(&transformed);
    let asked = unaged(
        corpus,
        &Request {
            scope: request.scope.clone(),
            query: QueryInput {
                text: None,
                tree: Some(tree.clone()),
                trade: None,
            },
            view: Shape::Rows(Rows {
                limit: Some(0),
                ..Rows::default()
            })
            .into(),
            context: Context::Matches,
            basis: None,
        },
    )?;
    let undecided = Node::Undecided(Probe::Term(Box::new(transformed.clone())));
    Ok(Forced {
        query: QueryOut {
            text: print::print(&transformed),
            tree,
            trade: None,
        },
        matched: router.count(asked.total.matched, Some(&transformed)),
        undecided: router.count(asked.total.undecided.count, Some(&undecided)),
    })
}

/// What a zero answer offers (the module doc): explain of each part, in
/// the order of what each matched and then of its path, cut after the
/// order; then the corpus context beside the view the request had —
/// rows, where it had explain, which the empty query has no path for.
fn offers(router: &Router<'_>, query: &Query, part_matched: &[usize], request: &Request) -> Offers {
    let nodes: Vec<&Node> = match &query.root {
        Node::All(children) => children.iter().collect(),
        root => vec![root],
    };
    let mut parts: Vec<(usize, usize, &Node)> = nodes
        .into_iter()
        .enumerate()
        .map(|(n, node)| (part_matched.get(n).copied().unwrap_or(0), n, node))
        .collect();
    parts.sort_by_key(|(matched, n, _)| (*matched, *n));
    let (parts, explain_left_out) = bounded(parts, None, false);
    Offers {
        explain: parts
            .into_iter()
            .map(|(_, n, node)| {
                let path = crate::tree::child_path("", n);
                ExplainOffer {
                    node: print::print(node),
                    request: router.request(
                        router.root,
                        None,
                        Shape::Explain(Explain { path: path.clone() }).into(),
                        Context::Matches,
                    ),
                    path,
                }
            })
            .collect(),
        explain_left_out,
        context: (!is_empty(&query.root)).then(|| Offer {
            request: router.request(
                router.root,
                None,
                View {
                    shape: match &request.view.shape {
                        Shape::Explain(_) => Shape::default(),
                        // a place is a place in the answer continued, never
                        // in the corpus's
                        Shape::Rows(rows) => Shape::Rows(Rows {
                            after: None,
                            ..rows.clone()
                        }),
                        shape => shape.clone(),
                    },
                    routes: request.view.routes,
                },
                Context::Corpus,
            ),
        }),
    }
}

/// What an item is called where a whole row is too much.
fn label(held: ItemRef<'_>) -> Option<String> {
    match (held.body().name(), held.body().typeline()) {
        (Some(name), Some(typeline)) => Some(format!("{name} {typeline}")),
        (name, typeline) => name.or(typeline).map(str::to_string),
    }
}

// ---- routes ------------------------------------------------------------------------------------------

/// The one maker of a route (invariant 4): a request over the answer's
/// scope. The basis it was counted at is the answer's, stated once.
pub(crate) struct Router<'a> {
    scope: &'a Scope,
    /// The query answered: what a bucket's route is a request under.
    root: &'a Node,
}

impl Router<'_> {
    /// A request over the answer's scope: what a route carries, and what
    /// a zero answer offers.
    fn request(&self, node: &Node, realm: Option<&str>, view: View, context: Context) -> Request {
        let mut scope = self.scope.clone();
        if let Some(realm) = realm {
            // a count of one realm's under all realms: that realm's
            // places, each in the realm the request now names (C204)
            if scope.realm == Some(Realm::All) {
                scope.places = scope
                    .places
                    .into_iter()
                    .filter(|place| place.realm.as_deref() == Some(realm))
                    .map(|place| ScopePlace {
                        realm: None,
                        ..place
                    })
                    .collect();
            }
            scope.realm = Some(Realm::One(realm.to_string()));
        }
        Request {
            scope,
            query: QueryInput {
                text: Some(print::print(node)),
                tree: None,
                trade: None,
            },
            view,
            context,
            basis: None,
        }
    }

    fn route(&self, node: &Node, realm: Option<&str>) -> Route {
        Route {
            denominator: "scope",
            request: self.request(node, realm, View::default(), Context::Matches),
        }
    }

    /// The count of `node`'s matches by `key`, over the scope.
    fn continuation(&self, node: &Node, key: String) -> Route {
        let mut route = self.route(node, None);
        route.request.view = View::from(Shape::Counts(Counts {
            keys: vec![key],
            sum: None,
            limit: None,
        }));
        route
    }

    /// A count over the scope, with its route when it is not zero.
    pub(crate) fn count(&self, n: usize, node: Option<&Node>) -> Count {
        Count {
            count: n,
            route: node.filter(|_| n > 0).map(|node| self.route(node, None)),
        }
    }

    /// A count of the answer's matches: its route is the query and the
    /// terms that select it — the old query, parenthesised, and new terms
    /// (C91) — never a fragment, and under one realm where a vocabulary row
    /// is one realm's (C97).
    pub(crate) fn under(&self, n: usize, terms: Vec<Node>, realm: Option<&str>) -> Count {
        let mut all = match self.root {
            Node::All(children) if children.is_empty() => Vec::new(),
            root => vec![root.clone()],
        };
        all.extend(terms);
        let node = if all.len() == 1 {
            all.remove(0)
        } else {
            Node::All(all)
        };
        Count {
            count: n,
            route: (n > 0).then(|| self.route(&node, realm)),
        }
    }
}

struct Routes {
    failed: Option<Node>,
    lacked: Option<Node>,
    undecided: Node,
    together: Option<(Node, group::LowerBound)>,
}

fn not(node: Node) -> Node {
    Node::Not(Box::new(node))
}

fn routes(term: &Term) -> Routes {
    let node = term.node.clone();
    let undecided = Node::Undecided(Probe::Term(Box::new(node.clone())));
    let (failed, lacked, together) = match (&term.atom, &term.node) {
        (Atom::Lines(group), _) if group.selects_only => (None, Some(not(node.clone())), None),
        (Atom::Lines(group), _) => {
            let selected = Node::Members {
                of: Collection::Lines,
                where_: Box::new(group.selector_tree.clone()),
            };
            // a selector that asks a flag may be open on an occurrence whose
            // flags are unread: such an item did not lack the line, so the
            // failed route admits it, and stays as short as the worked example's
            // wherever no flag is asked
            let picked = if group.selector_asks_a_flag {
                Node::Any(vec![
                    selected.clone(),
                    Node::Undecided(Probe::Term(Box::new(selected.clone()))),
                ])
            } else {
                selected.clone()
            };
            let failed = Node::All(vec![picked, not(node.clone())]);
            let together = group.together.clone().map(|lower| {
                let sum = Node::Compare {
                    value: ValueRef::Sum {
                        lines: Box::new(group.selector_tree.clone()),
                        slot: lower.slot.clone(),
                    },
                    op: lower.op,
                    rhs: Value::Number(lower.bound),
                };
                (
                    Node::All(vec![selected.clone(), not(node.clone()), sum]),
                    lower,
                )
            });
            (Some(failed), Some(not(selected)), together)
        }
        (Atom::Has(_) | Atom::HasComputed(_), _) => (None, Some(not(node.clone())), None),
        // a category term failed on an item that has a category or whose
        // category is open (`category.rs`): what it lacked is `-has:` alone
        (
            Atom::Closed {
                thing: Thing::Category,
                ..
            },
            Node::Test { field, .. },
        ) => {
            let has = Node::Has(field.clone());
            let had_or_open = Node::Any(vec![
                has.clone(),
                Node::Undecided(Probe::Thing(ValueRef::Field(field.clone()))),
            ]);
            (
                Some(Node::All(vec![had_or_open, not(node.clone())])),
                Some(not(has)),
                None,
            )
        }
        // a class never lacks (`class.rs`), and `has:class` is open on an
        // item whose base is under several classes while `class:X` on it
        // may be false: the failed route is the not alone
        (
            Atom::Closed {
                thing: Thing::Class,
                ..
            },
            _,
        ) => (Some(not(node.clone())), None, None),
        // a link group's member is one of the item's link groups: an item
        // with none lacks it
        (Atom::Links(_), _) => {
            let has = Node::Has("links".to_string());
            (
                Some(Node::All(vec![has.clone(), not(node.clone())])),
                Some(not(has)),
                None,
            )
        }
        // a computed value lacked is `-has:` of it: a derived field (T2),
        // a total of nothing (C94) — of the value, never of a number of
        // it: `has:` takes no slot word, and a ranged total asked by one
        // is lacked where the total is (J31)
        (Atom::Pseudo { name, slot, .. }, _) => {
            let whole = slot
                .as_deref()
                .and_then(|slot| name.strip_suffix(slot)?.strip_suffix('.'))
                .unwrap_or(name);
            let has = Node::Has(whole.to_string());
            (
                Some(Node::All(vec![has.clone(), not(node.clone())])),
                Some(not(has)),
                None,
            )
        }
        // a sum of several values (C215) is had where a term is, each as
        // its own route asks it, and lacked where none is; a term that is
        // never lacked — a line's sum, which sums nothing to zero — leaves
        // the sum never lacked
        (
            Atom::Scalar { .. },
            Node::Compare {
                value: ValueRef::WeighedSum(terms),
                ..
            },
        ) => match had(terms) {
            Some(has) => (
                Some(Node::All(vec![has.clone(), not(node.clone())])),
                Some(not(has)),
                None,
            ),
            None => (Some(not(node.clone())), None, None),
        },
        (
            Atom::Text { thing, .. } | Atom::Closed { thing, .. } | Atom::Number { thing, .. },
            Node::Test { field, .. },
        ) if *thing != Thing::Text => {
            let has = Node::Has(field.clone());
            (
                Some(Node::All(vec![has.clone(), not(node.clone())])),
                Some(not(has)),
                None,
            )
        }
        _ => (Some(not(node.clone())), None, None),
    };
    Routes {
        failed,
        lacked,
        undecided,
        together,
    }
}

/// Whether an item has a sum of several values, as a query: `has:` of
/// each term that is a field or a computed value — of the value, never a
/// number of it, as a computed value's own route asks — or of each term of
/// a sum inside it, any of them; none where a term is a line's sum.
fn had(terms: &[crate::tree::Weighed]) -> Option<Node> {
    let mut each = terms
        .iter()
        .map(|term| match &term.value {
            ValueRef::Field(name) => Some(Node::Has(name.clone())),
            ValueRef::Pseudo { name, .. } => Some(Node::Has(format!("pseudo.{name}"))),
            ValueRef::WeighedSum(inner) => had(inner),
            ValueRef::Sum { .. } | ValueRef::Projection { .. } => None,
        })
        .collect::<Option<Vec<Node>>>()?;
    Some(match each.len() {
        1 => each.remove(0),
        _ => Node::Any(each),
    })
}

// ---- what a selector resolved to ------------------------------------------------------------

/// What a term's `:` or `~` selector ranges over, when it has one: a
/// field, or the templates of a line's group — a `sum`'s group too.
/// Whether every template test of the term's group is a quoted `"T"`. Such
/// a term resolves to itself and lists nothing — unless it found more than
/// one spelling, which any-case `=` can (six pairs of the census's
/// templates differ only by capitals), and then it says so.
fn exact_only(term: &Term) -> bool {
    match &term.atom {
        Atom::Lines(group) | Atom::Sum { group, .. } => group.quoted_only(),
        _ => false,
    }
}

fn resolves(term: &Term) -> Option<String> {
    // a quoted template resolves too: `=` is any-case, and GGG has
    // spelled some lines two ways (`exact_only`, above)
    if let Atom::Lines(group) | Atom::Sum { group, .. } = &term.atom {
        return group.names_a_template().then(|| "template".to_string());
    }
    match &term.node {
        Node::Test {
            field,
            op: Op::Contains | Op::Match,
            ..
        } if !matches!(
            &term.atom,
            Atom::Text {
                thing: Thing::Text,
                ..
            } | Atom::Id(_)
        ) =>
        {
            Some(field.clone())
        }
        _ => None,
    }
}

/// The count that lists everything a term's selector resolved to: the
/// term alone — a group's selector alone — counted by its field, or the
/// vocabulary narrowed by the group's one template test. None for `tab`
/// (E1: counted by the tab, resolved to names) and for a group whose
/// selector is more than one template test.
fn rest_of(term: &Term) -> Option<(Node, String)> {
    match &term.atom {
        Atom::Lines(group) | Atom::Sum { group, .. } => {
            let (op, text) = group.sole_template_test()?;
            let key = match op {
                Op::Match => format!("line~{text}"),
                _ => format!("line:{text}"),
            };
            Some((
                Node::Members {
                    of: Collection::Lines,
                    where_: Box::new(group.selector_tree.clone()),
                },
                key,
            ))
        }
        // no count lists every id a category term picked: a count by
        // category lists an item under its most specific id alone
        Atom::Closed {
            thing: Thing::Category,
            ..
        } => None,
        Atom::Text { thing, .. } | Atom::Closed { thing, .. } if *thing != Thing::Tab => {
            match &term.node {
                Node::Test { field, .. } => Some((term.node.clone(), field.clone())),
                _ => None,
            }
        }
        _ => None,
    }
}

/// What the term's selector resolved to on this item. A group's is what
/// its selector picks, whatever its comparisons then make of it: `20%
/// to Fire Resistance` is a line `template:resistance arg1>=60` resolved
/// to, and its value failed — by its whole text, or by the name a quoted
/// template found it by, a row's among them (`Group::resolved`). A
/// field's is the value that matched.
fn resolved_values<'q>(
    term: &'q Term,
    held: ItemRef<'_>,
    outcome: Outcome,
    readings: &mut Readings<'q>,
) -> Vec<String> {
    let mut values: Vec<String> = match &term.atom {
        Atom::Lines(group) | Atom::Sum { group, .. } => eval::selected_in(held, group, readings)
            .flat_map(|l| group.resolved(l))
            .map(str::to_string)
            .collect(),
        Atom::Text { thing, test } if outcome == Outcome::Matched => eval::texts(held, *thing)
            .into_iter()
            .filter(|v| test.holds(v))
            .map(str::to_string)
            .collect(),
        // the picked ids that hold on the item (`category.rs`)
        Atom::Closed {
            thing: Thing::Category,
            ids,
            ..
        } if outcome == Outcome::Matched => crate::category::tables()
            .map(|tables| tables.holding(held.category(), *ids))
            .unwrap_or_default()
            .into_iter()
            .map(str::to_string)
            .collect(),
        // what the closed set's selector picked of the item's values — an
        // item that is each of two classes carries one the term did not
        // pick (`class.rs`)
        Atom::Closed { thing, values, .. } if outcome == Outcome::Matched => {
            eval::texts(held, *thing)
                .into_iter()
                .filter(|v| values.iter().any(|legal| legal.eq_ignore_ascii_case(v)))
                .map(str::to_string)
                .collect()
        }
        _ => Vec::new(),
    };
    values.sort();
    values.dedup();
    values
}

// ---- a selector nothing carries ------------------------------------------------------------------

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 3)
        .map(str::to_lowercase)
        .collect()
}

/// A term whose selector nothing in scope carries, with the values
/// sharing its words. Exact execution, tolerant suggestion: nothing here
/// is matched for the author (S107). A group is read as the rest of the
/// answer reads it — by its bound selector, a `sum`'s too — so one that
/// picked any occurrence resolved to something, whatever a template test
/// inside it would find alone; a field's term carried nothing when no item
/// matched it. A pattern that resolved to nothing is listed like any other
/// and has no words to suggest by.
fn nothing(
    corpus: &Corpus,
    scope: &[usize],
    term: &Term,
    picked: bool,
    matched: usize,
) -> Option<Nothing> {
    let in_scope = || scope.iter().map(|at| corpus.item(*at));
    // what the selector ranges over; the words a suggestion is scored
    // against, which a pattern has none of and is listed all the same; and
    // the field its values are read from, a group's being its templates
    let (of, wanted, thing): (String, Option<String>, Option<Thing>) =
        match (&term.node, &term.atom) {
            (_, Atom::Lines(group) | Atom::Sum { group, .. })
                if !picked && group.names_a_template() =>
            {
                ("template".to_string(), group.wanted(), None)
            }
            (
                Node::Test {
                    field, op, value, ..
                },
                Atom::Text { thing, .. },
            ) if *thing != Thing::Text && matched == 0 => {
                let wanted = match (op, value) {
                    (Op::Contains | Op::Eq, Value::Text(wanted)) => Some(wanted.clone()),
                    _ => None,
                };
                (field.clone(), wanted, Some(*thing))
            }
            // a closed set's `:` or `~` picks among legal values, and the
            // answer says what it resolved to: nothing, here
            (
                Node::Test {
                    field,
                    op: Op::Contains | Op::Match,
                    ..
                },
                Atom::Closed { thing, .. },
            ) if matched == 0 => (field.clone(), None, Some(*thing)),
            // an id is whole, and one that matched nothing says so:
            // no value shares words with it
            (_, Atom::Id(_)) if matched == 0 => {
                return Some(Nothing {
                    path: term.path.clone(),
                    term: print::print(&term.node),
                    of: "id".to_string(),
                    suggestions: Vec::new(),
                    // an id that left is whole, and the term says where
                    note: match &term.atom {
                        Atom::Id(id) if corpus.gone.contains_key(id) => None,
                        _ => Some(ID_WHOLE),
                    },
                });
            }
            _ => return None,
        };
    let values_of = |held: ItemRef<'_>| -> Vec<String> {
        let mut values: Vec<String> = match thing {
            Some(thing) => eval::texts(held, thing)
                .into_iter()
                .map(str::to_string)
                .collect(),
            None => held
                .body()
                .lines()
                .map(|l| l.template().to_string())
                .collect(),
        };
        values.sort_unstable();
        values.dedup();
        values
    };
    let mut suggestions: Vec<Suggestion> = Vec::new();
    if let Some(wanted) = wanted {
        let mut carried: HashMap<String, usize> = HashMap::new();
        for held in in_scope() {
            for value in values_of(held) {
                *carried.entry(value).or_default() += 1;
            }
        }
        let wanted_words = words(&wanted);
        let mut scored: Vec<(usize, Carried)> = carried
            .into_iter()
            .filter_map(|(value, items)| {
                let has = words(&value);
                // a plural typed for a singular shares the word too
                let shared = wanted_words
                    .iter()
                    .filter(|w| has.iter().any(|h| h.contains(*w) || w.contains(h)))
                    .count();
                (shared > 0).then_some((shared, Carried { value, items }))
            })
            .collect();
        scored.sort_by(|(sa, a), (sb, b)| {
            sb.cmp(sa)
                .then_with(|| b.items.cmp(&a.items))
                .then_with(|| a.value.cmp(&b.value))
        });
        // a suggestion's count is its term's (invariant 4): the term is an
        // any-case `=`, so it is asked of the scope as it will be when
        // typed, and a second spelling of a value already offered is the
        // same term and is not offered again
        let mut offered: Vec<bind::TextTest> = Vec::new();
        for (_, candidate) in scored {
            if suggestions.len() == SUGGESTED {
                break;
            }
            if offered.iter().any(|test| test.holds(&candidate.value)) {
                continue;
            }
            let exact = Value::Text(candidate.value.clone());
            let Ok(test) = bind::text_test(&of, Op::Eq, &exact) else {
                continue;
            };
            // a template's term names a mod by a row too (C90)
            let carries = |held: ItemRef<'_>| match thing {
                Some(_) => values_of(held).iter().any(|v| test.holds(v)),
                None => held
                    .body()
                    .lines()
                    .any(|l| l.names().any(|name| test.holds(name))),
            };
            suggestions.push(Suggestion {
                term: print::print(&exactly(&of, &candidate.value)),
                value: candidate.value,
                items: in_scope().filter(|held| carries(*held)).count(),
            });
            offered.push(test);
        }
    }
    Some(Nothing {
        path: term.path.clone(),
        term: print::print(&term.node),
        suggestions,
        of,
        note: None,
    })
}

/// The exact term that selects one value: `line("T")`, `base="…"`.
fn exactly(of: &str, value: &str) -> Node {
    if of == "template" {
        return group::line_of(value);
    }
    Node::Test {
        field: of.to_string(),
        op: Op::Eq,
        value: Value::Text(value.to_string()),
    }
}

/// Where an answer's scope points for the tabs it never fetched (C118):
/// the never-fetched tabs of one league, as the account the answer was
/// made for and in its realm, which each surface spells (C143), and how
/// many other leagues hold a never-fetched tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabsPointer {
    pub account: String,
    pub realm: String,
    pub league: String,
    pub other_leagues: usize,
}

impl Answer {
    /// The tabs this answer's scope never fetched, a function of the
    /// answer's JSON: under one realm, of the leagues
    /// the query names (`league_terms`, and-ed or through an or) the first
    /// in the scope's order (the most never-fetched tabs first) that holds
    /// a never-fetched tab, the rest of the named that hold one counted;
    /// where the query names none, the league holding the most, every
    /// other counted; never a league the query excludes; none where no
    /// league it may name holds one (else, under two `league=` terms, the
    /// pointer would name the realm's most, which may be neither).
    pub fn tabs_pointer(&self) -> Option<TabsPointer> {
        let Realm::One(realm) = &self.scope.realm else {
            return None;
        };
        let terms = league_terms(&self.query.tree);
        // `=` is any-case: the command carries the store's spelling
        let among = |l: &str, excluded: bool| {
            terms.iter().any(|(n, reach)| {
                (*reach == Reach::Excluded) == excluded && bind::folded(l) == bind::folded(n)
            })
        };
        let named = terms.iter().any(|(_, reach)| *reach != Reach::Excluded);
        let mut held = self
            .scope
            .coverage
            .never_fetched_leagues
            .iter()
            .filter(|l| !among(l, true) && (!named || among(l, false)));
        let league = held.next()?;
        let other_leagues = held.count();
        Some(TabsPointer {
            account: self.account_named(),
            realm: realm.clone(),
            league: league.clone(),
            other_leagues,
        })
    }

    /// The account this answer was made for, as a request names it: the
    /// words the request named it by (`scope.account.selector`), else its
    /// name, or its uuid where the facts hold none.
    pub fn account_named(&self) -> String {
        let account = &self.scope.account;
        account
            .selector
            .clone()
            .or_else(|| account.name.clone())
            .unwrap_or_else(|| account.uuid.clone())
    }
}

/// Where a `league=` term stands in a query's tree.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reach {
    /// And-ed into the root, through every nested conjunction.
    Fixed,
    /// Through an or, never under a not.
    Named,
    /// Under a not: the query excludes the league.
    Excluded,
}

/// The query's `league=` terms and where each stands, the one reader of
/// them: the field named as the binder reads a name, in any case
/// (`bind::names_field`). A term under
/// `undecided( )` or `holds( )` is none of these and is not read: it does
/// not ask for that league's items, nor exclude them.
fn league_terms(tree: &Json) -> Vec<(&str, Reach)> {
    fn read<'a>(t: &'a Json, reach: Reach, found: &mut Vec<(&'a str, Reach)>) {
        let league = t["field"]
            .as_str()
            .is_some_and(|f| bind::names_field(f, Thing::League));
        if league && t["op"] == "=" {
            found.extend(t["value"].as_str().map(|v| (v, reach)));
        }
        if let Some(all) = t["all"].as_array() {
            all.iter().for_each(|child| read(child, reach, found));
        }
        let or = match reach {
            Reach::Fixed => Reach::Named,
            other => other,
        };
        if let Some(any) = t["any"].as_array() {
            any.iter().for_each(|child| read(child, or, found));
        }
        if !t["not"].is_null() {
            read(&t["not"], Reach::Excluded, found);
        }
    }
    let mut found = Vec::new();
    read(tree, Reach::Fixed, &mut found);
    found
}

/// The one league a query's tree fixes: the one `league=` term among the
/// root and its and-ed descendants, through every nested conjunction — a
/// refinement parenthesizes the old text and appends a term, and means
/// the same (else `(league=Standard rarity=rare) ilvl>=1` would lose its
/// league's list age).
fn fixed_league(tree: &Json) -> Option<&str> {
    let terms = league_terms(tree);
    let mut fixed = terms.iter().filter(|(_, reach)| *reach == Reach::Fixed);
    match (fixed.next(), fixed.next()) {
        (Some((one, _)), None) => Some(one),
        _ => None,
    }
}

impl Answer {
    /// The routes an answer carries unasked (C115): the module doc, "The
    /// routes an answer carries". Every other count keeps its number and
    /// drops its request.
    fn shed_routes(&mut self) {
        let matched_something = self.total.matched > 0;
        for term in &mut self.terms {
            if matched_something {
                term.matched.route = None;
            }
            term.failed.route = None;
            term.lacked.route = None;
        }
        // `none` and `undecided` are what a key could not place; every
        // other bucket — a value, a computed value — is placed
        let placed = |label: &counts::Label| !matches!(label.bucket, "none" | "undecided");
        match &mut self.view {
            ViewOut::Counts(counts) => {
                for bucket in counts.tables.iter_mut().flat_map(|t| &mut t.buckets) {
                    if placed(&bucket.label) {
                        bucket.count.route = None;
                    }
                    for kind in bucket.sources.iter_mut().chain(&mut bucket.flags) {
                        kind.count.route = None;
                    }
                }
            }
            ViewOut::Cross(cross) => {
                for cell in &mut cross.cells {
                    if cell.of.iter().all(placed) {
                        cell.count.route = None;
                    }
                }
            }
            ViewOut::Rows(_) | ViewOut::Explain(_) => {}
        }
    }
}

impl Counts {
    /// The keys as the lists a terminal takes, one for each `--count` (or
    /// the one `--cross`): what a printed command spells, before the
    /// shell's own quoting. Each key is read by the one reader of a key
    /// (`bind::bind_key`; rule 10) and spelled from what it read, never
    /// from the key's own letters — so a prefix in another case, or a
    /// text that looks like a key, is spelled as what it is. A narrowing
    /// stands alone in its list, `line:<text>` or `line~<pattern>`, the
    /// text quoted in the list's grammar where the list would read part
    /// of it as syntax: in a list of several, the rest after `line:` are
    /// texts, which a field could never follow and a text that begins
    /// `line:` could never be told from. Fields, and `line` alone, run
    /// together in one list until a narrowing ends it. (A spelling made
    /// case by case keeps one case behind.)
    pub fn lists(&self) -> Vec<String> {
        let mut lists: Vec<String> = Vec::new();
        let mut run: Vec<String> = Vec::new();
        for key in &self.keys {
            let alone = match bind::bind_key(key) {
                Ok(bind::Key::Field(def)) => {
                    run.push(def.name.to_string());
                    continue;
                }
                Ok(bind::Key::Line(None)) => {
                    run.push("line".to_string());
                    continue;
                }
                Ok(bind::Key::Line(Some((Op::Match, pattern)))) => {
                    format!("line~{}", listed_text(&pattern))
                }
                Ok(bind::Key::Line(Some((_, words)))) => {
                    format!("line:{}", listed_text(&words))
                }
                // a key the binder refuses is in no answer's request: as
                // written, alone, for the refusal to name
                Err(_) => key.clone(),
            };
            if !run.is_empty() {
                lists.push(std::mem::take(&mut run).join(","));
            }
            lists.push(alone);
        }
        if !run.is_empty() {
            lists.push(run.join(","));
        }
        lists
    }
}

/// A text of the count list, quoted in the list's grammar when the list
/// would read part of it as syntax, with the language's three escapes.
fn listed_text(text: &str) -> String {
    let plain = !text.is_empty()
        && !text.contains([',', '"', '\\', '\n'])
        && !text.starts_with('~')
        && text.trim() == text;
    if plain {
        return text.to_string();
    }
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// One word of a printed command, quoted for the shell it will be
/// pasted into, so the command runs as printed (C156): the shell
/// [`Shell::of_environment`] names. The daemon's twin is `login.rs`'s
/// `shell_word`, which C1 (the daemon never links the search) keeps
/// apart.
pub fn shell_quoted(text: &str) -> String {
    Shell::of_environment().quoted(text)
}

/// The shell a printed command is quoted for (C156): the one
/// `ACQ_SHELL` declares, else the one the environment says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    /// A POSIX shell, Git Bash among them.
    Posix,
    /// PowerShell 7.3 or newer.
    Pwsh,
    /// Windows PowerShell 5.1.
    PowerShell5,
    /// cmd.exe.
    Cmd,
}

impl Shell {
    /// Every shell `ACQ_SHELL` declares, by the word it takes.
    pub const DECLARED: [(&'static str, Shell); 4] = [
        ("posix", Shell::Posix),
        ("pwsh", Shell::Pwsh),
        ("powershell5", Shell::PowerShell5),
        ("cmd", Shell::Cmd),
    ];

    /// The shell `word` declares, none for a word `ACQ_SHELL` does not
    /// take.
    pub fn named(word: &str) -> Option<Shell> {
        Shell::DECLARED
            .iter()
            .find(|(name, _)| *name == word)
            .map(|(_, shell)| *shell)
    }

    /// The shell this process's environment says: `ACQ_SHELL` where it
    /// declares one, else [`Shell::detected`]. A frontend refuses a
    /// value `ACQ_SHELL` does not take before it prints anything
    /// ([`Shell::declared`]); read here, such a value falls back to
    /// detection.
    pub fn of_environment() -> Shell {
        Shell::declared().ok().flatten().unwrap_or_else(|| {
            Shell::detected(cfg!(windows), std::env::var_os("MSYSTEM").is_some())
        })
    }

    /// The shell `ACQ_SHELL` declares: none where it is unset or empty,
    /// and a refusal in words for a value it does not take, naming the
    /// ones it does.
    pub fn declared() -> Result<Option<Shell>, String> {
        let Some(value) = std::env::var_os("ACQ_SHELL") else {
            return Ok(None);
        };
        let word = value.to_string_lossy();
        if word.is_empty() {
            return Ok(None);
        }
        Shell::named(&word).map(Some).ok_or_else(|| {
            format!(
                "ACQ_SHELL is {word:?}, which names no shell the commands acq prints are quoted for: \
                 it takes posix, pwsh (PowerShell 7.3 or newer), powershell5 (Windows PowerShell 5.1) \
                 or cmd (cmd.exe), and unset the shell is read from the environment"
            )
        })
    }

    /// Undeclared: PowerShell 7.3 or newer on Windows outside Git Bash,
    /// which sets `MSYSTEM` and is a POSIX shell; a POSIX shell
    /// elsewhere. The binary's platform alone never decides.
    pub fn detected(windows: bool, msystem: bool) -> Shell {
        if windows && !msystem {
            Shell::Pwsh
        } else {
            Shell::Posix
        }
    }

    /// `command`, already quoted for this shell, run with each of `env`
    /// set, in this shell's own syntax: a POSIX shell's `NAME=value
    /// command`; PowerShell's `$env:NAME = 'value'; command`, the value a
    /// string expression, always single-quoted; cmd.exe's `set
    /// NAME=value&& command`, the value caret-escaped and no space before
    /// `&&`, which `set` would keep. PowerShell and cmd.exe have no
    /// one-command form: the variables stay set in that window.
    pub fn with_environment(self, env: &[(&str, &str)], command: &str) -> String {
        let mut out = String::new();
        for (name, value) in env {
            match self {
                Shell::Posix => out.push_str(&format!("{name}={} ", posix_quoted(value))),
                Shell::Pwsh | Shell::PowerShell5 => {
                    out.push_str(&format!("$env:{name} = {}; ", powershell_string(value)))
                }
                Shell::Cmd => out.push_str(&format!("set {name}={}&& ", cmd_escaped(value))),
            }
        }
        out.push_str(command);
        out
    }

    /// Whether a variable [`Shell::with_environment`] sets outlives the
    /// command, as in PowerShell and cmd.exe.
    pub fn keeps_environment(self) -> bool {
        self != Shell::Posix
    }

    /// One word quoted for this shell.
    pub fn quoted(self, text: &str) -> String {
        match self {
            Shell::Posix => posix_quoted(text),
            Shell::Pwsh => powershell_quoted(text),
            Shell::PowerShell5 => powershell5_quoted(text),
            Shell::Cmd => cmd_quoted(text),
        }
    }
}

/// One POSIX shell word, in single quotes when it needs them; an
/// apostrophe inside is `'\''` (B8).
pub fn posix_quoted(text: &str) -> String {
    let plain = !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./@:=".contains(c));
    if plain {
        text.to_string()
    } else {
        format!("'{}'", text.replace('\'', "'\\''"))
    }
}

/// One PowerShell word (7.3 or newer, C156), in single quotes when it
/// needs them, a quote
/// inside doubled — PowerShell reads the typographic single quotes as
/// quotes too, so each of those is doubled as well. Bare is narrower
/// than a POSIX shell's: `@` opens a splat and `,` an array, so both are
/// quoted, and a word PowerShell would read as a number it prints
/// another way (`0123`, `1.50`, `1e3`, `5d`, `0x10`) is quoted, since a
/// bare number reaches the program as PowerShell prints it.
pub fn powershell_quoted(text: &str) -> String {
    let plain = !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./:=".contains(c))
        && !(powershell_number(text) && !canonical_number(text));
    if plain {
        return text.to_string();
    }
    powershell_string(text)
}

/// Whether PowerShell's argument mode reads a bare word as a number: a
/// sign, then a hexadecimal (`0x`), binary (`0b`) or decimal literal
/// with its exponent, then a type suffix and a multiplier, each optional.
fn powershell_number(text: &str) -> bool {
    let word = text.to_ascii_lowercase();
    let word = word.trim_start_matches(['+', '-']);
    let bodies = ["kb", "mb", "gb", "tb", "pb", ""]
        .iter()
        .filter_map(|m| word.strip_suffix(m))
        .flat_map(|w| {
            ["ul", "us", "uy", "u", "l", "y", "s", "d", "n", ""]
                .iter()
                .filter_map(move |t| w.strip_suffix(t))
        });
    let digits = |s: &str, of: fn(char) -> bool| !s.is_empty() && s.chars().all(of);
    bodies.into_iter().any(|body| {
        if let Some(hex) = body.strip_prefix("0x") {
            return digits(hex, |c| c.is_ascii_hexdigit());
        }
        if let Some(bin) = body.strip_prefix("0b") {
            return digits(bin, |c| c == '0' || c == '1');
        }
        let (mantissa, exponent) = match body.split_once('e') {
            Some((m, e)) => (m, Some(e.trim_start_matches(['+', '-']))),
            None => (body, None),
        };
        let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let decimal = |s: &str| s.chars().all(|c| c.is_ascii_digit());
        (!whole.is_empty() || !fraction.is_empty())
            && decimal(whole)
            && decimal(fraction)
            && exponent.is_none_or(|e| digits(e, |c| c.is_ascii_digit()))
    })
}

/// A number PowerShell prints back as written: no sign, no leading zero
/// but a lone one, a fraction that ends in a digit other than zero.
fn canonical_number(text: &str) -> bool {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let whole_ok = whole == "0"
        || (whole.starts_with(|c: char| ('1'..='9').contains(&c))
            && whole.chars().all(|c| c.is_ascii_digit()));
    let fraction_ok = !text.contains('.')
        || (!fraction.is_empty()
            && fraction.chars().all(|c| c.is_ascii_digit())
            && !fraction.ends_with('0'));
    whole_ok && fraction_ok
}

/// One Windows PowerShell 5.1 word (C156). 5.1 hands a native program
/// the string it read, wrapped in double quotes when it holds
/// whitespace, an inner double quote unescaped; the program splits its
/// command line by the C runtime's rules. So the string is written for
/// those rules and then quoted as PowerShell 7.3's
/// word is. An empty word, which 5.1 drops, is two double quotes.
pub fn powershell5_quoted(text: &str) -> String {
    if text.is_empty() {
        return "'\"\"'".to_string();
    }
    powershell_quoted(&crt_escaped(text, text.contains([' ', '\t'])))
}

/// One cmd.exe word (C156). cmd reads no single quote, and the program
/// splits its command line by the C runtime's rules: a word that needs
/// it is double-quoted by those rules, and every character cmd reads
/// specially, the double quotes included, is escaped with `^`, so cmd
/// never enters a quote state an escaped quote would flip. A `%` is
/// escaped too: the caret ends a would-be variable's name, so `%PATH%`
/// is read as `%PATH^%`, a variable no shell defines.
pub fn cmd_quoted(text: &str) -> String {
    const SPECIAL: &str = "()%!^\"<>&|";
    let plain = !text.is_empty()
        && text
            .chars()
            .all(|c| !c.is_whitespace() && !SPECIAL.contains(c) && c != '\\');
    if plain {
        return text.to_string();
    }
    cmd_escaped(&format!("\"{}\"", crt_escaped(text, true)))
}

/// A PowerShell string expression: always single-quoted, a quote inside
/// doubled, the typographic single quotes included.
fn powershell_string(text: &str) -> String {
    let mut out = String::from("'");
    for c in text.chars() {
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201a}' | '\u{201b}') {
            out.push(c);
        }
        out.push(c);
    }
    out.push('\'');
    out
}

/// `text` with every character cmd.exe reads specially escaped by a
/// caret, `%` included, so cmd reads it outside any quote as written.
fn cmd_escaped(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if "()%!^\"<>&|".contains(c) {
            out.push('^');
        }
        out.push(c);
    }
    out
}

/// `text` as the C runtime's command-line split reads it back: an inner
/// `"` is `\"`, the backslashes before it doubled, and where the word
/// will stand inside double quotes (`wrapped`) the backslashes that end
/// it are doubled too, so the closing quote stays a quote.
fn crt_escaped(text: &str, wrapped: bool) -> String {
    let mut out = String::new();
    let mut slashes = 0;
    for c in text.chars() {
        match c {
            '\\' => slashes += 1,
            '"' => {
                out.push_str(&"\\".repeat(slashes * 2 + 1));
                slashes = 0;
            }
            _ => {
                out.push_str(&"\\".repeat(slashes));
                slashes = 0;
            }
        }
        if c != '\\' {
            out.push(c);
        }
    }
    out.push_str(&"\\".repeat(if wrapped { slashes * 2 } else { slashes }));
    out
}

/// The realm a site search names, as the request reads it: a URL's,
/// and none for a bare id, the query JSON, or an input that does not read
/// (the request refuses that in its own words). The terminal's `--realm`
/// beside one is read against it.
pub fn trade_realm(trade: &str) -> Option<String> {
    crate::answer::QueryInput {
        trade: Some(serde_json::Value::String(trade.to_string())),
        ..Default::default()
    }
    .read(None)
    .ok()
    .and_then(|read| read.realm)
    .map(|realm| realm.as_str().to_string())
}

#[cfg(test)]
mod tests {
    use acquisition_store::{Annotations, Endpoint, FactsWriter};
    use serde_json::{Value, json};

    use super::{Request, matching};
    use crate::corpus::Corpus;

    /// Nine rings in one tab, as they lie: a rare of item level 84, two
    /// magic, a magic of 95, the one match (a rare of 95), and four more
    /// rares of 84. Cut into three runs of three, the first match is the
    /// middle run's and the last run holds the first part again: one pass
    /// counts each part over the items up to and with the first match,
    /// and so do the runs joined — the last run's rare counted in no
    /// part, and the middle run's after its match in none either.
    #[test]
    fn the_parts_are_counted_through_the_first_match_and_no_further() {
        let mut s = FactsWriter::open_memory().unwrap();
        s.record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": "u-1", "name": "A" }),
            1,
        )
        .unwrap();
        s.record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "realm": "pc", "league": "Standard" }),
            200,
            &json!({ "stashes": [{ "id": "t1", "name": "Rings", "type": "PremiumStash" }] }),
            2,
        )
        .unwrap();
        let rings: Vec<Value> = [
            ("Rare", 84),
            ("Magic", 84),
            ("Magic", 84),
            ("Magic", 95),
            ("Rare", 95),
            ("Rare", 84),
            ("Rare", 84),
            ("Rare", 84),
            ("Rare", 84),
        ]
        .iter()
        .enumerate()
        .map(|(x, (rarity, ilvl))| {
            json!({ "id": format!("r{x}"), "name": "Doom Loop", "typeLine": "Iron Ring",
                    "baseType": "Iron Ring", "rarity": rarity, "frameTypeId": rarity,
                    "identified": true, "ilvl": ilvl, "x": x, "y": 0 })
        })
        .collect();
        s.record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "t1".into(),
                sub: None,
            },
            &json!({ "realm": "pc", "league": "Standard", "id": "t1" }),
            200,
            &json!({ "stash": { "id": "t1", "name": "Rings", "type": "PremiumStash", "items": rings } }),
            3,
        )
        .unwrap();
        let intent = Annotations::open_memory_for("u-1").unwrap();
        let corpus = Corpus::load(&s, &intent, None).unwrap();
        let query = Request {
            query: crate::answer::QueryInput {
                text: Some("rarity=rare ilvl>=90".to_string()),
                ..Default::default()
            },
            ..Request::default()
        }
        .bind()
        .unwrap();
        let at: Vec<usize> = (0..corpus.len()).collect();
        let ids: Vec<String> = at
            .iter()
            .map(|n| corpus.item(*n).id().to_string())
            .collect();
        assert_eq!(ids, ["r0", "r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8"]);
        let one = matching(
            &corpus,
            &query,
            &at,
            Some(1),
            crate::readings::Reading::Once,
        );
        assert_eq!(one.matches.len(), 1);
        // the rare r0 and r4; the item level r3 and r4
        assert_eq!(one.part_matched, [2, 2]);
        assert_eq!(
            matching(
                &corpus,
                &query,
                &at,
                Some(3),
                crate::readings::Reading::Once
            )
            .part_matched,
            [2, 2]
        );
    }

    /// The items of [`many_orders`], each `(id, name, type line, base,
    /// note)` as GGG gives them, an empty base none, an empty note none,
    /// a note `5` a number.
    type Spec = (
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        &'static str,
    );

    fn bodies(items: &[Spec]) -> Vec<Value> {
        items
            .iter()
            .map(|&(id, name, typeline, base, note)| {
                let mut body = json!({ "id": id, "name": name, "typeLine": typeline,
                    "rarity": "Rare", "frameTypeId": "Rare", "identified": true,
                    "ilvl": 84, "x": 0, "y": 0 });
                if !base.is_empty() {
                    body["baseType"] = json!(base);
                }
                match note {
                    "" => {}
                    "5" => body["note"] = json!(5),
                    note => body["note"] = json!(note),
                }
                body
            })
            .collect()
    }

    /// A world every order word has something to tell apart in: two
    /// leagues, tabs whose names differ in case alone, a retired tab, items
    /// that left a tab, a character whose removed items stay in the league
    /// it left while its live ones are in the league it is in today, a
    /// second character, names, bases and prices alike and unlike, some
    /// lacking, and places fetched at different times.
    fn many_orders() -> FactsWriter {
        let t1: [Spec; 6] = [
            (
                "a1",
                "Doom Loop",
                "Iron Ring",
                "Iron Ring",
                "~price 2 chaos",
            ),
            (
                "a2",
                "doom loop",
                "Iron Ring",
                "Iron Ring",
                "~price 3/2 chaos",
            ),
            ("a3", "", "Coral Ring", "Coral Ring", "~price 1.5 chaos"),
            ("a4", "Doom Loop", "Iron Ring", "", "~b/o 1 divine"),
            ("a5", "Zeal Band", "Gold Ring", "gold ring", ""),
            ("a6", "", "", "", "5"),
        ];
        let apex = |id| (id, "Apex", "Amber Amulet", "Amber Amulet", "");
        let looped = |id| (id, "Doom Loop", "Iron Ring", "Iron Ring", "");
        let tab = |league: &str, id: &str, name: &str, items: &[Spec]| {
            let stash =
                json!({ "id": id, "name": name, "type": "PremiumStash", "items": bodies(items) });
            (
                Endpoint::Stash {
                    realm: "pc".into(),
                    league: league.into(),
                    id: id.into(),
                    sub: None,
                },
                json!({ "realm": "pc", "league": league, "id": id }),
                json!({ "stash": stash }),
            )
        };
        let tabs = |league: &str, tabs: &[(&str, &str)]| {
            let tabs: Vec<Value> = tabs
                .iter()
                .map(|(id, name)| json!({ "id": id, "name": name, "type": "PremiumStash" }))
                .collect();
            (
                Endpoint::Stashes {
                    realm: "pc".into(),
                    league: league.into(),
                },
                json!({ "realm": "pc", "league": league }),
                json!({ "stashes": tabs }),
            )
        };
        let character = |name: &str, league: &str, items: &[Spec]| {
            let character =
                json!({ "id": name, "name": name, "league": league, "equipment": bodies(items) });
            (
                Endpoint::Character {
                    realm: "pc".into(),
                    name: name.into(),
                },
                json!({ "realm": "pc", "name": name }),
                json!({ "character": character }),
            )
        };
        let characters = |mover: &str| {
            let entries = json!([{ "id": "Mover", "name": "Mover", "league": mover },
                                 { "id": "alpha", "name": "alpha", "league": "Standard" }]);
            (
                Endpoint::Characters { realm: "pc".into() },
                json!({ "realm": "pc" }),
                json!({ "characters": entries }),
            )
        };
        let steps = [
            (
                Endpoint::Profile,
                json!({}),
                json!({ "uuid": "u-1", "name": "A" }),
            ),
            tabs(
                "Standard",
                &[("t1", "Rings"), ("t2", "rings"), ("t3", "Gone")],
            ),
            tabs("Hardcore", &[("h1", "Rings")]),
            characters("Hardcore"),
            tab("Standard", "t1", "Rings", &t1),
            tab(
                "Standard",
                "t2",
                "rings",
                &[
                    (
                        "b1",
                        "Doom Loop",
                        "Iron Ring",
                        "Iron Ring",
                        "~price 2 chaos",
                    ),
                    apex("b2"),
                ],
            ),
            tab(
                "Standard",
                "t3",
                "Gone",
                &[
                    (
                        "g1",
                        "Apex",
                        "Amber Amulet",
                        "Amber Amulet",
                        "~price 9 chaos",
                    ),
                    ("g2", "zeal band", "Gold Ring", "Gold Ring", ""),
                ],
            ),
            tab(
                "Hardcore",
                "h1",
                "Rings",
                &[
                    (
                        "h1a",
                        "Doom Loop",
                        "Iron Ring",
                        "Iron Ring",
                        "~price 2 chaos",
                    ),
                    ("h1b", "Mire Coil", "Iron Ring", "Iron Ring", ""),
                ],
            ),
            // the character in Hardcore: three items, then two of them leave
            character(
                "Mover",
                "Hardcore",
                &[
                    looped("m1"),
                    ("m2", "Zeal Band", "Gold Ring", "Gold Ring", ""),
                    ("m3", "", "Coral Ring", "Coral Ring", ""),
                ],
            ),
            character("Mover", "Hardcore", &[looped("m1")]),
            // it moves to Standard, where it is fetched with one more
            characters("Standard"),
            character("Mover", "Standard", &[looped("m1"), apex("m4")]),
            character(
                "alpha",
                "Standard",
                &[looped("c1"), ("c2", "", "Coral Ring", "", "")],
            ),
            // two leave the first tab, and the third tab is retired
            tab("Standard", "t1", "Rings", &t1[..4]),
            tabs("Standard", &[("t1", "Rings"), ("t2", "rings")]),
        ];
        let mut s = FactsWriter::open_memory().unwrap();
        for (at, (endpoint, request, body)) in steps.into_iter().enumerate() {
            s.record(&endpoint, &request, 200, &body, at as i64 + 1)
                .unwrap();
        }
        s
    }

    /// Every order word, either way, under `live` and `all`, lists the
    /// items as comparing each one's whole key with every other's would:
    /// an order that groups items before it compares them groups none
    /// that the comparison tells apart, a removed character item's
    /// league among them.
    #[test]
    fn every_order_is_its_plain_comparison() {
        use super::{Membership, ORDER_WORDS, ordered_plainly};
        let s = many_orders();
        let intent = Annotations::open_memory_for("u-1").unwrap();
        for (membership, word) in [(Membership::Live, "live"), (Membership::All, "all")] {
            let corpus = Corpus::load_of(&s, &intent, None, membership).unwrap();
            for order in ORDER_WORDS.iter().map(|o| o.word) {
                for desc in [false, true] {
                    let request: Request = serde_json::from_value(json!({
                        "scope": { "membership": word },
                        "view": { "rows": { "sort": order, "desc": desc, "limit": 100 } },
                    }))
                    .unwrap();
                    let listed: Vec<String> = super::unaged(&corpus, &request)
                        .unwrap()
                        .rows
                        .iter()
                        .map(|r| r.id.clone())
                        .collect();
                    let plain = ordered_plainly(&corpus, &request);
                    assert_eq!(plain.len(), corpus.len(), "{word} {order}");
                    assert_eq!(listed, plain, "{word}, by {order}, desc {desc}");
                }
            }
        }
    }

    /// The crate's `clippy.toml` replaces the workspace's, so it carries
    /// every path the workspace's disallows: one left out would be
    /// allowed in this crate alone, and nothing else would say so.
    #[test]
    fn the_crates_lints_carry_every_path_the_workspace_disallows() {
        fn paths(text: &str) -> Vec<(String, String)> {
            let table: toml::Table = toml::from_str(text).unwrap();
            table
                .iter()
                .filter_map(|(key, value)| Some((key, value.as_array()?)))
                .flat_map(|(key, entries)| {
                    entries.iter().filter_map(move |entry| {
                        let path = entry.get("path")?.as_str()?;
                        Some((key.clone(), path.to_string()))
                    })
                })
                .collect()
        }
        let workspace = paths(include_str!("../../../clippy.toml"));
        let crates = paths(include_str!("../clippy.toml"));
        assert!(
            !workspace.is_empty(),
            "the workspace's clippy.toml disallows nothing"
        );
        for (key, path) in &workspace {
            assert!(
                crates.contains(&(key.clone(), path.clone())),
                "the crate's clippy.toml leaves out the workspace's {key} entry {path}"
            );
        }
    }
}
