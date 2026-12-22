//! The pricing verbs as every frontend asks them (C46): `acq price
//! status | show | list | set | clear`, `acq shop render` and `acq
//! reference currency` on the CLI, and the MCP's `price_*`,
//! `shop_render` and `reference_currency` tools, call these functions and
//! print or return what they give back — the documents the CLI's `--json`
//! prints — so the two surfaces cannot answer one request two ways.
//! Nothing here prints, resolves an account or reads a file: a frontend
//! opens the selected account's facts and intent and hands them in.
//!
//! The one difference between the surfaces is a frontend's own and is
//! named here as [`Expect`]: what a write that names no revision means.
//! The CLI's is [`Expect::Current`], replace whatever is stored, read just
//! before the write; the MCP's is [`Expect::Create`], C52's create-only
//! form, so an agent never replaces or clears a row it has not read.
//!
//! # As built
//!
//! - The refusals are anyhow errors in the CLI's words, since they were
//!   the CLI's first: a frontend reports the message whole (C11). The
//!   ones an agent branches on carry a [`Refused`] — `kind: "conflict"`
//!   with the row's current `revision` for a write refused for its
//!   revision, `kind: "not_found"` for a target the facts do not hold —
//!   which both frontends add to the failure document (C11). A refusal
//!   speaks the verb's words, never the store's (C116): a price at a
//!   revision, a price that was cleared.
//! - A cleared row keeps counting: its tombstone holds a revision and the
//!   next write's continues from it, so a refusal over one names it.
//! - The place a verb reads with its realm or league not given is the one
//!   the facts hold the named targets in, so an address an answer printed
//!   reads back as printed, else the only one held ([`crate::place`]). A
//!   target held nowhere is `not_found`, whatever place settles.
//! - A tab or substash address carries its realm, and a realm given
//!   beside it must agree ([`realm_of`]).
//! - A row on a target the facts do not hold is listed whole by
//!   [`report`] (`rows.unmatched`, the manual side's shape), since no
//!   listing carries it (C35); [`show`] stays a subject of the facts and
//!   refuses such a target saying it has a row and where it is listed.
//! - A blind write never lands over a row this build cannot read
//!   ([`Expect::Current`]): the prior would be intent it cannot restore.
//! - What a set must refuse on is read before the write: [`set`] reads
//!   whether the facts hold the target and the substash note first, so
//!   a read that fails there refuses before anything changes. A target
//!   the facts do not hold is noted, never refused (C64).
//! - What a container's receipt counts is read after the write, and
//!   never fails it: a read that cannot answer leaves the receipt whole
//!   with `counts_unavailable` in place of the counts ([`Uncounted`]),
//!   its follow-up read the bare `price show`, which finds where the
//!   facts hold the target when it runs.

use std::str::FromStr;

use acquisition_protocol::realm::Realm;
use acquisition_store::{
    AnnotationError, AnnotationRow, Annotations, FactAddress, IntentValue, Provenance, Selector,
    Store, check_value,
};
use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde_json::{Value, json};

use crate::currency::{Currency, CurrencyTable, table};
use crate::listing::{
    GameText, ListFilter, ListView, ListingReport, ManualSide, Relation, SetCounts, ShowView,
    resolve,
};
use crate::place::{self, Found, Place, PlaceNeeded, Places};
use crate::price::{
    BUYOUT_KIND, BUYOUT_VERSION, Buyout, PriceTarget, PriceWrite, PriceWriteError, clear_buyout,
    set_buyout,
};
use crate::shop::{ITEMS_TOKEN, Page, PolicySource, RenderOptions, ShopRender, render};
use crate::{StoredPolicy, plan_refresh, stored_policy};

/// A refusal an agent branches on, beside its words (C11): what kind it
/// is, and for a write refused for its revision the row's revision now
/// — a live row's, or the one a clear left — or none when no row was
/// ever written, with the live row itself; for a target the facts do not
/// hold, the target and where it was looked for ([`Missing`]). Found in
/// an error's chain by [`Refused::find`]; its [`Refused::fields`] join
/// the failure document on both surfaces, and the verbs' one refusal
/// shape makes its offers from [`Missing`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    pub kind: RefusedKind,
    pub message: String,
}

/// The kinds of [`Refused`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusedKind {
    /// A write refused for its revision; `revision` is the row's now,
    /// and `current` the stored row as it stands — `show`'s `manual`, its
    /// `updated_at` in words at the refusal's time (C163) — where
    /// a live row stands and this build reads its value: none where a
    /// clear left the revision or no row was ever written.
    Conflict {
        revision: Option<i64>,
        current: Option<Box<ManualSide>>,
        /// The write asked, re-aimed at the revision a write over the
        /// target names now: a live row's, which this build reads, or 0,
        /// the create, where no row stands and a price was asked. None
        /// for a clear with nothing to clear, for a row this build
        /// cannot read, which is never offered blind (C151), and at the
        /// last revision a row can take, which no write follows. The one
        /// refusal shape offers it.
        retry: Option<Box<Retry>>,
        /// The read-back the words name, where they name
        /// one and the facts could be read.
        shown: Option<Box<Missing>>,
    },
    /// A target the facts do not hold.
    NotFound(Box<Missing>),
    /// A realm or a league left unnamed that what is held does not settle
    /// (C235, the unnamed place).
    Place(Box<PlaceNeeded>),
    /// A blind write over a row this build cannot read, never replaced
    /// blind (C151): kind `refused`, as it was before it carried the
    /// read-back that names the row.
    Blind(Option<Box<Missing>>),
    /// A currency word the table does not hold, or a priced type with
    /// none: kind `refused`, the table's listing its way on.
    Currency,
}

/// A refused write as it would land now: its target, the account it ran
/// as, the price it asked (none: a clear), and the revision to name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Retry {
    pub target: PriceTarget,
    pub account: Selector,
    pub value: Option<Buyout>,
    pub if_revision: i64,
}

/// What a `not_found` refusal, or a write's read-back,
/// knows of the request it refused: the
/// target, and the scope it was
/// looked for in as the verb resolved it — the account it ran as, and the
/// realm and the league where one place was settled — with where else the
/// facts hold the target and the row of its own it has. The offers that would find it are made
/// from these, carried from where the refusal is made, never by reading
/// the scope again: a target names no league, an item or a character no
/// realm, and a request may have named neither.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Missing {
    pub target: PriceTarget,
    pub account: Selector,
    /// The realm named or settled; none where it was looked for in all.
    pub realm: Option<Realm>,
    /// The league it was looked for in, beside a realm; none where no one
    /// place was settled.
    pub league: Option<String>,
    /// The realms and leagues the facts hold the target in, if any, this
    /// scope apart: an item's or a character's address names no realm, so
    /// one held in another realm is found there too.
    pub elsewhere: Places,
    /// The revision of a row of the target's own, which no listing
    /// carries.
    pub own_row: Option<i64>,
    /// The places whose pricing state lists that row: the one looked in,
    /// else each the request could mean.
    pub listed_in: Places,
}

impl Refused {
    fn conflict(
        current: Conflicting,
        target: &PriceTarget,
        asked: &Asked,
        message: Shows,
    ) -> anyhow::Error {
        let (message, shown) = match message {
            Shows::ReadBack(message, back) => (message, back.0.ok()),
            Shows::Nothing(message) => (message, None),
        };
        let retry_at = match (&current, asked.verb) {
            (Conflicting::Live(row), _) if check_value::<Buyout>(&row.value).is_ok() => {
                takes_another(row.revision).then_some(row.revision)
            }
            (Conflicting::Cleared(left), Verb::Set(_)) => {
                left.is_none_or(takes_another).then_some(0)
            }
            _ => None,
        };
        let retry = retry_at.map(|if_revision| {
            Box::new(Retry {
                target: target.clone(),
                account: asked.account.clone(),
                value: match asked.verb {
                    Verb::Set(value) => Some(value.clone()),
                    Verb::Clear => None,
                },
                if_revision,
            })
        });
        let (revision, current) = match current {
            Conflicting::Live(row) => (
                Some(row.revision),
                check_value::<Buyout>(&row.value).ok().map(|value| {
                    Box::new(ManualSide {
                        value,
                        from: target.clone(),
                        inherited: false,
                        revision: row.revision,
                        updated_at: row.updated_at,
                        updated_at_age: Some(acquisition_store::age::ago(
                            acquisition_store::now(),
                            Some(row.updated_at),
                        )),
                        written_via: row.written_via.clone(),
                        actor: row.actor.clone(),
                    })
                }),
            ),
            Conflicting::Cleared(revision) => (revision, None),
            Conflicting::Unreadable(revision) => (Some(revision), None),
        };
        anyhow::Error::new(Refused {
            kind: RefusedKind::Conflict {
                revision,
                current,
                retry,
                shown,
            },
            message,
        })
    }

