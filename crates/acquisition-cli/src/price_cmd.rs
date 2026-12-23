//! The listing state's CLI surface: `acq price status | show | list` read
//! the shared store and the intent file (no daemon, no network), ask the
//! plan crate's pricing verbs for the state ([`pricing`], over `resolve`,
//! C69/C70/C80) — the same functions the MCP's tools call (C46) — and
//! render it under C53 — the default text is the decision view, `--expand`
//! the audit view, `--json` the [`ListingReport`] itself, of which every
//! line here is a function. `set` and `clear` are the two writes: one row
//! each through the same verbs' shared write ([`pricing::set`],
//! [`pricing::clear`]) under compare-and-swap, printing the receipt — what
//! the target is now, what it was (C78), and the command that puts the
//! prior back.
//!
//! Under C53: `status` opens with the one line that answers "what is
//! listed" (items, priced in game, by hand, agree, conflict, unpriced),
//! says which nothing when there is nothing — and still reports the
//! intent rows, since orphaned intent stays visible (C35) — reports the
//! rows that change the next decision (unreadable, naming nothing here),
//! and ends with the next action; `--expand` adds the game side's
//! coverage, the row accounting, the bases and the versions. `list`
//! groups items by container in listing order, lists ten or fewer per
//! group and counts more, and leaves `none` out but its unresolved items
//! unless a selector of what decides an item is given; `--in` is
//! the items physically in a container, `--covered-by` the items a row
//! on a target would cover (C70), and a container not on record is a
//! refusal, never an empty selection; `--expand` lists every item with
//! its texts. `show` is one target: both sides with their causes and
//! revisions, the raw note beside the parse and the tab name beside its
//! reading, and for a container both item sets. The text renderers read [`ListView`] and [`ShowView`] — the
//! `--json` documents — and nothing else, so text is a function of JSON
//! by construction; `tests/price_json.rs` pins the documents from a
//! spawned binary. Escapes are not used; ages are text, epochs JSON.

use acquisition_plan::game_side::{GamePrice, Source};
use acquisition_plan::listing::{
    Facts, GAME_NOT_KNOWN, GameText, ListView, Listing, ListingReport, NotKnown, Relation,
    ReportHeader, ShowView, Side, Visibility,
};
use acquisition_plan::price::{Buyout, PriceTarget, PriceWrite};
use acquisition_plan::pricing::{self, Expect, ListArgs};
use acquisition_protocol::realm::Realm;
use acquisition_store::{AnnotationRow, Annotations, Provenance, Selector, Store, check_value};
use anyhow::Result;

use crate::run::Ctx;
use crate::store_cmd::clip;
use crate::terminal::Terminal;
use acquisition_store::age::ago;
use acquisition_verbs::onward::{self, Offered, Offers};
use acquisition_verbs::receipt;
use acquisition_verbs::refusal::{Only, Surface as _, Way};
use acquisition_verbs::words::realm_prefix;
use acquisition_verbs::{Asks, Held};

use acquisition_search::words::plural;

/// The selected account's facts file, opened beside its intent (C121,
/// C12), and what a printed command names the account by (#479).
fn opened(cx: &Ctx) -> Result<(Store, Annotations, Selector)> {
    let opened = cx.account()?.open()?;
    Ok((
        opened.facts,
        opened.intent,
        opened.account.selector().clone(),
    ))
}

/// `acq price status`.
pub fn status(
    cx: &Ctx,
    realm: Option<Realm>,
    league: Option<&str>,
    expand: bool,
    json: bool,
) -> Result<()> {
    let (realm, league) = cx.account()?.place(realm, league, &Asks::League)?;
    let league = league.as_str();
    let (store, annotations, account) = opened(cx)?;
    // the document both print: its row lists ten unless --expand,
    // each counted whole (C53)
    let now = acquisition_store::now();
    let r = pricing::report(&store, &annotations, realm, league)?.status(expand, now);
    // what the store holds beyond this league, beside it (#19's comment)
    let policy = acquisition_verbs::leagues::PolicyRead::read(&annotations)?;
    let held = Held::with(r, &store, &policy, realm, league, expand)?;
    // its ways on in the document, as this terminal sends them; the text
    // reads them there
    let ways = onward::price_status(&held.answer, &held.leagues_held, &account, &policy, expand);
    let document = Offered::with(held, ways, &Terminal::this_command());
    if json {
        println!("{}", serde_json::to_string_pretty(&document)?);
        return Ok(());
    }
    print!(
        "{}",
        render_status(
            &document.answer.answer,
            now,
            expand,
            &account,
            &crate::leagues_cmd::held_line(&document.answer.leagues_held, document.offers.whole()),
            &document.offers,
        )
    );
    Ok(())
}

/// `acq price show <target>`.
pub fn show(
    cx: &Ctx,
    target: &str,
    realm: Option<Realm>,
    league: Option<&str>,
    bound: pricing::Bound,
    json: bool,
) -> Result<()> {
    let (store, annotations, account) = opened(cx)?;
    let view = pricing::show(&store, &annotations, target, realm, league, bound, &account)?;
    let ways = onward::price_shown(&view, &account);
    let view = Offered::with(view, ways, &Terminal::this_command());
    if json {
        println!("{}", serde_json::to_string_pretty(&view)?);
        return Ok(());
    }
    print!(
        "{}",
        render_show(
            &view.answer,
            acquisition_store::now(),
            bound,
            &account,
            &view.offers
        )
    );
    Ok(())
}

/// `acq price list`.
pub fn list(
    cx: &Ctx,
    realm: Option<Realm>,
    league: Option<&str>,
    args: &ListArgs,
    expand: bool,
    json: bool,
) -> Result<()> {
    let (store, annotations, account) = opened(cx)?;
    let view = pricing::list(&store, &annotations, realm, league, args, &account)?;
    let ways = onward::price_listed(&view, &account);
    let view = Offered::with(view, ways, &Terminal::this_command());
    if json {
        println!("{}", serde_json::to_string_pretty(&view)?);
        return Ok(());
    }
    print!(
        "{}",
        render_list(&view.answer, expand, &account, &view.offers)
    );
    Ok(())
}

fn count_of(r: &ListingReport, relation: Relation) -> usize {
    r.counts
        .by_relation
        .get(relation.as_str())
        .copied()
        .unwrap_or(0)
}

fn reading_count(r: &ListingReport, kind: &str) -> usize {
    r.counts.by_game_statement.get(kind).copied().unwrap_or(0)
}

/// The by-relation breakdown of a set of items, in a fixed order, zeros
/// left out; an unresolved item (a statement that could decide is not
/// known, C81) is counted as such, never as unpriced.
fn breakdown(items: &[&Listing]) -> String {
    let unresolved = |l: &Listing| l.effective.kind == "unresolved";
    let mut parts: Vec<String> = Relation::ALL
        .into_iter()
        .filter_map(|rel| {
            let n = items
                .iter()
                .filter(|l| l.relation == rel && !(rel == Relation::None && unresolved(l)))
                .count();
            (n > 0).then(|| format!("{n} {}", relation_word(rel)))
        })
        .collect();
    let n = items.iter().filter(|l| unresolved(l)).count();
    if n > 0 {
        parts.push(format!("{n} unresolved"));
    }
    parts.join(", ")
}

/// [`breakdown`] read from a set's whole counts in the document.
fn set_breakdown(c: &acquisition_plan::listing::SetCounts) -> String {
    let mut parts: Vec<String> = Relation::ALL
        .into_iter()
        .filter_map(|rel| {
            let n = c.by_relation.get(rel.as_str()).copied().unwrap_or(0);
            (n > 0).then(|| format!("{n} {}", relation_word(rel)))
        })
        .collect();
    if c.unresolved > 0 {
        parts.push(format!("{} unresolved", c.unresolved));
    }
    parts.join(", ")
}

fn relation_word(rel: Relation) -> &'static str {
    match rel {
        Relation::None => "unpriced",
        Relation::ManualOnly => "by hand only",
        Relation::GameOnly => "in game only",
        Relation::Agree => "agree",
        Relation::Conflict => "conflict",
    }
}

/// The rows that change the next decision, one line, only when there
/// are any; the same line whether or not there are items (C35: orphaned
/// intent stays visible).
fn rows_line(r: &ListingReport) -> Option<String> {
    // each count the document's whole one, never a bounded list's length
    let rows = &r.rows;
    (rows.unmatched_total > 0
        || rows.unreadable_total > 0
        || rows.other_league_total > 0
        || rows.other_realm > 0)
        .then(|| {
            format!(
                "rows: {} of {} apply here; {} name nothing in this league's facts, {} unreadable, {} for other leagues, {} for other realms\n",
                rows.applied,
                rows.total,
                rows.unmatched_total,
                rows.unreadable_total,
                rows.other_league_total,
                rows.other_realm
            )
        },
    )
}

fn rows_detail(r: &ListingReport, offers: &Offers) -> String {
    let mut out = String::new();
    let rows = &r.rows;
    if !rows.unmatched.is_empty() {
        out.push_str("rows naming nothing in this league's facts:\n");
        for m in &rows.unmatched {
            out.push_str(&format!(
                "  {}: {}, revision {}\n",
                m.from, m.value, m.revision
            ));
        }
    }
    if rows.unreadable_total > 0 {
        // C151: the row is named and can be cleared; the command that
        // clears it names its revision.
        out.push_str("rows that cannot be read:\n");
        for p in &rows.unreadable {
            out.push_str(&format!(
                "  {}/{} revision {}: {}",
                p.scope, p.key, p.revision, p.why
            ));
            // A stored address no target reads back from is offered no
            // clear, since `clear` would refuse it: its fault stands alone.
            let row = format!("{}/{}", p.scope, p.key);
            if let Some(clear) =
                offers.line(|way| matches!(way, Way::PriceClear { target, .. } if *target == row))
            {
                out.push_str(&format!("; `{clear}` clears it"));
            }
            out.push('\n');
        }
    }
    out
}

/// The one scope every printed `acq price` read carries: the account it
/// ran as, and the realm and league the answer resolved, always — a
/// league left out is refused where two are held (C235, the unnamed
/// place), so it runs as printed whatever is held. A read
/// that promises each or every item adds `--expand` itself, since the
/// default lists ten (C53, the read economy). A write takes [`write_flags`].
pub(crate) fn scope_flags(h: &ReportHeader, account: &str) -> String {
    crate::terminal::printed_line(
        &[
            crate::terminal::option_words("--account", account),
            crate::terminal::option_words("--realm", h.realm.as_str()),
            crate::terminal::option_words("--league", &h.league),
        ]
        .concat(),
    )
}

