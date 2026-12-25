//! `acquisition-search` — item search over the store's read API (C89).
//!
//! Rulings: `decisions/search.md` and `decisions/trade.md`. The language,
//! an example per construct, is `--describe` ([`mod@describe`]); the rules
//! that decide an answer are the module docs below, each under its
//! ruling's id. The shapes of fault reviews taught are
//! `REVIEW-CHECKLIST.md`, "Search"; the holes the owner ruled are
//! `search/LEDGER.md`; the measurements, `search/MEASUREMENTS.md`. A short
//! id is looked up by its letter: S, AQ and OQ in `search/DIGEST.md`; N in
//! `docs/design/network-ground-truth.md`; a T in [`trade`] or beside
//! `docs/design/trade-ground-truth.md` is a claim there; every other
//! letter is a row of `search/LEDGER.md`.
//!
//! # The words
//!
//! Three words are fixed here. The **query** is the conditions and nothing
//! else: C91's tree and its text. The word is the trade site's own — its
//! request is `{query, sort}` posted to a realm and a league, the conditions
//! inside `query` and everything else outside it — and *filter* stays the
//! word for GGG's item filters and for the site's single controls. A
//! **request** is a query bound to a scope and a view. **`pseudo`** is this
//! search's namespace for computed values; the trade site's 298 are called
//! the site's pseudo stats, and neither promises the other (the owner:
//! "This doesn't need to 100% align with trade").
//!
//! The owner's words on the query (verbatim but for spelling)
//! are quoted in the module doc each bears on — `parse.rs`, `template.rs`,
//! `bind.rs`, `group.rs`, `pseudo.rs`, `tree.rs`; whole, with
//! the reasoning, in `search/search-forms/11-owner-amendments.md`.
//!
//! # Invariants of the surface
//!
//! Cited by number across the crate and its tests.
//!
//! 1. Canonicalisation lowers shorthand and normalises spelling; it never
//!    reorders, flattens, merges, deduplicates or simplifies.
//! 2. A `:` or `~` selector is never replaced by what it resolved to; the
//!    answer shows the binding beside the authored selector, and a
//!    vocabulary row's selector is always the exact form.
//! 3. A selector's validity never depends on the corpus.
//! 4. A count shown has a route to its members, and the route keeps its
//!    denominator.
//! 5. Every block of an answer is bounded: summaries and a route to the
//!    whole, never an enumeration by default.
//! 6. Search is a pure read, and no item predicate supports a claim about
//!    an unfetched location.
//! 7. Parentheses group and do nothing else: a rewrite that changes no
//!    meaning changes no match, no count, no error and no route — only the
//!    canonical text and the paths (invariant 1).
//!
//! # The crate's rules
//!
//! Rules a change to the crate keeps, cited by number across the crate
//! and its tests ("rule 8 of the crate"). A missing number is retired and
//! never reused.
//!
//! 1. **The parser knows the whole language; the evaluator may know part of
//!    it.** What is not built lives in one closed list in the crate
//!    ([`NOT_BUILT`]), each entry a construct and what it waits for. A
//!    request that uses one is refused before anything is evaluated — `not
//!    built: rebind` — an error of its own kind, never the unknown-name
//!    error, never undecided, never an empty answer. `--describe` prints
//!    the same list. One test walks it: every construct of the language
//!    either evaluates or refuses by that name, and the list the test walks
//!    is the list `--describe` prints.
//! 5. **An answer never prints a command the same build refuses.** A
//!    block bounded with a route to the whole (invariant 5) prints that
//!    route only when it runs; until then it prints the count left out
//!    and names the unbuilt construct. The route property's test covers
//!    it: every command an answer prints parses and is not refused.
//!
//! Rules 8 to 10 each name a fault that comes back until it is named; their
//! meaning is the owner's and their wording the builder's. Each names what
//! already holds it: the rule is for the moment before the code is written.
//!
//! 8. **Unknown is said once, where the evidence is read, and of no more
//!    than was lost.** What the deriver cannot read — a flag that is no yes
//!    or no, a number it does not read, an array that is no array — is
//!    unread there, at that grain: the flag, the slot, the array. Too small
//!    and it reads as absent, and a not makes a witness of it; too large and
//!    terms that never needed it are left open (C93). Nothing downstream
//!    has a fallback or a second way to fail. *Held by:* the completion
//!    property; `derive::Slot`, `Line::flags_unknown`, `Unread::line`.
//! 9. **A cut follows the data, never the query.** A block that shows part
//!    of something orders it by the item or by the counts, so that two
//!    spellings of one question show the same part (invariant 7), chooses
//!    what is relevant before it cuts, and counts what it left out in the
//!    unit it cut — rows, values, unread parts. *Held by:* the equivalence
//!    property, where a generated or fixed case crosses the bound: a new
//!    bound needs a case past it.
//! 10. **One maker for each kind of thing an answer holds.** What a group
//!     means (`group.rs`, refused elsewhere by `tools/arch-check.sh` §7), a
//!     command (the CLI's `printed.rs`: rule 5 is this rule for commands), why
//!     an item is undecided (`eval::why`), a sum (`exact.rs`). A second
//!     maker is how two parts of one answer come to disagree: look for the
//!     first before writing one. *Held by:* §7; the CLI test that runs
//!     every command printed; the cross-checks.
//!
//! # The modules
//!
//! - [`tree`] — the query tree (C91): one typed value, and [`check`], what
//!   a tree must satisfy to be one the language can say.
//! - [`mod@parse`] — text to tree, over the whole language;
//!   shorthand lowers at once, a slotless comparison is decided by the
//!   template's own numbers before it lowers (C92), and every ambiguity the
//!   grammar defines is an error that shows its readings (C91).
//! - [`mod@print`] — tree to canonical text. Invariant 1 of the surface:
//!   canonicalisation lowers shorthand and normalises spelling, and never
//!   reorders, flattens, merges, deduplicates or simplifies.
//! - [`json`] — the tree's JSON form, read strictly (C104: the text is
//!   carried on every surface; the tree is accepted and always returned).
//! - `template` — what a quoted template says about its own numbers
//!   (C92): the words that name a number.
//! - `exact` — a displayed number, and the arithmetic done on it: exact,
//!   and the same in any order.
//! - [`error`] — authoring errors with stable kinds (C47, C11), and what a
//!   search can fail with beside them: a refusal's way on, a request
//!   beside its reading.
//! - [`mod@derive`] — one item's body and ingest facts in, the item out
//!   (C103, C90): fields, displayed strings, lines as kind, template and
//!   numbers with their slots, and what could not be read, by collection.
//! - [`mod@bind`] — the names: fields, closed sets, what a line has; near
//!   names; and the one closed list of what is not built, refused by name.
//! - `group` — what `line( … )` means, computed once when the query is
//!   bound: the one module that reads a group's tree for its meaning
//!   (`tools/arch-check.sh` §7).
//! - [`class`] — the class table (C106): reviewed reference data shipped
//!   in the binary, the item's class read from its base, and what the
//!   search says when the table cannot class it (C93).
//! - [`category`] — the trade site's categories (C106): the grouping
//!   above class, each of the site's ids answered of an item from its
//!   class and reviewed rules in one place; a captured beast by its
//!   bestiary line and the beast colour table.
//! - [`totals`] — the totals table (C94): a named total as reviewed
//!   reference data, one meaning on every surface; `pseudo` — the
//!   computed values, `pseudo.<name>`: the totals and the derived fields
//!   (C101), asked as a sum is. [`defences`] — the defence table (C101,
//!   C106): each base's defence ranges and each text a local defence
//!   stat displays, which the base defence percentile reads.
//! - [`sockets`] — the socket counts (C101): `sockets`, `links`,
//!   `sockets.<word>` and a link group's counts as intervals of what
//!   was read; `linked( … )` is bound in `group` beside a line's group.
//! - [`corpus`] — every live item of a scope, derived and classed from one
//!   snapshot of the store's read (C108) and held with its basis (C98).
//! - `values` — the values a query compares: what a rows view carries on
//!   each row where it names none.
//! - `eval` — a term asked of an item: matched, failed, lacked or
//!   undecided, witnesses, sums, the sort scalar, the together count
//!   (C92, C93).
//! - `readings` — what an ask makes of a value, found once and read by
//!   the value's number after, held by one worker of one evaluation.
//! - [`mod@answer`] — the request and the answer (C100, C96): scope, basis,
//!   every term's counts with a route each, the total, the rows, the zero
//!   block and its offers, a node explained, the corpus context; and the
//!   one maker of a route.
//! - [`mod@price`] — the effective price, joined read-only (C81, C100).
//! - [`mod@tabs`] — a league's tabs as `tabs` gives them, counted first,
//!   then listed under the read economy's rule (C53).
//! - [`mod@places`] — a league's places as the window lists them, its
//!   stash tabs and its characters, and, asked a query, which of them
//!   are listed and how many matches each holds.
//! - [`counts`] — the counts view (C95, C105) and the vocabulary read
//!   (C97): the matches by a key, one table each or one crossed table, a
//!   sum beside each count, every bucket a term with its route.
//! - [`mod@describe`] — the language as this build knows it (C97), and the
//!   limits it states (C102). [`mod@show`] — one item as the deriver sees it.
//!   [`panel`] — one item's displayed strings in the blocks and order of
//!   GGG's item template, held to a committed extract of it: the desktop
//!   window's card.
//! - [`mod@words`] — the words a frontend says this crate's documents in,
//!   each a function of the document it reads (C53), made once here.
//! - [`properties`] — the property fields (C114): every numeric property
//!   the trade site's filters read, a field named by its displayed name,
//!   defined once in the property table and read by one reader; the
//!   quality-normalised defences (S26) and a map's tier among them.
//! - [`trade`] — the trade boundary (C113): a site search URL, its id or
//!   its query JSON decoded with no network, the stat table and the
//!   catalogue each loaded and checked, and [`trade::translate`]: a
//!   decoded search to the query text a person would have typed, and a
//!   report clause by clause.
//!
//! The parser knows the grammar and no field, class or computed value by
//! name: a name is the binder's to know, so validity never depends on a
//! corpus (invariant 3). What the evaluator does not yet build is refused
//! by name (rule 1, above).
//!
//! Which test pins a ruling is the test's citation of its id: `python3 -I
//! tools/bothy.py show C<n>` lists them. C89's edges are refused by
//! `tools/arch-check.sh` §5, and `tools/arch-check-breakers.sh` proves it
//! refuses.
//!
//! # A reference table
//!
//! Every table under `reference/` — the class, category, beast colour,
//! totals, defence and property tables, and the trade boundary's
//! catalogue, stat and forms tables — is one file beside the crate,
//! compiled in by `include_str!` and parsed once, on first use. One written
//! by hand is reviewed as a diff; one generated names its script and its
//! pinned input, and is reviewed as a diff at each regeneration (what moved
//! and the order: `tools/game-diff.py`). The file's header and the script's
//! docstring carry the rules a reviewer reads, and the counts measured at
//! generation: a module doc points at them and copies none. A table drawn
//! from the game's export names the export, read from the clone and never
//! typed, and the gate refuses a clone moved past the pin (C125). The
//! loader checks what a reviewer would, the version this build expects
//! first; a table that fails is a build defect surfaced as the module's
//! error to whoever asks, which names the offending row, never a partial
//! table, and no corpus is loaded over it. Each module doc names its
//! loader's own checks. The version is
//! cited where the table was read (C98; C106's clause (c)): on the basis
//! for a table the corpus reads, in a site search's report for the trade
//! boundary's; and the build a basis names digests every file (`build.rs`),
//! so two builds shipping different tables never label one answer alike.
//!
//! # What reference data admits (C106)
//!
//! C79 never required a surface to be GGG's: it requires registration, no
//! runtime fetch, and a human's commit (C68). A convention behaves as a named total does (C94):
//! defined once, printing its definition and source on request, naming one
//! authority with the rest as corroboration and any disagreement noted on
//! the row — order of authority: GGG-authored surfaces (the API, the trade
//! site's own categories, the item-filter documentation), then game-file
//! exports (RePoE, Path of Building), then community prose (the wiki,
//! poedb). A word that is the trade site's says so. **The admission test:**
//! (a) a definition at a registered surface: published there, or, where the
//! surface publishes the word and not its definition, evidenced by dated
//! observations of what the surface answers, each row citing its capture
//! (the trade site's pseudo stats; V6); (b) reviewable — generated by a
//! committed script from a pinned source and reviewed as a diff at each
//! pull, read first with `tools/game-diff.py` (a "small enough to read
//! every row" test would have refused the 476-row base-defence extract);
//! (c) the word prints its definition and its source version, which the
//! basis cites (C98); (d) every question can still be asked without it. A
//! table enters one at a time — "may back a field", never "the app carries
//! game data" — and a surface's row changes only when the first definition
//! needs it, its licence read then (the wiki is CC BY-NC 3.0; poedb states
//! no terms and is unregistered). "A roll outside the base's current range"
//! is data; calling it legacy is history the export does not carry — legacy
//! is never a field (C107); a unique's variant, a label its source prints,
//! waits on issue #31. The three class readings ruled (V1, V2) are
//! `class.rs`'s doc.