    /// The refusal an error carries, if any.
    pub fn find(e: &anyhow::Error) -> Option<&Refused> {
        e.chain().find_map(|c| c.downcast_ref::<Refused>())
    }

    /// The fields a failure document adds beside `error`: `kind`, and
    /// for a conflict `revision` (null when no row was ever written:
    /// C11's field, kept) and `current`, the stored row as it stands,
    /// `show`'s `manual` with its age words (C163) — absent, never null,
    /// where none stands. For a target the facts hold, those places, and
    /// for a place left unnamed those that fit: `places`, `total` and
    /// `left_out` ([`Places`]).
    pub fn fields(&self) -> serde_json::Map<String, Value> {
        let mut out = serde_json::Map::new();
        match &self.kind {
            RefusedKind::Conflict {
                revision,
                current,
                shown,
                ..
            } => {
                out.insert("kind".into(), json!("conflict"));
                out.insert("revision".into(), json!(revision));
                if let Some(current) = current {
                    out.insert("current".into(), json!(current));
                }
                if let Some(back) = shown {
                    out.extend(back.elsewhere.fields());
                }
            }
            RefusedKind::NotFound(missing) => {
                out.insert("kind".into(), json!("not_found"));
                out.extend(missing.elsewhere.fields());
            }
            RefusedKind::Place(needed) => {
                out.insert("kind".into(), json!(needed.kind()));
                out.extend(needed.places.fields());
            }
            RefusedKind::Blind(back) => {
                out.insert("kind".into(), json!("refused"));
                if let Some(back) = back {
                    out.extend(back.elsewhere.fields());
                }
            }
            RefusedKind::Currency => {
                out.insert("kind".into(), json!("refused"));
            }
        }
        out
    }
}

/// A conflict's words, and the read-back they name, if any.
enum Shows {
    ReadBack(String, ReadBack),
    Nothing(String),
}

/// The read-back a write's refusal names: the target's `show` wherever
/// the facts hold it, or held nowhere what finds it, from the scope a
/// `not_found` carries; else why the facts say neither. A write resolves
/// no place, so each is offered (C235).
struct ReadBack(Result<Box<Missing>, String>);

impl ReadBack {
    /// Its words, `reads` being what the show does ("reads it").
    fn says(&self, reads: &str) -> String {
        match &self.0 {
            Err(why) => format!("the facts could not be read ({why}), so no show {reads}"),
            Ok(back) if back.elsewhere.is_empty() => {
                let none = format!("no place holds it, so no show {reads}");
                match back.own_row.is_none() || back.listed_in.is_empty() {
                    true => none,
                    false => format!(
                        "{none}: the pricing state of {} lists its row",
                        back.listed_in.said()
                    ),
                }
            }
            Ok(back) if back.elsewhere.unread() => format!(
                "its show {reads} with `realm` {} and a `league` you name, none being held there",
                back.elsewhere.said()
            ),
            Ok(back) if back.elsewhere.len() > 1 => format!(
                "its show {reads} in each place that holds it: {}",
                back.elsewhere.said()
            ),
            Ok(_) => format!("its show {reads}"),
        }
    }
}

/// Whether a write can follow a row, or a clear, at `revision`: each
/// takes the next one, and the store refuses past the last.
fn takes_another(revision: i64) -> bool {
    revision < i64::MAX
}

/// `way`, the write a refusal's words name over `revision`, or that none
/// can follow it.
fn onward(revision: i64, way: String) -> String {
    match takes_another(revision) {
        true => way,
        false => format!(
            "revision {revision} is the last a row can take, so no write replaces or clears it"
        ),
    }
}