/// The scope a printed `acq price set` or `clear` carries: the account
/// alone, since a write takes no realm or league (its target names the
/// place).
pub(crate) fn write_flags(account: &str) -> String {
    crate::terminal::printed_line(&crate::terminal::option_words("--account", account))
}

/// The facts line (C162): how many places `lead` counts, how many were
/// fetched and the extremes of their last fetches, each with its own age,
/// then the listings naming them, each with its age — the listing of each
/// kind among the places, or every listing there is where there is no
/// place. Every age is the document's own (C53), said at `now` where the
/// document holds none.
pub(crate) fn facts_line(lead: &str, facts: &Facts, h: &ReportHeader, now: i64) -> String {
    let said = |age: &Option<String>, at: Option<i64>| age.clone().unwrap_or_else(|| ago(now, at));
    let stash = match h.stash_listing {
        Some(b) => format!(
            "stash listing {}",
            said(&h.stash_listing_fetched_at_age, Some(b.fetched_at))
        ),
        None => "stash never listed".into(),
    };
    let characters = match h.character_listing {
        Some(b) => format!(
            "characters listed {}",
            said(&h.character_listing_fetched_at_age, Some(b.fetched_at))
        ),
        None => "characters never listed".into(),
    };
    if facts.places == 0 {
        let lists: Vec<String> = [
            h.stash_listing.map(|_| stash),
            h.character_listing.map(|_| characters),
        ]
        .into_iter()
        .flatten()
        .collect();
        return if lists.is_empty() {
            "facts: nothing listed\n".into()
        } else {
            format!("facts: no locations; {}\n", lists.join(", "))
        };
    }
    let fetched = acquisition_search::words::facts::fetched_words(facts.fetched, &facts.span, now);
    let lists: Vec<String> = [
        (facts.tabs > 0).then_some(stash),
        (facts.characters > 0).then_some(characters),
    ]
    .into_iter()
    .flatten()
    .collect();
    format!("facts: {lead}, {fetched}; {}\n", lists.join(", "))
}

/// `leagues` is the `leagues:` line ([`crate::leagues_cmd::held_line`]),
/// printed after the facts line on every path. `offers` are the
/// document's (`acquisition_verbs::onward::price_status`, as this terminal
/// sends them): a next step that is one is printed from it.
fn render_status(
    r: &ListingReport,
    now: i64,
    expand: bool,
    account: &str,
    leagues: &str,
    offers: &Offers,
) -> String {
    let scope = scope_flags(&r.header, account);
    let list_of = |only: Only| {
        offers
            .line(|way| matches!(way, Way::PriceList { only: Some(o), .. } if *o == only))
            .unwrap_or_default()
    };
    let mut out = String::new();
    let h = &r.header;
    let place = format!("{}{}", realm_prefix(h.realm), h.league);
    let c = &r.counts;
    if c.items == 0 {
        // C146 (every nothing says which nothing): three branches whose
        // guards exclude one another — no listing and no location;
        // locations and no listing; a listing — the fetched count the
        // facts' own, so the sentence never contradicts the facts line
        // beside it
        let facts = &r.facts;
        let fetched = match facts.fetched {
            0 => "none fetched".to_string(),
            m => format!("{m} fetched"),
        };
        let unlisted = h.stash_listing.is_none() && h.character_listing.is_none();
        out.push_str(&if unlisted && facts.places == 0 {
            format!("nothing on record for {place}: no stash listing, no character listing\n")
        } else if unlisted {
            format!(
                "no items on record for {place}: {}, {fetched}, none with items; no stash listing, no character listing\n",
                plural(facts.places, "location", "locations")
            )
        } else {
            format!(
                "no items on record for {place}: {} listed, {fetched}, none with items\n",
                plural(c.containers, "tab or character", "tabs and characters")
            )
        });
        out.push_str(&status_facts(r, now));
        out.push_str(leagues);
        if let Some(line) = rows_line(r) {
            out.push_str(&line);
        } else if r.rows.total > 0 {
            out.push_str(&format!(
                "rows: {} on record, none naming these facts yet\n",
                r.rows.total
            ));
        }
        if expand {
            out.push_str(&rows_detail(r, offers));
        }
        if r.rows.unreadable_total > 0 {
            if let Some(every) = offers.whole() {
                out.push_str(&format!(
                    "next: `{every}` lists the rows that cannot be read\n"
                ));
            }
        } else if let Some(plan) = offers.line(|way| matches!(way, Way::RefreshPlan { .. })) {
            out.push_str(&format!(
                "next: `{plan}` shows what a refresh would fetch\n"
            ));
        } else if let Some(shown) = offers.line(|way| matches!(way, Way::PolicyShow { .. })) {
            out.push_str(&format!(
                "next: this build cannot read the sync policy, so what a refresh of {place} would fetch is not known: `{shown}` shows it\n"
            ));
        } else {
            out.push_str(&format!(
                "next: the sync policy does not cover {place}, so no refresh plan fetches it: `acq policy set {}` covers a league\n",
                write_flags(account)
            ));
        }
        return out;
    }
    let game_priced = reading_count(r, "exact") + reading_count(r, "negotiable");
    let by_hand = count_of(r, Relation::ManualOnly)
        + count_of(r, Relation::Agree)
        + count_of(r, Relation::Conflict);
    let effective = |side: &str| c.by_effective.get(side).copied().unwrap_or(0);
    let unresolved = effective("unresolved");
    out.push_str(&format!(
        "{} in {place}: {} the game decides, {} decided by hand, {} nothing applies{}\n",
        plural(c.items, "item", "items"),
        effective("game"),
        effective("manual"),
        effective("none"),
        if unresolved > 0 {
            format!(", {unresolved} unresolved (a statement that could decide is not known)")
        } else {
            String::new()
        }
    ));
    out.push_str(&status_facts(r, now));
    out.push_str(leagues);
    // Each count says what it counts (C146, a count says what it counts):
    // the hand side is the sum of its three relations, written out, since
    // "89 by hand" beside "39 decided by hand" reads as a contradiction.
    // Zeros are not spelled out: nothing priced says so, and a hand side of
    // none drops its parenthesis.
    // the items whose game statement is not known, counted by the report
    // (`by_game_statement`'s `unresolved`), so no side reads as none
    let not_known = match reading_count(r, "unresolved") {
        0 => String::new(),
        n => format!("; for {} {GAME_NOT_KNOWN}", plural(n, "item", "items")),
    };
    out.push_str(&match (by_hand, game_priced, not_known.is_empty()) {
        (0, 0, true) => "sides: nothing priced\n".to_string(),
        (0, _, _) => format!("sides: 0 priced by hand; {game_priced} priced in game{not_known}\n"),
        _ => format!(
            "sides: {by_hand} priced by hand ({} by hand alone, {} agree with the game's price, {} conflict with it); {game_priced} priced in game{not_known}\n",
            count_of(r, Relation::ManualOnly),
            count_of(r, Relation::Agree),
            count_of(r, Relation::Conflict),
        ),
    });
    // The line names the places and what lets the text count, not a
    // mechanism (`residue`), each place with its own remedy: a character
    // has no tab to publish
    if c.residue > 0 {
        out.push_str(&format!(
            "{}: a note on a character's item decides no price until the item is moved into a public stash tab, and a note or tab name in a tab that is not public decides none until the tab is made public in the game; `{}` lists them\n",
            plural(
                c.residue,
                "item carries price text the trade site cannot see",
                "items carry price text the trade site cannot see"
            ),
            list_of(Only::GameText(GameText::Residue))
        ));
    }
    let skipped = reading_count(r, "skip");
    let invalid = c.invalid_notes;
    if skipped + invalid + c.invalid_tab_names > 0 {
        // each count names what lists it, where it is not zero (C146;
        // without it the skips had no route)
        let skip_route = if skipped > 0 {
            format!("; `{}` lists them", list_of(Only::GameText(GameText::Skip)))
        } else {
            String::new()
        };
        // the invalid notes' list, where there are any to list
        let listed = if invalid > 0 {
            format!(
                "; `{}` lists them",
                list_of(Only::GameText(GameText::InvalidNote))
            )
        } else {
            String::new()
        };
        // a tab name that does not read, counted as a note is, its route
        // on the same line
        let tab_names = if c.invalid_tab_names > 0 {
            format!(
                ", {}, over {} (no price comes of such a name: a note or a hand row applies, where either does; `{}` lists them)",
                plural(
                    c.invalid_tab_names,
                    "tab name starts like a price and does not read as one",
                    "tab names start like a price and do not read as one"
                ),
                plural(c.invalid_tab_name_items, "item", "items"),
                list_of(Only::GameText(GameText::InvalidTabName))
            )
        } else {
            String::new()
        };
        out.push_str(&format!(
            "in game also: {} (a hand row nearer the item still applies{skip_route}), {} (no effect: a hand row or its tab's name applies, where either does){listed}{tab_names}\n",
            // C146 and C81: the game-side statements in public tabs alone;
            // a non-public tab's skip text is price text the site cannot
            // see, counted above
            plural(
                skipped,
                "item with a game-side ~skip statement in a public tab",
                "items with a game-side ~skip statement in a public tab"
            ),
            plural(
                invalid,
                "note starts like a price and does not read as one",
                "notes start like a price and do not read as one"
            ),
        ));
    }
    if c.league_unknown > 0 {
        out.push_str(&format!(
            "{} items belong to a character the listing gave no league: they appear in every league's report and are not evidence for this one\n",
            c.league_unknown
        ));
    }
    let rows = &r.rows;
    if let Some(line) = rows_line(r) {
        out.push_str(&line);
    }
    if expand {
        out.push_str(&format!(
            "game side: {} priced tab names ({} public); {} priced items in public tabs; note parser v{}, currency table v{}\n",
            c.priced_tabs,
            c.priced_tabs_public,
            c.game_priced,
            h.note_parser_version,
            h.currency_table_version
        ));
        out.push_str(&format!(
            "by hand: {} of {} rows apply here; {} items inherit a container's row\n",
            rows.applied, rows.total, c.inherited
        ));
        let basis = |b: Option<acquisition_store::ListingBasis>| match b {
            Some(b) => format!(
                "response {} {}",
                b.response_id,
                ago(now, Some(b.fetched_at))
            ),
            None => "none".into(),
        };
        out.push_str(&format!(
            "basis: stash listing {}, character listing {}; snapshot {}\n",
            basis(h.stash_listing),
            basis(h.character_listing),
            ago(now, Some(h.taken_at))
        ));
        out.push_str(&rows_detail(r, offers));
    }
    let next = if unresolved > 0 {
        format!(
            "`{}` names each unresolved item and what is not known of it",
            list_of(Only::Effective("unresolved"))
        )
    } else if count_of(r, Relation::Conflict) > 0 {
        format!(
            "`{}` names each conflict",
            list_of(Only::Relation(Relation::Conflict))
        )
    } else if rows.unreadable_total > 0 {
        match offers.whole() {
            Some(every) => format!("`{every}` lists the rows that cannot be read"),
            // this answer lists them
            None => return out,
        }
    } else {
        let list = offers
            .line(|way| matches!(way, Way::PriceList { only: None, .. }))
            .unwrap_or_default();
        format!(
            "`{list}` groups the listed items by tab; `acq price show {scope} <target>` is one listing"
        )
    };
    out.push_str(&format!("next: {next}\n"));
    out
}