// The lint ratchet (C47): malformed input — a text, a tree — is a
// structured error, never a panic. Tests may unwrap.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod answer;
pub mod bind;
pub mod category;
pub mod class;
pub mod corpus;
pub mod counts;
pub mod defences;
pub mod derive;
pub mod describe;
pub mod error;
mod eval;
mod exact;
mod group;
pub mod json;
pub mod kept;
pub mod panel;
pub mod parse;
pub mod places;
pub mod price;
pub mod print;
pub mod properties;
mod pseudo;
mod readings;
pub mod show;
pub mod sockets;
pub mod tabs;
mod template;
pub mod totals;
pub mod trade;
pub mod tree;
mod values;
pub mod words;

pub use answer::{Answer, Request, answer, index_of};
pub use bind::{NOT_BUILT, NotBuilt, Query, bind, not_built, parse_query};
pub use category::{CATEGORY_TABLE_VERSION, COLOUR_TABLE_VERSION, Category, CategoryTableError};
pub use class::{CLASS_TABLE_VERSION, ClassGap, ClassTable, ClassTableError, Classed};
pub use corpus::{Basis, Corpus, Holder, Realm};
pub use defences::{DEFENCE_TABLE_VERSION, DefenceTable, DefenceTableError, PercentileGap};
pub use derive::{
    Facts, Item, Line, NumberAt, Numbers, Part, Property, Row, Shown, Slot, Socket, Unread, derive,
};
pub use describe::{Describe, describe};
pub use error::{ErrorKind, LanguageError, SearchError};
pub use exact::{NUMBER_RULE, QUERY_RULE, read_box};
pub use json::{from_json, to_json};
pub use parse::{parse, parse_value};
pub use price::{PriceGap, PriceOf, Priced};
pub use print::{print, print_value};
pub use properties::{PROPERTY_TABLE_VERSION, PropertyTable, PropertyTableError};
pub use show::show;
pub use totals::{TOTALS_TABLE_VERSION, TotalGap, TotalsTable, TotalsTableError};
pub use trade::translate::{Fidelity, Translation, translate, translate_in};
pub use trade::{Decoded, Defences, Source, decode, decode_json};
pub use tree::{Collection, Member, Node, Number, Op, Probe, Value, ValueRef, check};
pub use tree::{Weighed, sum_of};