/// The row a write was refused over: the live row the store reported,
/// or the revision a clear left (none when no row was ever written).
enum Conflicting<'a> {
    Live(&'a AnnotationRow),
    Cleared(Option<i64>),
    /// A live row this build cannot read (C151): its revision, and no
    /// `current`, since no value can be shown.
    Unreadable(i64),
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Refused {}

/// The league `status` and `shop render` read when none is given.
pub const DEFAULT_LEAGUE: &str = "Standard";

/// The state of one (realm, league), from one account's facts and intent.
pub fn report(
    store: &Store,
    annotations: &Annotations,
    realm: Realm,
    league: &str,
) -> Result<ListingReport> {
    let snapshot = store.pricing_snapshot(realm.as_str(), league, annotations)?;
    let mut report = resolve(&snapshot).context("resolving the listing state")?;
    report.place_other_leagues(|target| {
        store
            .leagues_of(&FactAddress::from(target))
            .map(|leagues| leagues.iter().any(|l| l != league))
    })?;
    Ok(report)
}

/// Where the facts hold `target` live, sorted: the one reader of it, for
/// the place a verb is not given, a receipt's counts, and the refusals
/// that name where a target is. A character the listing gave no league,
/// and an item it wears, is in every league's report of its realm: it is
/// held in the league `named`, else in each its realm holds
/// ([`Store::leagues_read`]); with none of either, in the realm alone.
fn held_places(store: &Store, target: &PriceTarget, named: Option<&str>) -> Result<Vec<Place>> {
    let mut places: Vec<(Realm, Option<String>)> = Vec::new();
    for (word, league) in store
        .places_of(&FactAddress::from(target))
        .context("reading where the facts hold the target")?
    {
        let Some(realm) = Realm::parse(&word) else {
            continue;
        };
        let leagues = store.leagues_read(&word, league.as_deref().or(named))?;
        match leagues.is_empty() {
            true => places.push((realm, None)),
            false => places.extend(leagues.into_iter().map(|league| (realm, Some(league)))),
        }
    }
    places.sort();
    places.dedup();
    Ok(places
        .iter()
        .map(|(realm, league)| Place::at(*realm, league.as_deref()))
        .collect())
}

/// Every place the facts hold, and the policy that covers some of them:
/// none where none is stored or this build cannot read it.
fn held_and_covered(
    store: &Store,
    annotations: &Annotations,
) -> Result<(Vec<Place>, Option<crate::SyncPolicy>)> {
    let policy = match stored_policy(annotations)? {
        StoredPolicy::Set { policy, .. } => Some(policy),
        StoredPolicy::NotSet | StoredPolicy::Unreadable { .. } => None,
    };
    Ok((place::of_facts(store, policy.as_ref())?, policy))
}

/// A target address as one word, or the grammar to type — and, for a
/// bare id as `search` and `show` print one, the two readings it may be,
/// filled in: an item's and a character's ids are alike, so neither is
/// guessed.
pub fn read_target(word: &str) -> Result<PriceTarget> {
    PriceTarget::from_str(word).map_err(|e| {
        let readings = if word.contains('/') || word.is_empty() {
            String::new()
        } else {
            format!("; as an item, item/{word}; as a character, character/{word}")
        };
        anyhow::anyhow!(
            "{e}; a target is one word: item/<id>, character/<id>, tab/<realm>/<id> or substash/<realm>/<parent>/<id>{readings}"
        )
    })
}

/// The realm a request names: the one given, or the one a tab or substash
/// address carries, which must agree with it and with the other's; none
/// where nothing names one.
pub fn realm_of(targets: &[&PriceTarget], given: Option<Realm>) -> Result<Option<Realm>> {
    let mut realm = given;
    for t in targets {
        if let PriceTarget::Tab { realm: r, .. } | PriceTarget::Substash { realm: r, .. } = t {
            match realm {
                Some(have) if have != *r => {
                    bail!("{t} is a {r} address; {have} was given (`realm` or another address)")
                }
                _ => realm = Some(*r),
            }
        }
    }
    Ok(realm)
}

/// The place `show` and `list` read (C235, the unnamed place): the realm
/// their targets' addresses carry is named, and the places the facts hold
/// every target in narrow the rest (C236). Where no one place settles, a
/// target the facts hold nowhere, or nowhere that agrees with what is
/// named, is `not_found`: which place was meant is not the mistake.
/// Targets no one place holds together are refused with where each is. A
/// character with no league, in a realm that holds none, is refused for
/// the league: with one named, that league's report carries it.
fn placed(
    store: &Store,
    annotations: &Annotations,
    targets: &[&PriceTarget],
    realm: Option<Realm>,
    league: Option<&str>,
    account: &Selector,
) -> Result<(Realm, String)> {
    let realm = realm_of(targets, realm)?;
    if let (Some(realm), Some(league)) = (realm, league) {
        return Ok((realm, league.to_string()));
    }
    let (held, policy) = held_and_covered(store, annotations)?;
    let policy = policy.as_ref();
    let held_in = targets
        .iter()
        .map(|t| held_places(store, t, league))
        .collect::<Result<Vec<Vec<Place>>>>()?;
    let unplaced = held_in
        .iter()
        .flatten()
        .find(|p| p.league.is_none() && realm.is_none_or(|r| r == p.realm));
    if let Some(unplaced) = unplaced {
        return Err(place::nothing(
            Some(unplaced.realm),
            league,
            &held,
            policy,
            account,
        ));
    }
    let found = place::find(realm, league, true, &held, &held_in);
    if let Found::One(place) = &found {
        return Ok((place.realm, place.league.clone().unwrap_or_default()));
    }
    let missing = targets.iter().zip(&held_in).find(|(_, places)| {
        !places.iter().any(|p| {
            realm.is_none_or(|r| r == p.realm)
                && league.is_none_or(|l| p.league.as_deref() == Some(l))
        })
    });
    if let Some((target, _)) = missing {
        let looked = Looked::Nowhere {
            realm,
            league,
            held: &held,
        };
        return Err(not_on_record(store, annotations, looked, target, account)?);
    }
    Err(match found {
        // each target is held, so what did not narrow is held apart
        Found::Several {
            narrowed: false, ..
        } if !targets.is_empty() => {
            let apart = targets.iter().map(|t| t.to_string());
            let held_in = held_in.into_iter().map(Places::new);
            place::apart(apart.zip(held_in).collect(), account)
        }
        Found::Several { places, narrowed } => {
            let named = targets.iter().map(|t| t.to_string()).collect::<Vec<_>>();
            let named = narrowed.then(|| named.join(" with "));
            place::several(realm, league, named.as_deref(), places, account)
        }
        Found::One(_) | Found::Nothing => place::nothing(realm, league, &held, policy, account),
    })
}

/// Every place held, and those of them that hold `target`, each as the
/// facts count it; `named` as [`held_places`] takes it.
fn whereabouts(
    store: &Store,
    annotations: &Annotations,
    target: &PriceTarget,
    named: Option<&str>,
) -> Result<(Vec<Place>, Vec<Place>)> {
    let (held, _) = held_and_covered(store, annotations)?;
    let places = held_places(store, target, named)?
        .into_iter()
        .map(|p| held.iter().find(|h| h.same(&p)).cloned().unwrap_or(p))
        .collect();
    Ok((held, places))
}

/// The places whose pricing state lists the row of a target no place
/// holds, for a request that names `realm` and `league` this far: each it
/// could mean, since a state lists every such row of its realm (an item's
/// or a character's, of any). In a realm that holds nothing any league's
/// does, and those held elsewhere are the names there are.
fn listing_rows(realm: Option<Realm>, league: Option<&str>, held: &[Place]) -> Vec<Place> {
    match (place::find(realm, league, true, held, &[]), realm) {
        (Found::One(place), _) => vec![place],
        (Found::Several { places, .. }, _) => places,
        (Found::Nothing, Some(realm)) => {
            let mut leagues: Vec<&String> = held.iter().filter_map(|p| p.league.as_ref()).collect();
            leagues.sort();
            leagues.dedup();
            leagues
                .into_iter()
                .map(|league| Place::at(realm, Some(league)))
                .collect()
        }
        (Found::Nothing, None) => Vec::new(),
    }
}

/// Where a target was looked for.
enum Looked<'a> {
    /// In one place, whose state was read, for a request that named
    /// `league`, or none.
    In {
        report: &'a ListingReport,
        league: Option<&'a str>,
    },
    /// In every place held, of `realm` and of `league` where one is
    /// named: no one place settled.
    Nowhere {
        realm: Option<Realm>,
        league: Option<&'a str>,
        held: &'a [Place],
    },
}

/// The refusal for a target these facts do not hold: where the facts do
/// hold it, when they do, so it names the league that reads it, never
/// only the one that does not. `own_row` is the revision of a row the
/// target has of its own, which no listing carries: the refusal says so
/// and names the read that displays the row. For a row the facts hold
/// nowhere, an orphan, that is a pricing state, every row listed: the
/// league's looked in, or with no one place settled each the request
/// could mean ([`listing_rows`]). For a row the facts hold in another
/// league it is `show` there, since that league's state counts the row
/// under "other league" and never displays it. Its words are the
/// request's (C143): each way on they name is an offer, made from the
/// scope the verb resolved, which the refusal carries beside the target
/// ([`Missing`]); a surface spells each (a printed read runs as printed
/// with a second account known and a target live in two leagues).
fn not_on_record(
    store: &Store,
    annotations: &Annotations,
    looked: Looked<'_>,
    target: &PriceTarget,
    account: &Selector,
) -> Result<anyhow::Error> {
    let (scope, key) = target.address()?;
    let own_row = annotations
        .get(scope, &key, BUYOUT_KIND)?
        .map(|row| row.revision);
    let (realm, league, named, listed_in) = match &looked {
        Looked::In { report: r, league } => (
            Some(r.header.realm),
            Some(r.header.league.clone()),
            *league,
            vec![Place::at(r.header.realm, Some(&r.header.league))],
        ),
        Looked::Nowhere {
            realm,
            league,
            held,
        } => (*realm, None, *league, listing_rows(*realm, *league, held)),
    };
    let (_, elsewhere) = whereabouts(store, annotations, target, named)?;
    let elsewhere: Vec<Place> = elsewhere
        .into_iter()
        .filter(|p| (Some(p.realm), &p.league) != (realm, &league))
        .collect();
    let in_this_realm = elsewhere.iter().all(|p| Some(p.realm) == realm);
    let (elsewhere, listed_in) = (Places::new(elsewhere), Places::new(listed_in));
    let (places, unread) = (elsewhere.said(), elsewhere.unread());
    let hint = match (elsewhere.is_empty(), realm, &league) {
        (true, Some(realm), Some(league)) => {
            format!("a search of {realm} finds an item's id, the tabs of {realm} {league} a tab's")
        }
        (true, Some(realm), None) => format!("a search of {realm} finds an item's id"),
        (true, None, _) => "a search of every realm finds an item's id".into(),
        _ if unread => format!(
            "the facts hold it in {places}, where no league is held: `realm` {places} and a \
             `league` you name read it there"
        ),
        (false, _, _) if in_this_realm => {
            format!("the facts hold it in {places}: `league` reads it there")
        }
        _ => format!("the facts hold it in {places}: `realm` and `league` read it there"),
    };
    let row = match own_row {
        None => String::new(),
        Some(revision) => {
            let shown = match (elsewhere.is_empty(), listed_in.is_empty()) {
                (true, true) => String::new(),
                (true, false) => format!(
                    ": the pricing state of {} lists it, every row listed",
                    listed_in.said()
                ),
                (false, _) if unread => String::new(),
                (false, _) => format!(" in {places}: its show there shows it"),
            };
            format!("; it has a price row of its own at revision {revision}{shown}")
        }
    };
    let scope = match (&looked, realm) {
        (Looked::In { report: r, .. }, _) => format!(
            " for {}{} ({} items, {} tabs and characters on record)",
            match r.header.realm.segment() {
                Some(segment) => format!("{segment}/"),
                None => String::new(),
            },
            r.header.league,
            r.counts.items,
            r.counts.containers
        ),
        (Looked::Nowhere { .. }, Some(realm)) => format!(" for {realm}"),
        (
            Looked::Nowhere {
                league: Some(league),
                ..
            },
            None,
        ) => format!(" for {league} in any realm"),
        (Looked::Nowhere { .. }, None) => ": no place holds it".into(),
    };
    Ok(anyhow::Error::new(Refused {
        message: format!("{target} is not in the facts{scope}; {hint}{row}"),
        kind: RefusedKind::NotFound(Box::new(Missing {
            target: target.clone(),
            account: account.clone(),
            realm,
            league,
            elsewhere,
            own_row,
            listed_in,
        })),
    }))
}