/// The status's facts line: the report's non-folder containers.
fn status_facts(r: &ListingReport, now: i64) -> String {
    facts_line(
        &plural(r.facts.places, "location", "locations"),
        &r.facts,
        &r.header,
        now,
    )
}

fn manual_cell(l: &Listing) -> String {
    match &l.manual {
        Some(m) => m.value.to_string(),
        None if l.manual_problem.is_some() => "unreadable".into(),
        None => "-".into(),
    }
}

/// The game's cell: its statement, `invalid`, `?` where whether the game
/// states its text is not known, or `-`.
fn game_cell(l: &Listing) -> String {
    match &l.game.reading {
        GamePrice::None if l.game_statement() == "unresolved" => "?".into(),
        GamePrice::None => "-".into(),
        GamePrice::Invalid { .. } => "invalid".into(),
        other => other.to_string(),
    }
}

/// Who decides (C81): `game`, `hand`, `?` (a statement that could is
/// not known), or `-`.
fn wins_cell(l: &Listing) -> &'static str {
    match (l.effective.side, l.effective.kind.as_str()) {
        (Some(Side::Game), _) => "game",
        (Some(Side::Manual), _) => "hand",
        (None, "unresolved") => "?",
        (None, _) => "-",
    }
}

/// The item lines' column names, once above the first (unlabelled,
/// `conflict game 5 chaos 999 chaos` does not read).
fn item_header() -> String {
    format!(
        "  {:<12} {:<5} {:<18} {:<18} {:<40} {}\n",
        "relation", "wins", "by hand", "in game", "item", "id"
    )
}

fn item_line(l: &Listing) -> String {
    let s = &l.subject;
    let mut label = s.label();
    if !s.name.is_empty() && !s.type_line.is_empty() && s.name != s.type_line {
        label = format!("{} {}", s.name, s.type_line);
    }
    if let Some(n) = s.stack_size {
        label = format!("{label} x{n}");
    }
    let PriceTarget::Item { id } = &s.target else {
        return String::new();
    };
    format!(
        "  {:<12} {:<5} {:<18} {:<18} {:<40} {}\n",
        l.relation.as_str(),
        wins_cell(l),
        clip(&manual_cell(l), 18),
        clip(&game_cell(l), 18),
        clip(&label, 40),
        id
    )
}

/// The audit lines under an item: each text verbatim beside its reading.
fn item_texts(l: &Listing) -> String {
    let mut out = String::new();
    let g = &l.game;
    if let Some(n) = &g.note {
        out.push_str(&format!("      note {:?} reads {}\n", n.text, n.reading));
    }
    if let (Some(t), Ok(public)) = (&g.tab_name, tab_word(l.visibility())) {
        out.push_str(&format!(
            "      tab {} {:?} reads {}, {}{}\n",
            g.tab.as_deref().unwrap_or("?"),
            t.text,
            t.reading,
            public,
            g.substash_name
                .as_deref()
                .map(|n| format!("; substash {n:?}"))
                .unwrap_or_default()
        ));
    }
    if let Some(m) = &l.manual {
        out.push_str(&format!(
            "      row {} revision {}{}\n",
            m.from,
            m.revision,
            if m.inherited { " (inherited)" } else { "" }
        ));
    }
    if let Some(p) = &l.manual_problem {
        out.push_str(&format!("      by hand: {p}\n"));
    }
    out.push_str(&format!("      effective: {}\n", l.effective.why));
    out
}

/// What a line says of the tab half (C80), by its place's visibility:
/// where a tab's name was read, whether that tab is public, as its
/// listing gave it or not known where no listing of it was received; and
/// otherwise why no tab name was read.
fn tab_word(visibility: Visibility) -> Result<String, &'static str> {
    match visibility {
        Visibility::Public => Ok("public".into()),
        Visibility::NotPublic => Ok("not public".into()),
        Visibility::NotKnown(why @ NotKnown::NotListed) => {
            Ok(format!("not known whether public: {}", why.words()))
        }
        Visibility::Folder => Err("a folder's name is never a price"),
        Visibility::NoStash => Err("no stash to publish"),
        Visibility::NotKnown(why @ (NotKnown::ParentNotOnRecord | NotKnown::NotHeld)) => {
            Err(why.words())
        }
    }
}

/// A container's name with what its tab name says and whether it is
/// public — the context a group's items share, said once (C53).
fn container_label(containers: &[Listing], c: &Listing) -> String {
    let mut name = if c.subject.name.is_empty() {
        "(unnamed)".to_string()
    } else {
        c.subject.name.clone()
    };
    if c.subject.tab_type.is_none() && !c.subject.league_unknown {
        return name;
    }
    // A substash under its parent: the parent's name is the one read.
    if let PriceTarget::Substash { realm, parent, .. } = &c.subject.target {
        let parent = PriceTarget::Tab {
            realm: *realm,
            id: parent.clone(),
        };
        let parent_name = containers
            .iter()
            .find(|p| p.subject.target == parent)
            .map(|p| p.subject.label())
            .unwrap_or_else(|| "(parent not on record)".into());
        name = format!("{parent_name} / {name}");
    }
    let name = clip(&name, 60);
    let mut notes = Vec::new();
    if c.game.reading != GamePrice::None {
        notes.push(game_cell(c));
    }
    // a tab read says whether it is public, known or not; a character
    // has no tab to say it of
    if let Ok(public) = tab_word(c.visibility()) {
        notes.push(public.to_string());
    }
    if c.subject.league_unknown {
        notes.push("league unknown".into());
    }
    if notes.is_empty() {
        name
    } else {
        format!("{name} ({})", notes.join(", "))
    }
}

fn render_list(view: &ListView, expand: bool, account: &str, offers: &Offers) -> String {
    let mut out = String::new();
    let h = &view.header;
    let flags = scope_flags(h, account);
    let items: Vec<&Listing> = view.items.iter().collect();
    let place = format!("{}{}", realm_prefix(h.realm), h.league);
    let mut scope = String::new();
    if let Some(rel) = view.filter.relation {
        scope.push_str(&format!(" with relation {rel}"));
    }
    if let Some(side) = &view.filter.effective {
        scope.push_str(&format!(" decided by {side}"));
    }
    if let Some(loc) = &view.filter.r#in {
        scope.push_str(&format!(" in {loc}"));
    }
    if let Some(t) = &view.filter.covered_by {
        scope.push_str(&format!(" covered by {t}"));
    }
    // the text in the words of the status line that counts it (C146)
    match view.filter.game_text {
        Some(GameText::Residue) => {
            scope.push_str(" with price text the trade site cannot see");
        }
        Some(GameText::InvalidNote) => {
            scope.push_str(" with a note that starts like a price and does not read as one");
        }
        Some(GameText::InvalidTabName) => {
            scope.push_str(" with a tab name that starts like a price and does not read as one");
        }
        Some(GameText::Skip) => {
            scope.push_str(" with a game-side ~skip statement in a public tab");
        }
        None => {}
    }
    if items.is_empty() {
        if view.listed == 0 && view.total > 0 {
            // a limit of zero: the items are there, none was asked for
            out.push_str(&format!(
                "0 of {} items listed for {place}{scope} (--limit 0)\n",
                view.total
            ));
            out.push_str(&format!(
                "next: `acq price list {flags} --limit N` lists the first N\n"
            ));
            return out;
        }
        let nothing = if view.items_on_record == 0 {
            "no items on record".to_string()
        } else if view.filter.is_default() {
            format!(
                "{} items on record, none listed by hand or in game",
                view.items_on_record
            )
        } else {
            format!("{} items on record, none match", view.items_on_record)
        };
        out.push_str(&format!("{nothing} for {place}{scope}\n"));
        if let Some(status) = offers.line(|way| matches!(way, Way::PriceStatus { .. })) {
            out.push_str(&format!("next: `{status}` says what is on record\n"));
        }
        return out;
    }
    // Groups by container, in the containers' order (tabs in listing
    // order, then characters); a location not on record comes last.
    let mut groups: Vec<(&PriceTarget, Vec<&Listing>)> = view
        .containers
        .iter()
        .map(|c| (&c.subject.target, Vec::new()))
        .collect();
    for l in &items {
        let Some(loc) = &l.subject.location else {
            continue;
        };
        match groups.iter_mut().find(|(t, _)| *t == loc) {
            Some((_, v)) => v.push(l),
            None => groups.push((loc, vec![l])),
        }
    }
    groups.retain(|(_, v)| !v.is_empty());
    // The first line counts the whole selection from the document's
    // counts (C53): the items it lists are the planner's bound of them,
    // ten by default, `--limit`'s number or every one under `--expand`.
    let cut = view.listed < view.total;
    let (listed, containers) = if cut {
        (
            format!("{} of {} items", view.listed, view.total),
            format!(
                "the {} listed in {}",
                view.listed,
                plural(groups.len(), "container", "containers")
            ),
        )
    } else {
        (
            plural(view.total, "item", "items"),
            format!("in {}", plural(groups.len(), "container", "containers")),
        )
    };
    out.push_str(&format!(
        "{listed} listed in {place}{scope}: {}; {containers}\n",
        set_breakdown(&view.counts),
    ));
    // Every item the document holds is listed under its group: the
    // document is already bounded (ten, or the person's own --limit, so a
    // limit of twelve shows twelve, never a header alone).
    out.push_str(&item_header());
    for (loc, group) in &groups {
        let label = view
            .containers
            .iter()
            .find(|c| &c.subject.target == *loc)
            .map(|c| container_label(&view.containers, c))
            .unwrap_or_else(|| "(not on record)".into());
        out.push_str(&format!(
            "{label}  {}: {}  {loc}\n",
            plural(group.len(), "item", "items"),
            breakdown(group)
        ));
        for l in group {
            out.push_str(&item_line(l));
            if expand {
                out.push_str(&item_texts(l));
            }
        }
    }
    if let Some(every) = offers.whole() {
        out.push_str(&format!(
            "next: `{every}` lists every item; `acq price show {flags} item/<id>` is one\n"
        ));
    } else {
        out.push_str(&format!(
            "next: `acq price show {flags} item/<id>` is one listing with its texts\n"
        ));
    }
    out
}