/// How many of a set a view lists (C53, the read economy): `limit` names
/// a number, `expand` the whole; neither, ten.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Bound {
    pub limit: Option<usize>,
    pub expand: bool,
}

/// `price show <target>`: one target's view, in the place the facts hold
/// it in unless one is named, each item set under `bound`, the ages its
/// text says in words at the answer's time ([`ShowView::aged`]). `account` is
/// what a command names the resolved account by, the scope a refusal's
/// offers carry (`not_on_record`; #479, a printed command runs as
/// printed).
#[allow(clippy::too_many_arguments)]
pub fn show(
    store: &Store,
    annotations: &Annotations,
    target: &str,
    realm: Option<Realm>,
    league: Option<&str>,
    bound: Bound,
    account: &Selector,
) -> Result<ShowView> {
    let target = read_target(target)?;
    let asked = league;
    let (realm, league) = placed(store, annotations, &[&target], realm, asked, account)?;
    let r = report(store, annotations, realm, &league)?;
    match r.show_view(&target) {
        Some(view) => Ok(view
            .bounded(bound.limit, bound.expand)
            .aged(acquisition_store::now())),
        None => {
            let looked = Looked::In {
                report: &r,
                league: asked,
            };
            Err(not_on_record(store, annotations, looked, &target, account)?)
        }
    }
}

/// `list`'s selection as typed: relation and effective-side words,
/// container addresses, how many to list (ten by default, C53) and
/// whether every one (`expand`) — read here into a [`ListFilter`].
#[derive(Debug, Default)]
pub struct ListArgs {
    pub relation: Option<String>,
    pub effective: Option<String>,
    pub location: Option<String>,
    pub covered_by: Option<String>,
    pub game_text: Option<String>,
    pub limit: Option<usize>,
    pub expand: bool,
}

/// `price list`, its ages in words at the answer's time
/// ([`ListView::aged`]). `account` as [`show`]'s.
pub fn list(
    store: &Store,
    annotations: &Annotations,
    realm: Option<Realm>,
    league: Option<&str>,
    args: &ListArgs,
    account: &Selector,
) -> Result<ListView> {
    const SIDES: [&str; 4] = ["game", "manual", "none", "unresolved"];
    let effective = match args.effective.as_deref() {
        None => None,
        Some(word) if SIDES.contains(&word) => Some(word.to_string()),
        Some(word) => bail!(
            "{word:?} is not an effective side (one of {})",
            SIDES.join(", ")
        ),
    };
    let relation = match args.relation.as_deref() {
        None => None,
        Some(word) => Some(Relation::parse(word).ok_or_else(|| {
            anyhow::anyhow!(
                "{word:?} is not a relation (one of {})",
                Relation::ALL.map(Relation::as_str).join(", ")
            )
        })?),
    };
    let game_text = match args.game_text.as_deref() {
        None => None,
        Some(word) => Some(GameText::parse(word).ok_or_else(|| {
            anyhow::anyhow!(
                "{word:?} is not a game-side text the list selects (one of {})",
                GameText::ALL.map(GameText::as_str).join(", ")
            )
        })?),
    };
    // named by the request's field (C143)
    let container = |field: &str, word: Option<&str>| -> Result<Option<PriceTarget>> {
        let Some(word) = word else {
            return Ok(None);
        };
        let t = read_target(word)?;
        if matches!(t, PriceTarget::Item { .. }) {
            bail!("`{field}` takes a container (tab, substash or character), not an item");
        }
        Ok(Some(t))
    };
    let location = container("in", args.location.as_deref())?;
    let covered_by = container("covered_by", args.covered_by.as_deref())?;
    let named: Vec<&PriceTarget> = [&location, &covered_by].into_iter().flatten().collect();
    let asked = league;
    let (realm, league) = placed(store, annotations, &named, realm, asked, account)?;
    let r = report(store, annotations, realm, &league)?;
    let filter = ListFilter {
        relation,
        effective,
        r#in: location.clone(),
        covered_by: covered_by.clone(),
        game_text,
        limit: args.limit,
        expand: args.expand,
    };
    match r.list_view(filter) {
        Some(view) => Ok(view.aged(acquisition_store::now())),
        None => {
            let missing = [&location, &covered_by]
                .into_iter()
                .flatten()
                .find(|t| r.find(t).is_none())
                .cloned()
                .unwrap_or(PriceTarget::Item { id: "?".into() });
            // a container with a row of its own is refused as `show`
            // refuses it, naming the read that prints the row
            // (C146)
            let looked = Looked::In {
                report: &r,
                league: asked,
            };
            Err(not_on_record(
                store,
                annotations,
                looked,
                &missing,
                account,
            )?)
        }
    }
}

/// The value words `set` takes: the type word — or the game's own
/// (`price`, `b/o`, `~price`, `~b/o`, `~skip`) — then, for a priced
/// type, the amount and the currency tag. Built into the v1 wire shape
/// and read through the value's own strict parse, so no frontend has a
/// second grammar: a fifth digit, an alias that is not a tag, an amount
/// on `skip`, each refuses in the value's words.
pub fn read_buyout(kind: &str, amount: Option<&str>, currency: Option<&str>) -> Result<Buyout> {
    let kind = match kind {
        "exact" | "price" | "~price" => "exact",
        "negotiable" | "b/o" | "~b/o" => "negotiable",
        "no_price" | "no-price" => "no_price",
        "skip" | "~skip" => "skip",
        other => bail!(
            "{other:?} is not a price type: exact (the game's ~price), negotiable (~b/o), no_price or skip"
        ),
    };
    if matches!(kind, "exact" | "negotiable") && (amount.is_none() || currency.is_none()) {
        return Err(anyhow::Error::new(Refused {
            kind: RefusedKind::Currency,
            message: format!(
                "{kind} takes an amount and a currency tag: `{kind} 12.5 chaos`, \
                 `{kind} 1/5 divine`; the currency table lists the tags"
            ),
        }));
    }
    let mut value = json!({ "version": BUYOUT_VERSION, "type": kind });
    if let Some(amount) = amount {
        value["amount"] = json!(amount);
    }
    if let Some(currency) = currency {
        value["currency"] = json!(currency);
    }
    Buyout::parse(&value).map_err(|e| anyhow::anyhow!("{e}"))
}

/// What a write expects to find: the compare-and-swap's revision, or
/// what naming none means — the one rule the frontends differ on. A
/// revision of 0, which no row carries (revisions start at 1), is the
/// create-only form on every surface and both write verbs, so a command
/// one surface prints reads the same on the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expect {
    /// Only over exactly this revision; refused naming the current one
    /// otherwise.
    Exactly(i64),
    /// Whatever is stored, read just before the write, so a write racing
    /// in between still conflicts rather than being clobbered (the CLI's
    /// default). A row this build cannot read is refused, never replaced
    /// blind.
    Current,
    /// A new row only: a row standing is refused naming its revision (the
    /// MCP's default, under the create-only form).
    Create,
}

impl Expect {
    /// A frontend's revision argument under its default: none is the
    /// default, 0 is [`Expect::Create`], another is exactly that one.
    pub fn or(revision: Option<i64>, default: Expect) -> Expect {
        match revision {
            None => default,
            Some(0) => Expect::Create,
            Some(revision) => Expect::Exactly(revision),
        }
    }
}

/// The blind default's read: the row's current revision, or none. A row
/// this build cannot read (a newer build's value, which the listing state
/// reports as unreadable) is refused here rather than replaced — a blind
/// write over it would destroy intent this build cannot restore, and the
/// receipt's undo would be a value it cannot write. A named revision is
/// the reviewed path past it; the refusal offers the read-back
/// ([`ReadBack`]).
fn current_revision(
    annotations: &Annotations,
    target: &PriceTarget,
    asked: &Asked,
) -> Result<Option<i64>> {
    let (scope, key) = target.address()?;
    let Some(row) = annotations.get(scope, &key, BUYOUT_KIND)? else {
        return Ok(None);
    };
    if let Err(e) = check_value::<Buyout>(&row.value) {
        let back = asked.read_back(annotations, target, Some(row.revision));
        return Err(anyhow::Error::new(Refused {
            message: format!(
                "{target} holds a value this build cannot read (revision {}: {e}); {}, {}",
                row.revision,
                onward(
                    row.revision,
                    format!(
                        "not replaced blind — `if_revision` {} replaces it deliberately",
                        row.revision
                    )
                ),
                back.says("names it")
            ),
            kind: RefusedKind::Blind(back.0.ok()),
        }));
    }
    Ok(Some(row.revision))
}

/// The create-only refusal: a row stands and no revision was named.
fn standing(
    annotations: &Annotations,
    target: &PriceTarget,
    row: &AnnotationRow,
    asked: &Asked,
    verb: &str,
) -> anyhow::Error {
    let revision = row.revision;
    let back = asked.read_back(annotations, target, Some(revision));
    Refused::conflict(
        Conflicting::Live(row),
        target,
        asked,
        Shows::ReadBack(
            format!(
                "{target} has a price row of its own at revision {revision}: {} — {}",
                onward(
                    revision,
                    format!(
                        "{verb} names the revision it replaces ({revision}) with `if_revision` \
                         {revision}, never a row it has not read"
                    )
                ),
                back.says("reads it")
            ),
            back,
        ),
    )
}

/// Which write a refusal speaks for: a set, with the price it asked, or
/// a clear.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verb<'a> {
    Set(&'a Buyout),
    Clear,
}

/// The write a refusal speaks for, as the account it ran as: what its
/// offer repeats ([`Retry`]), and the facts its read-back is found in, or
/// why they could not be read.
struct Asked<'a> {
    verb: Verb<'a>,
    account: &'a Selector,
    facts: Result<&'a Store, &'a str>,
}

impl Asked<'_> {
    /// The read-back of `target`, whose own row stands at `own_row`.
    fn read_back(
        &self,
        annotations: &Annotations,
        target: &PriceTarget,
        own_row: Option<i64>,
    ) -> ReadBack {
        let read = |store: &Store| -> Result<Box<Missing>> {
            let realm = realm_of(&[target], None)?;
            let (held, elsewhere) = whereabouts(store, annotations, target, None)?;
            Ok(Box::new(Missing {
                target: target.clone(),
                account: self.account.clone(),
                realm,
                league: None,
                elsewhere: Places::new(elsewhere),
                own_row,
                listed_in: Places::new(listing_rows(realm, None, &held)),
            }))
        };
        let facts = self.facts.map_err(str::to_string);
        ReadBack(facts.and_then(|store| read(store).map_err(|e| format!("{e:#}"))))
    }
}

/// A write refused for the row's state, in the verb's words: a live row
/// at another revision; a row a clear left, at the revision its tombstone
/// holds; or no row ever written. `current` is the live row the store
/// reported, if any, carried whole into the refusal; the tombstone is
/// read here. Where the words name the target's show, the refusal offers
/// it ([`ReadBack`]).
fn refused_write(
    annotations: &Annotations,
    target: &PriceTarget,
    current: Option<&AnnotationRow>,
    asked: &Asked,
) -> anyhow::Error {
    if let Some(row) = current {
        let revision = row.revision;
        let does = match asked.verb {
            Verb::Set(_) => "writes over it",
            Verb::Clear => "clears it",
        };
        let back = asked.read_back(annotations, target, Some(revision));
        let message = format!(
            "{target} has a price at revision {revision}, not the revision named: {} ({})",
            onward(
                revision,
                format!("`if_revision` {revision} {does} as it stands")
            ),
            back.says("reads it")
        );
        let message = Shows::ReadBack(message, back);
        return Refused::conflict(Conflicting::Live(row), target, asked, message);
    }
    let cleared = target
        .address()
        .ok()
        .and_then(|(scope, key)| annotations.cleared(scope, &key, BUYOUT_KIND).ok())
        .flatten();
    let covers = |message: String| {
        let back = asked.read_back(annotations, target, None);
        let message = format!("{message} ({})", back.says("reads what covers it"));
        Shows::ReadBack(message, back)
    };
    let message = match (cleared, asked.verb) {
        (Some(r), Verb::Set(_)) => Shows::Nothing(format!(
            "{target}'s price was cleared (revision {r}); {}",
            onward(r, "a new price names revision 0, or none".into())
        )),
        (Some(r), Verb::Clear) => covers(format!(
            "{target}'s price was cleared (revision {r}): nothing to clear"
        )),
        (None, Verb::Set(_)) => Shows::Nothing(format!(
            "{target} has no price of its own; a new price names revision 0, or none"
        )),
        (None, Verb::Clear) => covers(format!(
            "nothing to clear: {target} has no price row of its own"
        )),
    };
    Refused::conflict(Conflicting::Cleared(cleared), target, asked, message)
}

/// The store's compare-and-swap refusal as [`refused_write`]'s; any other
/// error as it was.
fn on_conflict(
    annotations: &Annotations,
    target: &PriceTarget,
    asked: &Asked,
    e: PriceWriteError,
) -> anyhow::Error {
    match e {
        PriceWriteError::Store(AnnotationError::Conflict { current }) => {
            refused_write(annotations, target, current.as_deref(), asked)
        }
        // C151: a stale write over a row this build cannot read is the
        // same conflict shape — kind conflict, the row's revision — in the
        // verb's words, with the revision the write must name to go
        // through.
        PriceWriteError::Store(AnnotationError::Unreadable(row)) => {
            let does = match asked.verb {
                Verb::Set(_) => "replaces",
                Verb::Clear => "clears",
            };
            let back = asked.read_back(annotations, target, Some(row.revision));
            let message = format!(
                "{target} holds a value this build cannot read (revision {}: {}); {}, {}",
                row.revision,
                row.fault,
                onward(
                    row.revision,
                    format!("`if_revision` {} {does} it deliberately", row.revision)
                ),
                back.says("names it")
            );
            let message = Shows::ReadBack(message, back);
            Refused::conflict(
                Conflicting::Unreadable(row.revision),
                target,
                asked,
                message,
            )
        }
        // the price's words, never the store's (C116)
        PriceWriteError::Store(AnnotationError::RevisionExhausted { revision, .. }) => {
            anyhow::anyhow!(
                "{target}'s price is at revision {revision}, the last a row can take: nothing was written"
            )
        }
        other => other.into(),
    }
}