fn render_show(
    view: &ShowView,
    now: i64,
    bound: pricing::Bound,
    account: &str,
    offers: &Offers,
) -> String {
    let expand = bound.expand;
    let mut out = String::new();
    let h: &ReportHeader = &view.header;
    let flags = scope_flags(h, account);
    let l = &view.listing;
    let s = &l.subject;
    let mut head = format!("{}: {}", s.target, s.label());
    if !s.name.is_empty() && !s.type_line.is_empty() && s.name != s.type_line {
        head = format!("{}: {} {}", s.target, s.name, s.type_line);
    }
    if let Some(n) = s.stack_size {
        head.push_str(&format!(" x{n}"));
    }
    if let Some(t) = &s.tab_type {
        head.push_str(&format!(" ({t})"));
    }
    if let Some(loc) = &s.location {
        let name = view
            .container
            .as_ref()
            .map(|c| c.subject.label())
            .unwrap_or_default();
        head.push_str(&format!("  in {name:?} {loc}"));
        if let Some(c) = &s.container
            && c != "items"
        {
            head.push_str(&format!(" ({c})"));
        }
        if let Some(p) = &s.socketed_in {
            head.push_str(&format!(", socketed in {p}"));
        }
    }
    out.push_str(&head);
    out.push('\n');
    if s.league_unknown {
        out.push_str(
            "league unknown: the listing gave this character no league, so it appears in every league's report and is not evidence for this one\n",
        );
    }
    out.push_str(&format!("relation {}: {}\n", l.relation, l.why));
    out.push_str(&format!(
        "effective: {} — {}\n",
        l.effective, l.effective.why
    ));

    match (&l.manual, &l.manual_problem) {
        (Some(m), _) => {
            let from = if m.inherited {
                format!("inherited from {}", m.from)
            } else {
                "own row".into()
            };
            let mut line = format!(
                "by hand: {} ({from}, revision {}, set {}",
                m.value,
                m.revision,
                ago(now, Some(m.updated_at))
            );
            if expand {
                line.push_str(&format!(" via {}", m.written_via));
                if let Some(a) = &m.actor {
                    line.push_str(&format!(" as {a}"));
                }
            }
            line.push_str(")\n");
            out.push_str(&line);
        }
        (None, Some(p)) => out.push_str(&format!("by hand: unreadable — {p}\n")),
        // the read-back names what the next write names: with no row, a create
        (None, None) => out.push_str(
            "by hand: nothing (no row on it or above it: a first price names revision 0)\n",
        ),
    }

    let g = &l.game;
    let from = match g.source {
        Some(Source::Note) => " from the note",
        Some(Source::TabName) => " from the tab name",
        None => "",
    };
    let residue = if g.residue {
        " (price text the trade site cannot see, in a tab that is not public or on a character: it decides nothing)"
    } else {
        ""
    };
    // where a text would speak and the tab's visibility is not known, the
    // game's statement is neither one nor none: the count's word, and the
    // relation's words for it
    let reading = match l.game_statement() {
        "unresolved" => format!("unresolved ({GAME_NOT_KNOWN})"),
        _ => g.reading.to_string(),
    };
    out.push_str(&format!("in game: {reading}{from}{residue}\n"));
    if let Some(n) = &g.note {
        out.push_str(&format!("  note {:?} reads {}\n", n.text, n.reading));
    }
    match (&g.tab_name, tab_word(l.visibility())) {
        (Some(t), Ok(public)) => out.push_str(&format!(
            "  tab {} {:?} reads {}, {public}\n",
            g.tab.as_deref().unwrap_or("?"),
            t.text,
            t.reading,
        )),
        (_, Err(why)) => out.push_str(&format!("  no tab name read: {why}\n")),
        // the visibility is read from the tab's name: never met
        (None, Ok(_)) => {}
    }
    if let Some(n) = &g.substash_name {
        out.push_str(&format!(
            "  substash {n:?} (its parent's name and public are read)\n"
        ));
    }

    if expand {
        let seen = match (l.basis.response, l.basis.at) {
            (Some(id), at) => format!("response {id} {}", ago(now, at)),
            (None, Some(at)) => ago(now, Some(at)),
            (None, None) => "never".into(),
        };
        out.push_str(&format!(
            "basis: {seen}; note parser v{}, currency table v{}; snapshot {}\n",
            h.note_parser_version,
            h.currency_table_version,
            ago(now, Some(h.taken_at))
        ));
        if s.is_item() {
            out.push_str(&format!(
                "chain: {}\n",
                l.chain
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" > ")
            ));
        }
    }

    let beside = offers.line(|way| matches!(way, Way::PriceList { .. }));
    if !s.is_item() {
        let (here, here_counts) = (&view.items_here, &view.items_here_counts);
        let (below, below_counts) = (&view.items_covered_below, &view.items_covered_below_counts);
        // Two sets (C70): physically here, and covered through children,
        // each counted from the document's whole-set counts, never from
        // the rows it lists (C53).
        if here_counts.total == 0 {
            out.push_str("items here: none on record\n");
        } else {
            out.push_str(&format!(
                "items here: {} — {}\n",
                plural(here_counts.total, "item", "items"),
                set_breakdown(here_counts)
            ));
        }
        if below_counts.total > 0 {
            out.push_str(&format!(
                "items covered through children: {} — {}\n",
                plural(below_counts.total, "item", "items"),
                set_breakdown(below_counts)
            ));
        }
        // Each set listed under its own line when the document lists it
        // whole (ten or fewer, or --expand) or as many as --limit asked;
        // a set the document cut is counted, and the next line names the
        // audit route.
        let mut deferred = false;
        for (set, counts, is_below) in [(here, here_counts, false), (below, below_counts, true)] {
            if counts.total == 0 {
                continue;
            }
            deferred |= counts.left_out > 0;
            if counts.left_out == 0 || bound.limit.is_some() {
                if is_below && here_counts.total > 0 {
                    out.push_str("covered through children:\n");
                }
                for l in set {
                    out.push_str(&item_line(l));
                    if expand {
                        out.push_str(&item_texts(l));
                    }
                }
            }
        }
        if deferred {
            out.push_str(&format!(
                "next: `{}` lists every item of both sets; `{}` is the filtered route, every item physically here a price applies to (`--covered-by` the covered set)\n",
                offers.whole().unwrap_or_default(),
                beside.unwrap_or_default(),
            ));
            return out;
        }
    }
    let next = match beside {
        Some(list) => format!("`{list}` is its neighbours"),
        None => format!("`acq price show {flags} item/<id>` is one item"),
    };
    out.push_str(&format!("next: {next}\n"));
    out
}

/// `acq price set <target> <type> [<amount> <currency>]`: one row through
/// the shared write ([`pricing::set`]). `--if-revision` is the CAS at the
/// human boundary, the same rule as `acq policy set`: given, the write
/// lands only over exactly that revision; omitted, it replaces whatever
/// is stored ([`Expect::Current`]) — read just before the put, so a write
/// racing in between is still a structured conflict, never a clobber.
#[allow(clippy::too_many_arguments)]
pub fn set(
    cx: &Ctx,
    target: &str,
    kind: &str,
    amount: Option<&str>,
    currency: Option<&str>,
    if_revision: Option<i64>,
    json: bool,
) -> Result<()> {
    let (store, mut annotations, account) = opened(cx)?;
    let receipt = pricing::set(
        &store,
        &mut annotations,
        target,
        kind,
        amount,
        currency,
        Expect::or(if_revision, Expect::Current),
        &Provenance::via(cx.frontend.via),
        &account,
    )?;
    if json {
        let receipt = receipt::price_set(&receipt, &account, &Terminal::writing());
        println!("{}", serde_json::to_string_pretty(&receipt)?);
        return Ok(());
    }
    // The undo names the account the write ran as, given or implied: a
    // second account known later would make a bare command ambiguous.
    print!(
        "{}",
        render_write(
            &receipt.write,
            receipt.live,
            Some(receipt.in_facts),
            receipt.note.as_deref(),
            Some((&receipt.covered, &receipt.uncounted)),
            &account
        )
    );
    Ok(())
}

/// `acq price clear <target>`: remove the row, under the same CAS. A
/// target with no row is a refusal that says so — every nothing says
/// which nothing (C53).
pub fn clear(cx: &Ctx, target: &str, if_revision: Option<i64>, json: bool) -> Result<()> {
    let account = cx.account()?;
    let selector = account.selector();
    let mut annotations = account.intent()?;
    let facts = account.facts_read();
    let receipt = pricing::clear(
        facts.as_ref().map_err(String::as_str),
        &mut annotations,
        target,
        Expect::or(if_revision, Expect::Current),
        &Provenance::via(cx.frontend.via),
        selector,
    )?;
    if json {
        let receipt = receipt::price_clear(&receipt, selector, &Terminal::writing());
        println!("{}", serde_json::to_string_pretty(&receipt)?);
        return Ok(());
    }
    print!(
        "{}",
        render_write(
            &receipt.write,
            false,
            None,
            None,
            Some((&receipt.covered, &receipt.uncounted)),
            selector
        )
    );
    Ok(())
}

/// A stored value as text, or its JSON when this build cannot read it.
fn value_text(row: &AnnotationRow) -> String {
    match check_value::<Buyout>(&row.value) {
        Ok(value) => value.to_string(),
        Err(_) => format!("an unreadable value {}", row.value),
    }
}