/// `set --json`: the [`PriceWrite`] plus whether the facts hold the
/// target — the text's note, as JSON — and, where the target is or sits
/// in a map or unique substash, `note`, the shop's rule that blocks what
/// it prices ([`substash_note`]; absent otherwise). Absent from `clear`,
/// which only ever removes a row that exists.
#[derive(Debug, Serialize)]
pub struct SetReceipt {
    #[serde(flatten)]
    pub write: PriceWrite,
    /// Whether the address exists in these facts in any league, removed
    /// included — wider than a status's "name nothing in this league's
    /// facts" (C146: two extents, two phrases).
    pub in_facts: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// A container's row: what its items resolve to after the write.
    #[serde(flatten)]
    pub covered: Option<Covered>,
    /// A container's row whose counts could not be read: why, and where
    /// they are read; spelled per surface beside the receipt
    /// (`acquisition_verbs::receipt`).
    #[serde(skip)]
    pub uncounted: Option<Uncounted>,
}

/// `clear --json`: the [`PriceWrite`], and for a container's row what its
/// items resolve to after the clear ([`Covered`]).
#[derive(Debug, Serialize)]
pub struct ClearReceipt {
    #[serde(flatten)]
    pub write: PriceWrite,
    #[serde(flatten)]
    pub covered: Option<Covered>,
    /// As a set's ([`SetReceipt::uncounted`]).
    #[serde(skip)]
    pub uncounted: Option<Uncounted>,
}

/// What a row on a tab, a folder, a substash or a character covers once
/// the write lands (else the receipt says the tab's price and only
/// `price show` how many items take it): the two sets `price show`
/// counts, by the
/// function it counts them with ([`ListingReport::show_view`]), so the
/// words are its own. A set's `by_relation` says which of its items take
/// a price by hand alone, which the game decides and which agree; none
/// is listed here (`returned` 0, `left_out` every one), `price show`
/// lists them. Absent for an item's row and for a target the facts do
/// not hold live, and where they cannot be read ([`Uncounted`]).
#[derive(Debug, Clone, Serialize)]
pub struct Covered {
    pub items_here_counts: SetCounts,
    pub items_covered_below_counts: SetCounts,
}

/// Why a container row's receipt holds no counts, though the write
/// landed: the read after it
/// could not answer, and a read never fails a write that stands. `why`
/// says it in words; the read that counts them is the bare `price show`
/// of the target, which finds where the facts hold it when it runs (a
/// receipt never guesses the scope).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uncounted {
    pub why: String,
}

/// What a write's receipt says of its target's items: nothing for an
/// item's row or a target the facts do not hold live, the counts, or why
/// not.
#[derive(Debug, Clone)]
enum Covering {
    Nothing,
    Counted(Covered),
    Uncounted(Uncounted),
}

impl Covering {
    fn split(self) -> (Option<Covered>, Option<Uncounted>) {
        match self {
            Covering::Nothing => (None, None),
            Covering::Counted(c) => (Some(c), None),
            Covering::Uncounted(u) => (None, Some(u)),
        }
    }
}

/// [`Covered`] for `target` as the store (or why it could not be read)
/// and intent now stand, after a write that landed: in the one realm and
/// league the facts hold it in live, and any read that cannot answer an
/// [`Uncounted`] in place of the counts.
fn covering(
    store: Result<&Store, &str>,
    annotations: &Annotations,
    target: &PriceTarget,
) -> Covering {
    if matches!(target, PriceTarget::Item { .. }) {
        return Covering::Nothing;
    }
    let uncounted = |why: String| Covering::Uncounted(Uncounted { why });
    let store = match store {
        Ok(store) => store,
        Err(why) => return uncounted(format!("the facts could not be read ({why})")),
    };
    // the realm and the league are the facts', by the one reader `show`
    // takes its scope from
    let places = match held_places(store, target, None) {
        Ok(places) => places,
        Err(e) => {
            return uncounted(format!(
                "reading where the facts hold {target} failed ({e:#})"
            ));
        }
    };
    let (realm, league) = match places.as_slice() {
        [] => return Covering::Nothing,
        [place] => match &place.league {
            Some(league) => (place.realm, league.clone()),
            None => {
                return uncounted(format!(
                    "no league is held in {} to count it in",
                    place.realm
                ));
            }
        },
        _ => {
            let held = Places::new(places).said();
            return uncounted(format!("{target} is held in several places ({held})"));
        }
    };
    let counted = report(store, annotations, realm, &league).map(|r| r.show_view(target));
    match counted {
        Ok(Some(view)) => {
            let view = view.bounded(Some(0), false);
            Covering::Counted(Covered {
                items_here_counts: view.items_here_counts,
                items_covered_below_counts: view.items_covered_below_counts,
            })
        }
        Ok(None) => Covering::Nothing,
        Err(e) => uncounted(format!("counting the items {target} covers failed ({e:#})")),
    }
}

/// The note a set's receipt carries where the shop cannot post what the
/// row prices: the row stands (C69), and the
/// shop's own rule says why, in its words (`Cell::Substash`).
pub fn substash_note() -> String {
    format!(
        "the shop blocks what this row prices (substash): {}",
        crate::shop::Cell::Substash.why()
    )
}

/// Whether `target` is a substash, or an item the facts hold in one, as
/// the listing reads an item's place (its `location`, the shop's reading
/// too): in any realm and league the facts hold it in.
fn in_substash(store: &Store, annotations: &Annotations, target: &PriceTarget) -> Result<bool> {
    match target {
        PriceTarget::Substash { .. } => Ok(true),
        PriceTarget::Item { .. } => {
            for place in held_places(store, target, None)? {
                let Some(league) = &place.league else {
                    continue;
                };
                let report = report(store, annotations, place.realm, league)?;
                if report.find(target).is_some_and(|l| {
                    matches!(l.subject.location, Some(PriceTarget::Substash { .. }))
                }) {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        PriceTarget::Tab { .. } | PriceTarget::Character { .. } => Ok(false),
    }
}

/// `price set <target> <type> [<amount> <currency>]`: one row through
/// the shared write ([`set_buyout`]) under compare-and-swap. `account`
/// is as for [`show`]: the account a refusal's offers carry.
#[allow(clippy::too_many_arguments)]
pub fn set(
    store: &Store,
    annotations: &mut Annotations,
    target: &str,
    kind: &str,
    amount: Option<&str>,
    currency: Option<&str>,
    expect: Expect,
    provenance: &Provenance,
    account: &Selector,
) -> Result<SetReceipt> {
    let target = read_target(target)?;
    let value = read_buyout(kind, amount, currency)?;
    // What the receipt needs to refuse on is read before the write, so a
    // read that fails refuses before anything changes: the note, whether
    // the facts hold the target at all, in any league, removed included.
    // The container's counts are read after it and never fail it
    // (`covering`).
    let in_facts = store
        .holds(&FactAddress::from(&target))
        .context("reading the facts for the target")?;
    let note = in_substash(store, annotations, &target)
        .context("reading the facts for the target's place")?
        .then(substash_note);
    let asked = Asked {
        verb: Verb::Set(&value),
        account,
        facts: Ok(store),
    };
    let expected = match expect {
        Expect::Exactly(revision) => Some(revision),
        Expect::Current => current_revision(annotations, &target, &asked)?,
        Expect::Create => None,
    };
    let write = match set_buyout(annotations, &target, &value, expected, provenance) {
        Err(PriceWriteError::Store(AnnotationError::Conflict { current: Some(row) }))
            if expect == Expect::Create =>
        {
            return Err(standing(
                annotations,
                &target,
                &row,
                &asked,
                "a write over it",
            ));
        }
        Err(e) => return Err(on_conflict(annotations, &target, &asked, e)),
        Ok(write) => write.aged(acquisition_store::now()),
    };
    let (covered, uncounted) = covering(Ok(store), annotations, &write.target).split();
    Ok(SetReceipt {
        write,
        in_facts,
        note,
        covered,
        uncounted,
    })
}

/// `price clear <target>`: remove the row, under the same compare-and-
/// swap. A target with no row is a refusal that says so — every nothing
/// says which nothing. `account` is as for [`set`]. `store`
/// is the facts where a frontend could open them without making them, or
/// why it could not: what a container's row covered is counted from them
/// after the clear, a refusal's read-back is found in them, and a clear needs no
/// facts (C46).
pub fn clear(
    store: Result<&Store, &str>,
    annotations: &mut Annotations,
    target: &str,
    expect: Expect,
    provenance: &Provenance,
    account: &Selector,
) -> Result<ClearReceipt> {
    let target = read_target(target)?;
    let asked = Asked {
        verb: Verb::Clear,
        account,
        facts: store,
    };
    let expected = match expect {
        Expect::Exactly(revision) => revision,
        Expect::Current => match current_revision(annotations, &target, &asked)? {
            Some(revision) => revision,
            None => {
                return Err(refused_write(annotations, &target, None, &asked));
            }
        },
        Expect::Create => {
            let (scope, key) = target.address()?;
            return Err(match annotations.get(scope, &key, BUYOUT_KIND)? {
                Some(row) => standing(annotations, &target, &row, &asked, "a clear"),
                None => refused_write(annotations, &target, None, &asked),
            });
        }
    };
    let write = clear_buyout(annotations, &target, expected, provenance)
        .map(|write| write.aged(acquisition_store::now()))
        .map_err(|e| on_conflict(annotations, &target, &asked, e))?;
    let (covered, uncounted) = covering(store, annotations, &write.target).split();
    Ok(ClearReceipt {
        write,
        covered,
        uncounted,
    })
}

/// `shop render`'s request beside the facts: the page size, the template
/// (`[items]` alone when none is given), the clock, and whether the
/// items nothing applies to are listed as well as counted.
#[derive(Debug, Clone, Copy)]
pub struct ShopArgs<'a> {
    pub size: usize,
    pub template: Option<&'a str>,
    pub now: i64,
    pub expand: bool,
}

/// `shop render`: the listing state rendered through [`render`], the sync
/// policy read for the freshness report only — and the refresh the
/// staleness line cites compiled offline as `refresh --plan` compiles it,
/// so the count it prints is that command's. `provider` is the plan's.
pub fn shop_render(
    store: &Store,
    annotations: &Annotations,
    provider: &str,
    realm: Realm,
    league: &str,
    args: &ShopArgs<'_>,
) -> Result<ShopRender> {
    let snapshot = store.pricing_snapshot(realm.as_str(), league, annotations)?;
    let report = resolve(&snapshot).context("resolving the listing state")?;
    let stored = stored_policy(annotations)?;
    let policy = match &stored {
        StoredPolicy::NotSet => PolicySource::NotSet,
        StoredPolicy::Unreadable { revision, why } => PolicySource::Unreadable {
            revision: *revision,
            why: why.clone(),
        },
        StoredPolicy::Set { revision, policy } => {
            // The plan the staleness line cites, or why there is none: a
            // snapshot or compile failure is reported, never swallowed.
            let refresh = store
                .refresh_snapshot(realm.as_str(), league, annotations)
                .map_err(|e| e.to_string())
                .and_then(|s| {
                    plan_refresh(provider, &s, args.now, None)
                        .map(|plan| plan.logical_requests)
                        .map_err(|e| e.to_string())
                });
            PolicySource::Set {
                policy,
                revision: *revision,
                refresh,
            }
        }
    };
    render(
        &report,
        &RenderOptions {
            size: args.size,
            template: args.template.unwrap_or(ITEMS_TOKEN),
            now: args.now,
            policy,
            expand: args.expand,
        },
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}

/// One page of a render, for the clipboard; a page it does not have is
/// refused naming how many it has, numbered from 1.
pub fn shop_page(rendered: &ShopRender, n: usize) -> Result<&Page> {
    rendered
        .pages
        .iter()
        .find(|p| p.number == n)
        .ok_or_else(|| {
            let pages = rendered.pages.len();
            anyhow::anyhow!(
                "no page {n}: the render has {pages} {}, numbered from 1",
                if pages == 1 { "page" } else { "pages" }
            )
        })
}

/// One page of a render as an answer (a page alone would drop the
/// facts' age, what was left out and the policy): the page's own
/// fields, as a page alone
/// answered them, and beside them the render's context, every key the
/// whole render carries but `pages`, so `counts`, `left_out`, `policy`
/// and `freshness` stand as for the whole render and the page's text
/// once (a second `pages` would hold it twice, some 50 KB a page).
#[derive(Debug, Clone, Serialize)]
pub struct ShopPage {
    #[serde(flatten)]
    pub page: Page,
    #[serde(flatten)]
    pub context: ShopContext,
}

/// A [`ShopRender`] but its `pages`, in its order: [`shop_page_answer`]
/// takes the render apart naming every field, so a field the render
/// gains is a compile error here until the page's answer carries it.
#[derive(Debug, Clone, Serialize)]
pub struct ShopContext {
    pub schema: u32,
    pub listing: crate::listing::ReportHeader,
    pub rendered_at: i64,
    pub rendered_at_age: String,
    pub size: usize,
    pub template: String,
    pub policy: Vec<crate::shop::PolicyRow>,
    pub counts: crate::shop::ShopCounts,
    pub posted: Vec<crate::shop::Posted>,
    pub posted_total: usize,
    pub left_out: Vec<crate::shop::LeftOut>,
    pub left_out_total: usize,
    pub off_page_listed: bool,
    pub freshness: crate::shop::Freshness,
}

/// [`shop_page`] as an answer: the page asked, and the render's context
/// beside it.
pub fn shop_page_answer(rendered: &ShopRender, n: usize) -> Result<ShopPage> {
    let page = shop_page(rendered, n)?.clone();
    let ShopRender {
        schema,
        listing,
        rendered_at,
        rendered_at_age,
        size,
        template,
        policy,
        counts,
        posted,
        posted_total,
        left_out,
        left_out_total,
        off_page_listed,
        pages: _,
        freshness,
    } = rendered.clone();
    Ok(ShopPage {
        page,
        context: ShopContext {
            schema,
            listing,
            rendered_at,
            rendered_at_age,
            size,
            template,
            policy,
            counts,
            posted,
            posted_total,
            left_out,
            left_out_total,
            off_page_listed,
            freshness,
        },
    })
}

/// The currency table this build ships, or why it is not usable.
pub fn currency_table() -> Result<&'static CurrencyTable> {
    table().context("the currency table this build ships is not usable")
}

/// One currency word resolved — a tag, the game's word or a legacy
/// alias, exact and case-sensitive — or the refusal naming the word and
/// the table's version.
pub fn currency_row(word: &str) -> Result<(&'static CurrencyTable, &'static Currency)> {
    let t = currency_table()?;
    let Some(row) = t.resolve(word) else {
        return Err(anyhow::Error::new(Refused {
            kind: RefusedKind::Currency,
            message: format!(
                "{word:?} is not a currency word in currency table v{} (words are exact and case-sensitive; the currency table lists them)",
                t.version()
            ),
        }));
    };
    Ok((t, row))
}

/// `reference currency [WORD]`'s document: the table whole, evidence
/// included, in its own order — or one word with the row it resolves to
/// and the table's version.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum CurrencyDocument {
    Table(&'static CurrencyTable),
    Word(Value),
}

/// `reference currency [WORD]` as JSON.
pub fn currency_document(word: Option<&str>) -> Result<CurrencyDocument> {
    match word {
        None => Ok(CurrencyDocument::Table(currency_table()?)),
        Some(word) => {
            let (t, row) = currency_row(word)?;
            Ok(CurrencyDocument::Word(json!({
                "word": word,
                "version": t.version(),
                "currency": row,
            })))
        }
    }
}

/// One entry of the pricing model as a frontend prints it on demand: a
/// name and what it says (the MCP's `describe` with names
/// `["pricing"]`). The words are the ones the MCP's tool texts carried,
/// cut, beside the functions that make what they describe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Described {
    pub name: &'static str,
    pub what: String,
}

/// The listing model, read once rather than in every tool's text: the
/// hand row and what inherits it, the game's reading, the relation and
/// the effective side, the revision rule and the undo, and the counts a
/// listing state, a list and a shop render carry (C146: on the MCP a
/// count's gloss stands here, named by the tool's description).
pub fn described() -> Vec<Described> {
    let entry = |name, what: &str| Described {
        name,
        what: what.to_string(),
    };
    vec![
        entry(
            "hand row",
            "a price set by hand is one row on an item, tab, substash or character, which what it covers inherits (a tab's items, a folder's tabs, a parent tab's substashes, a character's items) unless a row nearer the item says otherwise; a listing's `manual` is the row that applies, its own target in `from`, `inherited` when that is a container's, and its `revision`. A row is local: writing it sends nothing and changes nothing in game",
        ),
        entry(
            "game",
            "the game's reading: an item's note, then its tab's name, read only where the tab is public; a listing's `game` holds the note and the tab name verbatim beside what each reads as, the tab and whether it is public",
        ),
        entry(
            "relation",
            "how the two sides stand: none, manual_only, game_only, agree or conflict, so the items priced by hand are manual_only, agree and conflict together",
        ),
        entry(
            "effective",
            "who decides an item's price: game, manual, none, or unresolved — a statement that could decide is not known. The most specific statement decides, the game's on a tie: an item's note before a hand row on its tab, a hand row on the item before its tab's name",
        ),
        entry(
            "revision",
            "a write over a row the target has of its own names that row's revision — a listing's `manual.revision` where `manual.from` is the target itself, a write's receipt's `revision`, or the `revision` a `conflict` refusal names, beside `current`, the stored row as it stands in `manual`'s shape, its age words with it, absent over a cleared row — and with no row names none, or 0, to create one (0, which no row carries, creates only where no row stands, on every surface); a write naming a revision the target's own row does not stand at is refused as a `conflict` naming the target's own revision, null where it has none — a container's (`manual.revision` where `manual.inherited`) among them, unless the target's own row stands at that same number, which a revision cannot tell apart: revisions count per target. A clear takes a revision too, so the next write's revision continues from it: a receipt's `revision` is the one now current, the written row's, or after a clear its tombstone's — the generation the row sequence has reached, which a later conflict names — and the next write after a clear is a create, naming none",
        ),
        Described {
            name: "undo",
            what: format!(
                "a write's receipt, a set's or a clear's, is one shape, the sync policy's too: `target`; `written`, the row now standing, null after a clear; `prior`, the row before, null on a create; `revision`, the one the next write names; and `undo`, the request that puts `prior` back, sent back as printed (`request` and `says`, `tool` where it is another tool's, and beside a command line `argv`, its words unquoted for a program to run with no shell): after a create, a clear naming the written revision; after a replace, a set with the prior's value naming the written revision; after a clear, a set with the prior's value naming no revision, a create. Beside a replace's undo stands `clear`, the clear of the row at the written revision, in the same shape (\"clears it: no price by hand\"): a replace's undo puts the prior back, and a create's clear goes stale once a replace moves the row; a create and a clear carry none. Where nothing puts it back `undo` is absent and `no_undo` says why, in words: a prior this build cannot read (a newer build's, replaced only by naming its revision), or one naming a retired currency, which a new price cannot name. `in_facts` is whether the address exists in these facts in any league, removed included (false: not fetched yet, or a typo; the row stands); on a set or a clear of a tab's, folder's, substash's or character's row, `items_here_counts` and `items_covered_below_counts` count what its items resolve to after the write, as a show counts its sets, listing none, and where they cannot be counted (the facts unread, the target held in several leagues) `counts_unavailable` says why and in `reads` each price_show that counts them, the write standing whole; `note`, on a set whose target is a map or unique tab's substash or an item the facts hold in one, where the row stands all the same, says: {}",
                substash_note()
            ),
        },
        entry(
            "status counts",
            "a league's listing state, counted: `counts.by_effective` says who decides each item's price (game, manual, none, unresolved — a statement that could decide is not known), `counts.by_relation` how the two sides stand (none, manual_only, game_only, agree, conflict), so the items priced by hand are its manual_only, agree and conflict together; `counts.game_priced` the items the game prices; `counts.by_game_statement` the items by the game side's statement in a public tab (exact, negotiable, skip, none; a hand row nearer the item still applies over a skip), and under unresolved, present only where it counts one, the items whose note or tab name reads as a price or skip in a tab no listing says is public or not; `counts.residue` the items carrying price text the trade site cannot see — a note on a character's item, which decides no price until the item is moved into a public stash tab, or a note or tab name in a tab that is not public, which decides none until the tab is made public in the game; `counts.invalid_notes` the notes that start like a price and do not read as one (no effect: a hand row or its tab's name applies, where either does); `counts.invalid_tab_names` the tabs whose name starts like a price and does not read as one, and `counts.invalid_tab_name_items` the items in them (no price comes of such a name: a note or a hand row applies, where either does); price_list with `game_text` `residue`, `invalid_note`, `invalid_tab_name` or `skip` lists each count's items; `rows` accounts for every hand-written row: how many apply here, which name nothing in this league's facts (`unmatched`, each row whole — `value`, `from`, `revision`, `updated_at` with its words, `written_via` — since no listing carries it), which cannot be read (`unreadable`), which belong to other leagues (`other_league`) or realms (`other_realm`, a count); each of the three lists holds ten unless `expand`, its whole count beside it (`unmatched_total`, `unreadable_total`, `other_league_total`); `facts`, how old the facts are, is over the report's non-folder containers, the locations the facts were read from: `places` (`tabs`, `characters`), `fetched`, the oldest and newest last fetch each with its location, and `list_seen` the oldest of the lists naming them, null where none",
        ),
        entry(
            "show counts",
            "a container's show, counted: `items_here` (physically in it) and `items_covered_below` (covered through its children) each list ten by default, as many as `limit` names, every one under `expand`; beside each, `items_here_counts` and `items_covered_below_counts` count the whole set: `total`, every item it holds; `returned`, how many it lists; `left_out`, how many it does not; `by_relation`, the whole set by relation word, an item whose price is unresolved never counted as none; and `unresolved`, the set's items whose price is unresolved: a statement that could decide is not known",
        ),
        entry(
            "list counts",
            "a list of the priced items, counted: `items_on_record`, how many items the league holds, so an empty answer says which nothing; `total`, how many the selection holds, and `listed`, how many `items` lists — the first ten in listing order, as many as `limit` names, every one under `expand`, `containers` being theirs alone; `counts` counts the whole selection as a show counts a set: `total`, `returned`, `left_out`, `by_relation` and `unresolved`",
        ),
        entry(
            "shop counts",
            "a shop render, counted: each page's `tabs` name each `Stash<n>` its links write — the tab's rank among the tabs the website lists — by the tab's own `name`, with how many `items` link to it; `posted` lists the first ten items on the pages and `posted_total` counts them all; `left_out` lists the first ten items left off for a reason, the blocked first, each with its `cell`, and `left_out_total` counts them all; `freshness`'s `uncovered`, `stale` and `position_before_listing` list ten each beside `uncovered_total`, `stale_total` and `position_before_listing_total`, `position_before_listing` the posted items fetched before the stash listing whose tab ranks their links use, so a tab reindexed between would move a link, which a refresh re-reads; `freshness.facts`, whatever the policy and absent when nothing is posted, is a status's `facts` over the posted items' locations, each once (`oldest_stale_seconds` is another set's: the oldest covered stale item's age, now minus its sighting, `oldest_stale_seconds_age` that age's words); `expand` lists every one; `counts` counts every item by its cell, the items nothing applies to in `off_page`; `policy` gives each cell's rule and count",
        ),
    ]
}

#[cfg(test)]
#[path = "../unit/tests/pricing.rs"]
mod tests;