/// An offer's request as this terminal prints it: the command line.
fn offered_line(way: &Way) -> String {
    Terminal::writing()
        .request(way)
        .and_then(|(line, _)| line.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// The write receipt as text (C53): what the target is now and what it
/// was (C78), then the next action — reading it beside the game side,
/// and the command that undoes the write, every one carrying the
/// account the command ran with. The undo is the JSON receipt's own
/// (`receipt::price_undo`, its `undo` or `no_undo`): after a create the
/// clear naming the revision just written; after a replacement the
/// prior's value with `--if-revision` naming the revision just written,
/// so it undoes this write and not a later one; after a clear a create,
/// `--if-revision 0`, which the store lands over the tombstone and
/// refuses over a price set since, and the line says so. A prior this
/// build cannot read is shown as its JSON and promised no undo. A set's
/// `note` (the shop's rule, where the target is or sits in a substash)
/// is a `note:` line. A container's row says what its items resolve to
/// after the write, in `price show`'s words.
fn render_write(
    write: &PriceWrite,
    live: bool,
    in_facts: Option<bool>,
    note: Option<&str>,
    covered: Option<Covering<'_>>,
    account: &Selector,
) -> String {
    let target = &write.target;
    let show: Vec<String> = onward::price_written(write, live, account)
        .iter()
        .map(|(way, says)| format!("`{}` {says}; ", offered_line(way)))
        .collect();
    let was = match (&write.prior, &write.prior_unreadable) {
        (Some(prior), _) => format!("was {} (revision {})", value_text(prior), prior.revision),
        // C151: what stood could not be read; its revision and fault are
        // all there is to say of it.
        (None, Some(stood)) => format!(
            "was a row this build could not read (revision {}: {})",
            stood.revision, stood.fault
        ),
        (None, None) => "was unset".to_string(),
    };
    let mut undo = match receipt::price_undo(write, account) {
        Ok((way, says)) => format!("`{}` {says}", offered_line(&way)),
        Err(why) => why,
    };
    // beside a replace's undo, the clear that stays current
    if let Some((way, says)) = receipt::price_clear_offer(write, account) {
        undo.push_str(&format!("; `{}` {says}", offered_line(&way)));
    }
    let mut out = String::new();
    match &write.written {
        Some(row) => {
            out.push_str(&format!(
                "{target}: {} (revision {}), {was}\n",
                value_text(row),
                row.revision
            ));
            if in_facts == Some(false) {
                out.push_str(&format!(
                    "note: the facts hold no {target} (not fetched yet, or a typo); the row stands, \
                     and a price status counts it under \"name nothing in this league's facts\"\n"
                ));
            }
            if let Some(note) = note {
                out.push_str(&format!("note: {note}\n"));
            }
            out.push_str(&covered_line(covered, write, account));
            out.push_str(&format!("next: {}{undo}\n", show.concat()));
        }
        None => {
            out.push_str(&format!("{target}: cleared, {was}\n"));
            out.push_str(&covered_line(covered, write, account));
            out.push_str(&format!("next: {undo}\n"));
        }
    }
    out
}

/// A write receipt's counts of its target's items, and why none where
/// they could not be read.
type Covering<'a> = (&'a Option<pricing::Covered>, &'a Option<pricing::Uncounted>);

/// A container's two sets after a write, one line in `price show`'s
/// words; where they could not be counted, why, and each `price show`
/// that counts them; nothing
/// for an item's row.
fn covered_line(covered: Option<Covering<'_>>, write: &PriceWrite, account: &Selector) -> String {
    let Some((covered, uncounted)) = covered else {
        return String::new();
    };
    if let Some(u) = uncounted {
        let reads: Vec<String> = receipt::uncounted_reads(u, write, account)
            .iter()
            .map(|(way, says)| format!("`{}` {says}", offered_line(way)))
            .collect();
        return format!("items here: not counted: {}; {}\n", u.why, reads.join("; "));
    }
    let Some(c) = covered else {
        return String::new();
    };
    let (here, below) = (&c.items_here_counts, &c.items_covered_below_counts);
    let mut line = match here.total {
        0 => "items here: none on record".to_string(),
        n => format!(
            "items here: {} — {}",
            plural(n, "item", "items"),
            set_breakdown(here)
        ),
    };
    if below.total > 0 {
        line.push_str(&format!(
            "; items covered through children: {} — {}",
            plural(below.total, "item", "items"),
            set_breakdown(below)
        ));
    }
    format!("{line}\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use acquisition_plan::SyncPolicy;
    use acquisition_verbs::leagues::{PolicyRead, PolicyState};

    /// The status text over `r` as `status` prints it: with the offers
    /// its document carries, as this terminal sends them.
    fn render_status(
        r: &ListingReport,
        now: i64,
        expand: bool,
        account: &str,
        leagues: &str,
    ) -> String {
        // a test's account, typed: no index stands behind it
        let held: acquisition_verbs::LeaguesHeld =
            acquisition_verbs::LeaguesHeld::none(r.header.realm, &r.header.league);
        let mut covered = json!({});
        covered[r.header.league.as_str()] = json!({ "tabs": "all", "max_age_seconds": 86400 });
        let policy = PolicyRead {
            state: PolicyState::Set,
            revision: Some(1),
            policy: SyncPolicy::from_value(
                &json!({ "version": 3, "realms": { "pc": { "leagues": covered } } }),
            )
            .ok(),
        };
        let ways = onward::price_status(r, &held, &Selector::typed(account), &policy, expand);
        let offers = Offers::of(ways, &Terminal::typed(&["price", "status"]));
        super::render_status(r, now, expand, account, leagues, &offers)
    }

    /// The list's text as `list` prints it, as [`render_status`].
    fn render_list(view: &ListView, expand: bool, account: &str) -> String {
        let ways = onward::price_listed(view, &Selector::typed(account));
        let offers = Offers::of(ways, &Terminal::typed(&["price", "list"]));
        super::render_list(view, expand, account, &offers)
    }

    /// The show's text as `show` prints it, as [`render_status`].
    fn render_show(view: &ShowView, now: i64, bound: pricing::Bound, account: &str) -> String {
        let ways = onward::price_shown(view, &Selector::typed(account));
        let target = view.listing.subject.target.to_string();
        let offers = Offers::of(ways, &Terminal::typed(&["price", "show", &target]));
        super::render_show(view, now, bound, account, &offers)
    }
    use crate::real_scale_fixture;
    use acquisition_plan::listing::{GameText, ListFilter, resolve};
    use acquisition_store::{
        AnnotationRow, CharacterSnapshot, ItemSnapshot, ListingBasis, PricingSnapshot, TabSnapshot,
    };
    use serde_json::{Value, json};
    use std::time::Instant;

    fn tab(id: &str, parent: Option<&str>, name: &str, r#type: &str, public: bool) -> TabSnapshot {
        TabSnapshot {
            id: id.into(),
            parent: parent.map(str::to_string),
            name: name.into(),
            r#type: r#type.into(),
            idx: None,
            listed_at: Some(1_000),
            listed_response: Some(2),
            fetched_at: Some(1_100),
            metadata: if public {
                json!({ "public": true })
            } else {
                Value::Null
            },
            item_count: 0,
        }
    }

    fn item(id: &str, kind: &str, location: &str, note: Option<&str>) -> ItemSnapshot {
        ItemSnapshot {
            id: id.into(),
            location_kind: kind.into(),
            location_id: location.into(),
            container: Some("items".into()),
            socketed_in: None,
            name: String::new(),
            type_line: "Chaos Orb".into(),
            stack_size: Some(10),
            x: Some(0),
            y: Some(0),
            note: note.map(str::to_string),
            note_unread: false,
            inventory_id_unread: false,
            inventory_id: Some(
                if kind == "stash" {
                    "Stash1"
                } else {
                    "BodyArmour"
                }
                .into(),
            ),
            seen_response: Some(7),
            last_seen: 1_200,
        }
    }

    fn row(scope: &str, key: &str, value: Value, revision: i64) -> AnnotationRow {
        AnnotationRow {
            scope: scope.into(),
            key: key.into(),
            kind: "buyout".into(),
            value,
            revision,
            created_at: 900,
            created_at_age: None,
            updated_at: 950,
            updated_at_age: None,
            written_via: "cli".into(),
            actor: Some("tom".into()),
        }
    }

    /// A priced public tab with twelve items (one noted, one skipped by
    /// hand), a non-public priced map tab holding one item directly and
    /// one in its substash, a character wearing a noted item, and one row
    /// naming nothing here.
    fn snapshot() -> PricingSnapshot {
        let mut items = vec![item("i-worn", "character", "ch1", Some("~b/o 2 divine"))];
        for i in 0..12 {
            items.push(item(&format!("i-{i:02}"), "stash", "c1", None));
        }
        items[2].note = Some("~price 5 chaos".into()); // i-01, the row's item
        items.push(item("i-mapdirect", "stash", "m1", None));
        items.push(item("i-sub", "stash", "s1", None));
        PricingSnapshot {
            account_uuid: "u-1".into(),
            account_name: Some("tom".into()),
            realm: "pc".into(),
            league: "Standard".into(),
            taken_at: 2_000,
            stash_listing: Some(ListingBasis {
                response_id: 2,
                fetched_at: 1_000,
            }),
            tabs: vec![
                tab("c1", None, "~price 3 chaos (A)", "PremiumStash", true),
                tab(
                    "m1",
                    None,
                    "~price 1 divine (Remove-only)",
                    "MapStash",
                    false,
                ),
                tab("s1", Some("m1"), "1 (Remove-only)", "MapStash", false),
            ],
            character_listing: Some(ListingBasis {
                response_id: 3,
                fetched_at: 1_001,
            }),
            characters: vec![CharacterSnapshot {
                id: "ch1".into(),
                name: "Exile".into(),
                league: Some("Standard".into()),
                listed_at: Some(1_001),
                listed_response: Some(3),
                fetched_at: Some(1_101),
                listed: Value::Null,
                fetched: Value::Null,
            }],
            items,
            unreadable_buyouts: Vec::new(),
            buyouts: vec![
                row("item", "i-01", json!({ "version": 1, "type": "skip" }), 4),
                row("item", "i-gone", json!({ "version": 1, "type": "skip" }), 5),
            ],
        }
    }

    fn report() -> ListingReport {
        resolve(&snapshot()).unwrap()
    }

    /// C53 — `status` opens with the one answer, names the rows that
    /// change the next decision, ends with the next action; `--expand`
    /// adds the coverage, the accounting and the bases; an empty league
    /// says which nothing.
    #[test]
    fn c53_price_status_opens_with_one_line_and_ends_with_the_next_action() {
        let r = report();
        let leagues = "leagues: Standard (this); none other\n";
        let text = render_status(&r, 8_000, false, "a", leagues);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines[0],
            "15 items in Standard: 12 the game decides, 0 decided by hand, 3 nothing applies"
        );
        // C162: how old the facts are, over the non-folder containers
        let facts = "facts: 4 locations, 4 fetched (the oldest fetch 1h ago, pc · Standard / ~price 3 chaos (A); the newest 1h ago, pc · Standard / Exile (character)); stash listing 1h ago, characters listed 1h ago";
        assert_eq!(lines[1], facts);
        // what else the realm holds, after the facts
        assert_eq!(lines[2], leagues.trim_end());
        assert_eq!(
            lines[3],
            "sides: 1 priced by hand (0 by hand alone, 0 agree with the game's price, 1 conflict with it); 12 priced in game"
        );
        assert_eq!(
            lines[4],
            "3 items carry price text the trade site cannot see: a note on a character's item decides no price until the item is moved into a public stash tab, and a note or tab name in a tab that is not public decides none until the tab is made public in the game; `acq price list --account a --realm pc --league Standard --game-text residue` lists them"
        );
        assert_eq!(
            lines[5],
            "rows: 1 of 2 apply here; 1 name nothing in this league's facts, 0 unreadable, 0 for other leagues, 0 for other realms"
        );
        assert_eq!(
            lines[6],
            "next: `acq price list --account a --realm pc --league Standard --relation conflict --expand` names each conflict"
        );
        assert_eq!(lines.len(), 7, "{text}");
        assert!(!text.contains("parser"), "{text}");

        let text = render_status(&r, 8_000, true, "a", "");
        assert!(
            text.contains("game side: 2 priced tab names (1 public); 12 priced items in public tabs; note parser v2, currency table v1"),
            "{text}"
        );
        assert!(
            text.contains("by hand: 1 of 2 rows apply here; 0 items inherit"),
            "{text}"
        );
        assert!(
            text.contains("basis: stash listing response 2 1h ago, character listing response 3 1h ago; snapshot 1h ago"),
            "{text}"
        );
        assert!(
            text.contains(
                "rows naming nothing in this league's facts:\n  item/i-gone: skip, revision 5\n"
            ),
            "{text}"
        );

        // The invalid notes' line: what they are, that they have no
        // effect, and the list of them.
        let mut invalid = snapshot();
        invalid.items[3].note = Some("~price  chaos".into());
        let r = resolve(&invalid).unwrap();
        assert_eq!(r.counts.invalid_notes, 1);
        let text = render_status(&r, 8_000, false, "a", "");
        assert!(
            text.contains(
                "in game also: 0 items with a game-side ~skip statement in a public tab (a hand row nearer the item still applies), 1 note starts like a price and does not read as one (no effect: a hand row or its tab's name applies, where either does); `acq price list --account a --realm pc --league Standard --game-text invalid_note` lists them\n"
            ),
            "{text}"
        );

        // C146 and C81: the skip count is the game-side statements in
        // public tabs, and a hand row nearer the item still applies over
        // a tab's `~skip`; a tab that is not public states nothing, its
        // `~skip` is price text the site cannot see
        let mut skips = snapshot();
        skips
            .tabs
            .push(tab("k1", None, "~skip", "PremiumStash", true));
        for i in 0..2 {
            skips
                .items
                .push(item(&format!("i-k{i}"), "stash", "k1", None));
        }
        skips.buyouts.push(row(
            "item",
            "i-k0",
            json!({ "version": 1, "type": "exact", "amount": "3", "currency": "chaos" }),
            6,
        ));
        let text = render_status(&resolve(&skips).unwrap(), 8_000, false, "a", "");
        assert!(
            text.contains(
                "in game also: 2 items with a game-side ~skip statement in a public tab (a hand row nearer the item still applies; `acq price list --account a --realm pc --league Standard --game-text skip` lists them), 0 notes start like a price"
            ),
            "{text}"
        );
        skips.tabs.last_mut().unwrap().metadata = json!({});
        let r = resolve(&skips).unwrap();
        let text = render_status(&r, 8_000, false, "a", "");
        assert!(!text.contains("~skip statement"), "{text}");
        assert!(
            text.contains("5 items carry price text the trade site cannot see"),
            "{text}"
        );

        // Zeros collapse: no hand row drops the hand side's parenthesis,
        // and nothing priced on either side says so.
        let sides = |s: &PricingSnapshot| {
            render_status(&resolve(s).unwrap(), 8_000, false, "a", "")
                .lines()
                .find(|l| l.starts_with("sides: "))
                .map(str::to_string)
        };
        let mut no_rows = snapshot();
        no_rows.buyouts.clear();
        assert_eq!(
            sides(&no_rows).as_deref(),
            Some("sides: 0 priced by hand; 12 priced in game")
        );
        no_rows.items.retain(|i| i.location_id != "c1");
        assert_eq!(sides(&no_rows).as_deref(), Some("sides: nothing priced"));

        let mut empty = snapshot();
        empty.items.clear();
        let text = render_status(&resolve(&empty).unwrap(), 8_000, false, "a", "");
        // no items is not no locations: the full view's facts line
        assert!(text.starts_with(&format!("no items on record for Standard: 4 tabs and characters listed, 4 fetched, none with items\n{facts}\n")), "{text}");
        assert!(
            text.ends_with(
                "next: `acq refresh --plan --account a --realm pc --league Standard` shows what a refresh would fetch\n"
            ),
            "{text}"
        );
        // C146: the zero-item status's three branches, their guards
        // exclusive — neither listing and no location; neither listing
        // and locations; a listing — each opening sentence beside the
        // facts line, the fetched count the facts' own (else "nothing on
        // record" stands beside four fetched locations)
        let opening = |s: &PricingSnapshot| {
            let text = render_status(&resolve(s).unwrap(), 8_000, false, "a", "");
            let lines: Vec<String> = text.lines().take(2).map(str::to_string).collect();
            assert!(lines[1].starts_with("facts: "), "{text}");
            lines[0].clone()
        };
        let unfetched = |s: &mut PricingSnapshot| {
            for t in &mut s.tabs {
                t.fetched_at = None;
            }
            for c in &mut s.characters {
                c.fetched_at = None;
            }
        };
        // a listing, M 0
        let mut listed_unfetched = empty.clone();
        unfetched(&mut listed_unfetched);
        assert_eq!(
            opening(&listed_unfetched),
            "no items on record for Standard: 4 tabs and characters listed, none fetched, none with items"
        );
        // neither listing, locations, M > 0
        empty.stash_listing = None;
        empty.character_listing = None;
        let text = render_status(&resolve(&empty).unwrap(), 8_000, false, "a", "");
        assert!(
            text.starts_with(
                "no items on record for Standard: 4 locations, 4 fetched, none with items; no stash listing, no character listing\n\
                 facts: 4 locations, 4 fetched (the oldest fetch 1h ago, pc · Standard / ~price 3 chaos (A); the newest 1h ago, pc · Standard / Exile (character)); stash never listed, characters never listed\n"
            ),
            "{text}"
        );
        // neither listing, locations, M 0
        unfetched(&mut empty);
        assert_eq!(
            opening(&empty),
            "no items on record for Standard: 4 locations, none fetched, none with items; no stash listing, no character listing"
        );
        // neither listing, no location
        empty.tabs.clear();
        empty.characters.clear();
        assert_eq!(
            opening(&empty),
            "nothing on record for Standard: no stash listing, no character listing"
        );
    }

    /// C162 — the facts line's forms, chosen from the facts' own fields:
    /// one location named once; none fetched; no location, the lists'
    /// ages alone; nothing listed. Each listing is named where its kind
    /// is among the places.
    #[test]
    fn c162_the_status_facts_line_takes_its_form_from_the_facts() {
        let facts_line = |s: &PricingSnapshot| {
            render_status(&resolve(s).unwrap(), 8_000, false, "a", "")
                .lines()
                .find(|l| l.starts_with("facts: "))
                .map(str::to_string)
        };
        let mut one = snapshot();
        one.tabs.retain(|t| t.id == "c1");
        one.characters.clear();
        assert_eq!(
            facts_line(&one).as_deref(),
            Some(
                "facts: 1 location, 1 fetched (fetched 1h ago, pc · Standard / ~price 3 chaos (A)); stash listing 1h ago"
            )
        );
        let mut unfetched = snapshot();
        for t in &mut unfetched.tabs {
            t.fetched_at = None;
        }
        unfetched.characters.clear();
        assert_eq!(
            facts_line(&unfetched).as_deref(),
            Some("facts: 3 locations, none fetched; stash listing 1h ago")
        );
        let mut listed_only = snapshot();
        listed_only.items.clear();
        listed_only.tabs.clear();
        listed_only.characters.clear();
        assert_eq!(
            facts_line(&listed_only).as_deref(),
            Some("facts: no locations; stash listing 1h ago, characters listed 1h ago")
        );
        listed_only.stash_listing = None;
        listed_only.character_listing = None;
        assert_eq!(
            facts_line(&listed_only).as_deref(),
            Some("facts: nothing listed")
        );
    }

    /// C146 — a character's item carrying `~price 5 chaos` counts among the
    /// price text the trade site cannot see, and "until the tab is made
    /// public" is no remedy where a character has no tab to publish. The
    /// line gives each place its own remedy: the character's item moves
    /// into a public stash tab.
    #[test]
    fn c146_a_characters_priced_item_is_told_to_move_into_a_public_tab() {
        let mut s = snapshot();
        s.items.retain(|i| i.id == "i-worn");
        s.items[0].note = Some("~price 5 chaos".into());
        let r = resolve(&s).unwrap();
        assert_eq!(r.counts.residue, 1);
        let text = render_status(&r, 8_000, false, "a", "");
        assert!(
            text.contains(
                "1 item carries price text the trade site cannot see: a note on a character's item decides no price until the item is moved into a public stash tab, and a note or tab name in a tab that is not public decides none until the tab is made public in the game; `acq price list --account a --realm pc --league Standard --game-text residue` lists them\n"
            ),
            "{text}"
        );
    }

    /// C53 — `list` groups by container with the shared context said
    /// once; the document lists the first ten of the selection (the
    /// store's bound) and counts the whole on the first line, the ten
    /// grouped and listed, `--expand` every item with its texts; a
    /// filter that matches nothing says so.
    /// C151 — the status's "rows that cannot be read" line carries the
    /// command that clears the row at its revision, and that command
    /// parses as printed (never `clear` or `set` with realm and league
    /// flags neither takes), its target reading back through the verb's
    /// own parser; a row whose stored address no target reads back from
    /// (a `tab` keyed `pc`) is named with its fault alone, since the
    /// command would be refused as printed. The account is quoted for a
    /// shell as every printed command's is.
    #[test]
    fn c151_the_status_names_the_clear_that_removes_an_unreadable_row_and_it_parses() {
        use clap::Parser;
        let mut r = report();
        r.rows
            .unreadable
            .push(acquisition_plan::listing::RowProblem {
                scope: "item".into(),
                key: "i-bad".into(),
                revision: 7,
                why: "key must be a string at line 1 column 2".into(),
            });
        r.rows
            .unreadable
            .push(acquisition_plan::listing::RowProblem {
                scope: "tab".into(),
                key: "pc".into(),
                revision: 9,
                why: "a tab's address is realm/id".into(),
            });
        r.rows.unreadable_total = 2;
        let text = render_status(&r, 8_000, true, "a", "");
        let malformed = text
            .lines()
            .find(|l| l.starts_with("  tab/pc revision 9: a tab's address is realm/id"))
            .unwrap_or_else(|| panic!("{text}"));
        assert!(
            !malformed.contains('`'),
            "no command for an address no write can name: {malformed}"
        );
        let line = text
            .lines()
            .find(|l| l.starts_with("  item/i-bad revision 7: key must be a string"))
            .unwrap_or_else(|| panic!("{text}"));
        let printed = line
            .split_once('`')
            .and_then(|(_, rest)| rest.split_once('`'))
            .map(|(command, _)| command)
            .unwrap_or_else(|| panic!("no command on the line: {line}"));
        assert_eq!(
            printed,
            "acq price clear --account a item/i-bad --if-revision 7"
        );
        assert!(
            crate::cli::Cli::try_parse_from(printed.split_whitespace()).is_ok(),
            "clap refused the printed command: {printed}"
        );
        let target = printed
            .split_whitespace()
            .find(|w| w.contains('/'))
            .unwrap_or_else(|| panic!("no target word: {printed}"));
        assert_eq!(
            pricing::read_target(target).unwrap(),
            PriceTarget::Item { id: "i-bad".into() },
            "the printed target reads back through the verb's parser"
        );
    }

    #[test]
    fn c53_price_list_groups_by_container_and_lists_ten_or_fewer() {
        let r = report();
        let view = r.list_view(ListFilter::default()).unwrap();
        assert_eq!(view.listed, acquisition_store::bound::LISTED);
        let text = render_list(&view, false, "a");
        let lines: Vec<&str> = text.lines().collect();
        // The map-tab item and the character's are relation `none` now:
        // their price text is residue (C81), so the default leaves them out.
        // Twelve is more than ten: the whole counted, ten listed.
        assert_eq!(
            lines[0],
            "10 of 12 items listed in Standard: 11 in game only, 1 conflict; the 10 listed in 1 container"
        );
        assert!(
            lines[2].starts_with("~price 3 chaos (A) (3 chaos, public)  10 items: ")
                && lines[2].ends_with("  tab/pc/c1"),
            "{text}"
        );
        assert_eq!(
            text.matches("\n  game_only ").count() + text.matches("\n  conflict ").count(),
            10,
            "{text}"
        );
        assert_eq!(
            lines.last().copied(),
            Some(
                "next: `acq --account a price list --expand` lists every item; `acq price show --account a --realm pc --league Standard item/<id>` is one"
            )
        );

        let view = r
            .list_view(ListFilter {
                expand: true,
                ..ListFilter::default()
            })
            .unwrap();
        assert_eq!(
            render_list(&view, false, "a").lines().next(),
            Some("12 items listed in Standard: 11 in game only, 1 conflict; in 1 container")
        );
        let text = render_list(&view, true, "a");
        assert!(
            text.contains(
                "  conflict     game  skip               5 chaos            Chaos Orb x10"
            ),
            "{text}"
        );
        assert!(
            text.contains("      note \"~price 5 chaos\" reads 5 chaos\n"),
            "{text}"
        );
        assert!(
            text.contains("      tab c1 \"~price 3 chaos (A)\" reads 3 chaos, public\n"),
            "{text}"
        );
        assert!(text.contains("      row item/i-01 revision 4\n"), "{text}");
        assert!(
            text.contains(
                "      effective: 5 chaos in game: the game wins a tie with the row on the item\n"
            ),
            "{text}"
        );
        assert_eq!(text.matches("      tab c1 ").count(), 12, "{text}");

        // The residue items, under `--relation none`: a substash labelled
        // under its parent's name, the character last.
        let view = r
            .list_view(ListFilter {
                relation: Some(Relation::None),
                ..ListFilter::default()
            })
            .unwrap();
        let text = render_list(&view, false, "a");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines[0],
            "3 items listed in Standard with relation none: 3 unpriced; in 3 containers"
        );
        assert_eq!(
            lines[1],
            "  relation     wins  by hand            in game            item                                     id"
        );
        assert_eq!(
            lines[2],
            "~price 1 divine (Remove-only) (not public)  1 item: 1 unpriced  tab/pc/m1"
        );
        assert!(lines[3].ends_with("i-mapdirect"), "{}", lines[3]);
        assert_eq!(
            lines[4],
            "~price 1 divine (Remove-only) / 1 (Remove-only) (not public)  1 item: 1 unpriced  substash/pc/m1/s1"
        );
        assert!(
            lines[5].starts_with(
                "  none         -     -                  -                  Chaos Orb x10"
            ),
            "{}",
            lines[5]
        );
        assert!(lines[5].ends_with("i-sub"), "{}", lines[5]);
        assert_eq!(lines[6], "Exile  1 item: 1 unpriced  character/ch1");
        assert!(lines[7].ends_with("i-worn"), "{}", lines[7]);

        // The same three under the status's own words: the price
        // text the trade site cannot see, the count the status prints.
        let view = r
            .list_view(ListFilter {
                game_text: Some(GameText::Residue),
                ..ListFilter::default()
            })
            .unwrap();
        assert_eq!(
            render_list(&view, false, "a").lines().next(),
            Some(
                "3 items listed in Standard with price text the trade site cannot see: 3 unpriced; in 3 containers"
            )
        );
        // and a note that does not read, none here, says which nothing
        let view = r
            .list_view(ListFilter {
                game_text: Some(GameText::InvalidNote),
                ..ListFilter::default()
            })
            .unwrap();
        assert_eq!(
            render_list(&view, false, "a"),
            "15 items on record, none match for Standard with a note that starts like a price and does not read as one\nnext: `acq price status --account a --realm pc --league Standard` says what is on record\n"
        );

        let view = r
            .list_view(ListFilter {
                relation: Some(Relation::Agree),
                ..ListFilter::default()
            })
            .unwrap();
        let text = render_list(&view, false, "a");
        assert_eq!(
            text,
            "15 items on record, none match for Standard with relation agree\nnext: `acq price status --account a --realm pc --league Standard` says what is on record\n"
        );
    }

    /// `show` puts the raw note beside its parse and
    /// the tab name beside its reading, names the row and its revision,
    /// and summarizes a container's items under it.
    #[test]
    fn the_raw_note_sits_beside_the_parse_in_show() {
        let r = report();
        let show = |target: PriceTarget| r.show_view(&target).unwrap();
        let l = show(PriceTarget::Item { id: "i-01".into() });
        let text = render_show(
            &l.clone().bounded(None, false),
            8_000,
            pricing::Bound::default(),
            "a",
        );
        assert_eq!(
            text,
            "item/i-01: Chaos Orb x10  in \"~price 3 chaos (A)\" tab/pc/c1\n\
             relation conflict: by hand: skip; in game: 5 chaos\n\
             effective: 5 chaos — 5 chaos in game: the game wins a tie with the row on the item\n\
             by hand: skip (own row, revision 4, set 1h ago)\n\
             in game: 5 chaos from the note\n\
             \x20 note \"~price 5 chaos\" reads 5 chaos\n\
             \x20 tab c1 \"~price 3 chaos (A)\" reads 3 chaos, public\n\
             next: `acq price list --account a --realm pc --league Standard --in tab/pc/c1` is its neighbours\n"
        );
        let text = render_show(
            &l,
            8_000,
            pricing::Bound {
                limit: None,
                expand: true,
            },
            "a",
        );
        assert!(text.contains("set 1h ago via cli as tom)"), "{text}");
        assert!(text.contains("chain: item/i-01 > tab/pc/c1\n"), "{text}");
        assert!(
            text.contains(
                "basis: response 7 1h ago; note parser v2, currency table v1; snapshot 1h ago\n"
            ),
            "{text}"
        );

        // A substash item: its own name beside the parent's reading.
        let l = show(PriceTarget::Item { id: "i-sub".into() });
        let text = render_show(
            &l.clone().bounded(None, false),
            8_000,
            pricing::Bound::default(),
            "a",
        );
        assert!(
            text.contains("in game: none (price text the trade site cannot see, in a tab that is not public or on a character: it decides nothing)\n  tab m1 \"~price 1 divine (Remove-only)\" reads 1 divine, not public\n  substash \"1 (Remove-only)\" (its parent's name and public are read)\n"),
            "{text}"
        );
        assert!(
            text.contains("effective: none — nothing applies: the price text in game is not where the index can see it\n"),
            "{text}"
        );
        // the no-row line's words are golden price_json/list_show_and_refusals's

        // A character item: no stash to publish.
        let l = show(PriceTarget::Item {
            id: "i-worn".into(),
        });
        let text = render_show(
            &l.clone().bounded(None, false),
            8_000,
            pricing::Bound::default(),
            "a",
        );
        assert!(
            text.contains("  no tab name read: no stash to publish\n"),
            "{text}"
        );

        // A container: the items under it, counted past ten.
        let l = show(PriceTarget::Tab {
            realm: Realm::Pc,
            id: "c1".into(),
        });
        let text = render_show(
            &l.clone().bounded(None, false),
            8_000,
            pricing::Bound::default(),
            "a",
        );
        assert!(
            text.starts_with("tab/pc/c1: ~price 3 chaos (A) (PremiumStash)\nrelation game_only: in game: 3 chaos; no row applies\neffective: 3 chaos — 3 chaos in game; no row applies\n"),
            "{text}"
        );
        assert!(
            text.contains("items here: 12 items — 11 in game only, 1 conflict\n"),
            "{text}"
        );
        assert!(!text.contains("covered through children"), "{text}");
        assert!(
            text.ends_with("next: `acq --account a price show --expand tab/pc/c1` lists every item of both sets; `acq price list --account a --realm pc --league Standard --in tab/pc/c1 --expand` is the filtered route, every item physically here a price applies to (`--covered-by` the covered set)\n"),
            "{text}"
        );
        let text = render_show(
            &l,
            8_000,
            pricing::Bound {
                limit: None,
                expand: true,
            },
            "a",
        );
        assert_eq!(text.matches("\n  game_only ").count(), 11, "{text}");
        // A mixed parent tab: its own item here and its substash's covered
        // (C70), each set listed under its own line.
        let l = show(PriceTarget::Tab {
            realm: Realm::Pc,
            id: "m1".into(),
        });
        let text = render_show(
            &l.clone().bounded(None, false),
            8_000,
            pricing::Bound::default(),
            "a",
        );
        assert!(
            text.contains("items here: 1 item — 1 unpriced\nitems covered through children: 1 item — 1 unpriced\n"),
            "{text}"
        );
        let direct = text.find("i-mapdirect\n").unwrap();
        let covered_head = text.find("covered through children:\n").unwrap();
        let sub = text.find("i-sub\n").unwrap();
        assert!(direct < covered_head && covered_head < sub, "{text}");
    }

    /// C35 — intent stays visible with no facts: the empty-league status
    /// still reports the rows and picks its next action from them.
    #[test]
    fn c35_an_empty_league_still_reports_its_rows() {
        let mut empty = snapshot();
        empty.items.clear();
        empty.buyouts.push(AnnotationRow {
            scope: "item".into(),
            key: "i-new".into(),
            kind: "buyout".into(),
            value: json!({ "version": 9, "type": "exact" }),
            revision: 7,
            created_at: 900,
            created_at_age: None,
            updated_at: 950,
            updated_at_age: None,
            written_via: "cli".into(),
            actor: None,
        });
        let r = resolve(&empty).unwrap();
        let text = render_status(&r, 8_000, false, "a", "");
        assert_eq!(
            text,
            "no items on record for Standard: 4 tabs and characters listed, 4 fetched, none with items\n\
             facts: 4 locations, 4 fetched (the oldest fetch 1h ago, pc · Standard / ~price 3 chaos (A); the newest 1h ago, pc · Standard / Exile (character)); stash listing 1h ago, characters listed 1h ago\n\
             rows: 0 of 3 apply here; 2 name nothing in this league's facts, 1 unreadable, 0 for other leagues, 0 for other realms\n\
             next: `acq --account a price status --expand` lists the rows that cannot be read\n"
        );
        let text = render_status(&r, 8_000, true, "a", "");
        assert!(
            text.contains("rows that cannot be read:\n  item/i-new revision 7:"),
            "{text}"
        );
        assert!(
            text.contains("rows naming nothing in this league's facts:\n  item/i-01: skip, revision 4\n  item/i-gone: skip, revision 5\n"),
            "{text}"
        );
    }

    /// C53, C78 — the receipt's text says what the target is now and
    /// what it was, and ends with the action that undoes it: the prior
    /// value as `set` words, with `--if-revision` naming the revision
    /// just written after a replacement (so it undoes this write and not
    /// a later one), a create after a clear; a prior this build cannot
    /// read is shown as its JSON and promised no undo.
    #[test]
    fn the_write_receipt_says_what_was_and_how_to_put_it_back() {
        let target = PriceTarget::Item { id: "i1".into() };
        let row = |value: Value, revision: i64| AnnotationRow {
            scope: "item".into(),
            key: "i1".into(),
            kind: "buyout".into(),
            value,
            revision,
            created_at: 0,
            created_at_age: None,
            updated_at: 0,
            updated_at_age: None,
            written_via: "cli".into(),
            actor: None,
        };
        let exact = json!({ "version": 1, "type": "exact", "amount": "12.5", "currency": "chaos" });
        let bo =
            json!({ "version": 1, "type": "negotiable", "amount": "1/5", "currency": "divine" });
        let created = PriceWrite {
            target: target.clone(),
            written: Some(row(exact.clone(), 1)),
            prior: None,
            prior_unreadable: None,
            revision: 1,
        };
        assert_eq!(
            render_write(&created, true, None, None, None, &Selector::typed("a")),
            "item/i1: 12.5 chaos (revision 1), was unset\n\
             next: `acq price show item/i1 --account a` reads it beside the game side; \
             `acq price clear --account a item/i1 --if-revision 1` undoes it\n"
        );
        // A target the facts do not hold is noted between the row and the
        // next step, never refused (C64), and has no show to offer; one they do says nothing.
        assert_eq!(
            render_write(
                &created,
                true,
                Some(true),
                None,
                None,
                &Selector::typed("a")
            ),
            render_write(&created, true, None, None, None, &Selector::typed("a"))
        );
        assert_eq!(
            render_write(
                &created,
                false,
                Some(false),
                None,
                None,
                &Selector::typed("a")
            ),
            "item/i1: 12.5 chaos (revision 1), was unset\n\
             note: the facts hold no item/i1 (not fetched yet, or a typo); the row stands, \
             and a price status counts it under \"name nothing in this league's facts\"\n\
             next: `acq price clear --account a item/i1 --if-revision 1` undoes it\n"
        );
        // Every command carries the account the command ran with, quoted
        // for the shell that runs it as printed.
        assert_eq!(
            render_write(
                &created,
                true,
                None,
                None,
                None,
                &Selector::typed("Alice#1234")
            ),
            "item/i1: 12.5 chaos (revision 1), was unset\n\
             next: `acq price show item/i1 --account 'Alice#1234'` reads it beside the game side; \
             `acq price clear --account 'Alice#1234' item/i1 --if-revision 1` undoes it\n"
        );
        let replaced = PriceWrite {
            target: target.clone(),
            written: Some(row(bo.clone(), 2)),
            prior: Some(row(exact.clone(), 1)),
            prior_unreadable: None,
            revision: 2,
        };
        assert_eq!(
            render_write(&replaced, true, None, None, None, &Selector::typed("a")),
            "item/i1: 1/5 divine b/o (revision 2), was 12.5 chaos (revision 1)\n\
             next: `acq price show item/i1 --account a` reads it beside the game side; \
             `acq price set --account a item/i1 exact 12.5 chaos --if-revision 2` puts the prior back; \
             `acq price clear --account a item/i1 --if-revision 2` clears it: no price by hand\n"
        );
        let cleared = PriceWrite {
            target: target.clone(),
            written: None,
            prior: Some(row(bo, 2)),
            prior_unreadable: None,
            revision: 3,
        };
        assert_eq!(
            render_write(&cleared, true, None, None, None, &Selector::typed("a")),
            "item/i1: cleared, was 1/5 divine b/o (revision 2)\n\
             next: `acq price set --account a item/i1 negotiable 1/5 divine --if-revision 0` puts it back \
             (a create, which lands only where no price stands; the row's count continues past the clear)\n"
        );
        let newer = json!({ "version": 9, "type": "auction" });
        let unreadable = PriceWrite {
            target,
            written: None,
            prior: Some(row(newer, 3)),
            prior_unreadable: None,
            revision: 4,
        };
        let text = render_write(&unreadable, true, None, None, None, &Selector::typed("a"));
        assert!(
            text.starts_with(
                "item/i1: cleared, was an unreadable value {\"version\":9,\"type\":\"auction\"} (revision 3)\n"
            ),
            "{text}"
        );
        assert!(
            text.ends_with(
                "next: the cleared value cannot be put back: this build cannot read it\n"
            ),
            "{text}"
        );
        let overwritten = PriceWrite {
            target: PriceTarget::Item { id: "i1".into() },
            written: Some(row(exact, 4)),
            prior: Some(row(json!({ "version": 9, "type": "auction" }), 3)),
            prior_unreadable: None,
            revision: 4,
        };
        let text = render_write(&overwritten, true, None, None, None, &Selector::typed("a"));
        assert!(
            text.ends_with(
                "next: `acq price show item/i1 --account a` reads it beside the game side; \
                 the prior cannot be put back: this build cannot read it; \
                 `acq price clear --account a item/i1 --if-revision 4` clears it: no price by hand\n"
            ),
            "{text}"
        );
    }

    /// The listing state's audit views over the real-scale fixture tiled
    /// to 32k items: `list --effective none --expand` — every item nothing
    /// applies to, each with its texts — `show --expand` on the owner's
    /// test tab, and `status --expand`. Measured in a debug build: 300 ms,
    /// 7 ms and under a millisecond. The time is printed, never asserted
    /// (C137: no test asserts a wall-clock bound a slow machine can miss),
    /// and each view still says everything it has.
    #[test]
    fn c53_the_expanded_list_show_and_status_say_everything_over_the_owners_league_tiled() {
        let s = real_scale_fixture::tiled(16);
        let r = resolve(&s).unwrap();
        let tab = real_scale_fixture::owners_test_tab(&s);
        let now = s.taken_at;

        let t = Instant::now();
        let view = r
            .list_view(ListFilter {
                effective: Some("none".into()),
                expand: true,
                ..Default::default()
            })
            .unwrap();
        let list = render_list(&view, true, "a");
        let show = r.show_view(&tab).unwrap();
        let shown = render_show(
            &show,
            now,
            pricing::Bound {
                limit: None,
                expand: true,
            },
            "a",
        );
        let status = render_status(&r, now, true, "a", "");
        let took = t.elapsed();
        eprintln!(
            "the expanded views took {took:?} over {} items",
            r.counts.items
        );

        assert_eq!(r.counts.items, 1977 * 16);
        assert_eq!(view.items.len(), 1889 * 16);
        assert!(
            list.starts_with(&format!(
                "{} items listed in Standard decided by none: ",
                view.items.len()
            )),
            "{}",
            list.lines().next().unwrap()
        );
        assert_eq!(
            list.lines().filter(|l| l.starts_with("  none ")).count(),
            view.items.len()
        );
        assert_eq!(show.items_here.len(), 80 * 16);
        // A line per item and its texts under it: the 50 notes' lines
        // per copy, and the effective line under every item.
        assert_eq!(
            shown
                .lines()
                .filter(|l| l.starts_with("      effective: "))
                .count(),
            show.items_here.len()
        );
        assert_eq!(
            shown
                .lines()
                .filter(|l| l.starts_with("      note "))
                .count(),
            50 * 16
        );
        assert!(
            status.starts_with(&format!("{} items in Standard: ", r.counts.items)),
            "{}",
            status.lines().next().unwrap()
        );
    }
}
