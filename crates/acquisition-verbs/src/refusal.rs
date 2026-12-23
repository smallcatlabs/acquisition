//! One refusal shape on every surface (C11, the failure document; C149,
//! every refusal one JSON object): [`document`] is the one function every
//! frontend's refusal passes through — the MCP's tool refusals, the CLI's
//! `--json` failure, the window's — so no surface sorts a refusal
//! alone.
//!
//! The document is `error`, the words, and `kind`, one word from the
//! closed lists as they stand: the protocol's (C85), the layer's
//! [`Fault::kind`], the planner's [`Refused`], the search's
//! ([`SearchError::kind`]), and `arguments` and `refused` for what none
//! of them names; no new word (C121, kept), but where a verb names a
//! mistake of its own in the request's words as a [`Pointed`]
//! refusal, as `refused_body_not_found` did and the saved search's
//! `saved_search_not_found` and `ambiguous_saved_search` do. Beside them at most four
//! optional keys, each meaning one thing wherever it stands, and absent,
//! never null, when it has nothing to say:
//!
//! - `offers`: requests the reader sends back as printed, each
//!   `{request, says}`, naming `tool` where it is another tool's. An
//!   offer is made from what the refusal carries — the names known for an
//!   account that cannot be picked, the target and the scope a `not_found`
//!   was looked for in ([`Missing`]), a search's own ([`Offered`]), the
//!   write a conflict refused re-aimed at the revision it names now
//!   ([`Retry`]), the leagues a policy covers (`Fault::NotCovered`), the
//!   plan compiled again where the policy moved under one
//!   (`Fault::Replan`) or the one handed over does not read
//!   (`Fault::UnreadPlan`) —
//!   never by reading scope again; the surface spells it
//!   ([`Surface::request`]).
//! - `readings`: how what was typed could be read, payload on every
//!   refusal: a language refusal's query texts. A scope refusal has none:
//!   its ways on are its `offers`, each saying in the request's words what
//!   it is (one meaning per key).
//! - `next`: one sentence or command that is a person's act, never an
//!   agent's.
//! - the kind's own fields: `accounts` (C121); `revision`, with
//!   `current` beside it where a live row stands (a `revision: null`
//!   that stands today keeps its contract: C11); a language error's
//!   `span`; an ambiguous saved search's `searches`, ten beside `total`
//!   and `left_out` (C53).

use std::num::NonZeroU64;

use acquisition_client::client::DaemonError;
use acquisition_plan::place::{Listed, Place, PlaceNeeded, Places};
use acquisition_plan::pricing::{Missing, Refused, RefusedKind, Retry};
use acquisition_protocol::realm::{Family, Realm};
use acquisition_search::answer::{Request, Scope};
use acquisition_search::error::Offered;
use acquisition_search::{SearchError, corpus};
use acquisition_store::Selector;
use serde_json::{Map, Value, json};

use crate::fault::Fault;

/// A way on from a refusal, in the shared words: what the request is,
/// before a surface spells it. Matched exhaustively by each surface, so
/// a way added here cannot be offered unspelled.
#[derive(Debug, Clone, PartialEq)]
pub enum Way {
    /// The refused request again: its account named `account`, and the
    /// realm and the league it left unnamed filled in, each where it is
    /// given. Every other word of the request stands.
    Again {
        account: Selector,
        realm: Option<Realm>,
        league: Option<String>,
    },
    /// This request with every row listed (C238, a next step has one
    /// home): what an answer that left some out offers, its account named
    /// where the request takes one. Every other word of the request
    /// stands, its filters among them.
    Whole { account: Option<Selector> },
    /// A search, as the search tool and `acq search --request` read one.
    Search(Box<Request>),
    /// The language described, asked with `names`: none for the index.
    Describe { names: Vec<String> },
    /// The tabs of one league.
    Tabs {
        account: Selector,
        realm: Realm,
        league: String,
    },
    /// The refresh plan of one league, compiled from the stored policy,
    /// cut to `max_requests` where it carries one (C42: a next step of a
    /// plan compiled under a budget carries the budget).
    RefreshPlan {
        account: Selector,
        realm: Realm,
        league: String,
        max_requests: Option<NonZeroU64>,
    },
    /// Every tab of one league selected for a refresh, its listing
    /// fetched first, whatever the sync policy covers.
    RefreshAll {
        account: Selector,
        realm: Realm,
        league: String,
    },
    /// The refresh of one league applied: its stored policy compiled now,
    /// cut to `max_requests` where it carries one, or with `plan` the
    /// reviewed envelope at that path, which carries its own budget and
    /// so none here (C42). A surface that applies a plan it is handed,
    /// never one it compiles from a scope, sends none
    /// ([`Surface::request`]).
    RefreshApply {
        account: Selector,
        realm: Realm,
        league: String,
        plan: Option<String>,
        max_requests: Option<NonZeroU64>,
    },
    /// One price target in one league, or where the facts hold it when
    /// neither is named (a receipt whose counts could not be read).
    PriceShow {
        target: String,
        account: Selector,
        realm: Option<Realm>,
        league: Option<String>,
    },
    /// One league's pricing state; every row listed under `expand`.
    PriceStatus {
        account: Selector,
        realm: Realm,
        league: String,
        expand: bool,
    },
    /// One league's priced items, cut to what `only` names; every one
    /// under `expand`.
    PriceList {
        account: Selector,
        realm: Realm,
        league: String,
        only: Option<Only>,
        expand: bool,
    },
    /// A price written on one target, as `price set` takes it: the `type`
    /// word, its amount and currency where it has a price, and the
    /// revision it replaces (none: a create). A receipt's undo
    /// ([`crate::receipt`]).
    PriceSet {
        target: String,
        account: Selector,
        kind: String,
        amount: Option<String>,
        currency: Option<String>,
        if_revision: Option<i64>,
    },
    /// One target's price row cleared at `if_revision`. A receipt's undo.
    PriceClear {
        target: String,
        account: Selector,
        if_revision: i64,
    },
    /// The account's sync policy written as `value` over `if_revision`
    /// (0: a create), whole where `replace`, else the realms it names. A
    /// receipt's undo, and a conflict's write again.
    PolicySet {
        account: Selector,
        value: Value,
        if_revision: i64,
        replace: bool,
    },
    /// One league, all of it, added to the account's sync policy over
    /// `if_revision` (0: where none stands). A refused keep's, again.
    PolicyKeep {
        account: Selector,
        realm: Realm,
        league: String,
        if_revision: i64,
    },
    /// The account's sync policy cleared at `if_revision`. A receipt's
    /// undo, and a conflict's clear again.
    PolicyClear { account: Selector, if_revision: i64 },
    /// A job submitted as a client submits one: its kind and its params,
    /// as `account` where one is named. A failed job's way on (C165).
    Submit {
        account: Option<Selector>,
        kind: String,
        params: Value,
    },
    /// One job's result read whole: a failed job's way on where what it
    /// needs is in a result (C165); with `wait`, read once the job has
    /// ended, the way on of a job recorded unfinished with no daemon to
    /// run it. A surface that neither waits nor starts a daemon sends
    /// none for it ([`Surface::request`]).
    Result { id: u64, wait: bool },
    /// One job's state.
    Job { id: u64 },
    /// The backup at `dir` put back, where the store lacks it.
    StoreRestore { account: Selector, dir: String },
    /// The jobs, open and ended.
    Jobs,
    /// The daemon of this world as it stands.
    Daemon,
    /// The characters the store holds, of one realm and league where they
    /// are named.
    Characters {
        account: Selector,
        realm: Option<Realm>,
        league: Option<String>,
    },
    /// The item events of the last `hours`, at most `limit`, each the
    /// verb's own where none; under `summary` counted by location, every
    /// one with `expand`.
    Events {
        account: Selector,
        hours: Option<f64>,
        limit: Option<usize>,
        summary: bool,
        expand: bool,
    },
    /// The accounts this machine has logged into, as the index lists them:
    /// what a name no listed account has is checked against.
    Accounts,
    /// An account's sync policy shown, with its revision: what lists every
    /// league a policy covers, and names a value this build cannot read;
    /// under `expand`, beside every league on disk.
    PolicyShow { account: Selector, expand: bool },
    /// The currency table this build ships, every word listed.
    Currencies,
    /// The bodies the store refused as malformed, listed with their ids,
    /// at most `limit` where one is named.
    RefusedBodies {
        account: Selector,
        limit: Option<usize>,
    },
    /// The saved searches listed, each with its id; every one under
    /// `expand`.
    SavedSearches { expand: bool },
    /// One saved search shown, by its id.
    SavedSearchShow { id: String },
    /// One saved search run, by its id, as `account` where one is named.
    SavedSearchRun {
        id: String,
        account: Option<Selector>,
    },
    /// A saved search written: the one write shape, whole. A receipt's
    /// undo, and a conflict's write again.
    SavedSearchSet(Box<crate::saved::Set>),
    /// One saved search cleared at `if_revision`. A receipt's undo.
    SavedSearchClear { id: String, if_revision: i64 },
}

/// What a price list is cut to, one selector of its request.
#[derive(Debug, Clone, PartialEq)]
pub enum Only {
    /// The items in one container.
    In(String),
    Relation(acquisition_plan::listing::Relation),
    /// The items one side decides, or none does.
    Effective(&'static str),
    GameText(acquisition_plan::listing::GameText),
}

impl Only {
    /// The request's own word for the selector, and its value.
    pub fn word(&self) -> (&'static str, &str) {
        match self {
            Only::In(target) => ("in", target),
            Only::Relation(relation) => ("relation", relation.as_str()),
            Only::Effective(side) => ("effective", side),
            Only::GameText(text) => ("game_text", text.as_str()),
        }
    }
}

/// What a surface adds to the one shape: its words, the remedy in its
/// own terms (C143: the shared words first, its spelling after them),
/// and how it sends a [`Way`] back.
pub trait Surface {
    /// The failure's words on this surface, for a refusal that is not the
    /// search's (whose words are its message, the same on every surface).
    fn words(&self, e: &anyhow::Error) -> String;

    /// `way` as this surface sends it back: the request, and the tool
    /// it goes to where that is another tool than the one refused; none
    /// where this surface holds no request to send.
    fn request(&self, way: &Way) -> Option<(Value, Option<&'static str>)>;

    /// `way` as the words of the command line this surface prints for
    /// it, unquoted, where it prints one (C156): what a program runs with
    /// no shell, beside the printed line. None by default, and for a way
    /// sent as a request object or a tool's arguments.
    fn argv(&self, _way: &Way) -> Option<Vec<String>> {
        None
    }

    /// A search's way on as this surface reads it: the shared reading,
    /// and this surface's spelling after it.
    fn reading(&self, offered: &Offered) -> String {
        offered.reading.clone()
    }

    /// Whether the request this surface repeats as another account is a
    /// continuation, whose place it drops ([`again`]): the offer then says
    /// it is the request from its start.
    fn repeats_from_its_start(&self) -> bool {
        false
    }
}

/// A search request read whole, as sent — a request, or the object that
/// holds one (a route with its `count` and `counted_at`, an offer) — as
/// `account`'s: the envelope as read with only the nested
/// `scope.account` changed, so what it holds beside the request stands,
/// on both surfaces. A continuation's place is another store's basis,
/// so it is dropped — `basis` and the rows' `after` — and the second
/// value says so: the request from its start. None for what is no
/// request `search` reads.
pub fn again(envelope: &Value, account: &str) -> Option<(Value, bool)> {
    acquisition_search::answer::Asked::read(envelope).ok()?;
    let mut envelope = envelope.clone();
    let request = match envelope.get("request").is_some() {
        true => envelope.get_mut("request")?,
        false => &mut envelope,
    };
    let request = request.as_object_mut()?;
    let scope = request
        .entry("scope")
        .or_insert_with(|| json!({}))
        .as_object_mut()?;
    scope.insert("account".into(), json!(account));
    let mut restarted = request.shift_remove("basis").is_some();
    if let Some(rows) = request
        .get_mut("view")
        .and_then(|view| view.get_mut("rows"))
        .and_then(Value::as_object_mut)
    {
        restarted |= rows.shift_remove("after").is_some();
    }
    Some((envelope, restarted))
}

/// The refusal `e` as `surface` prints it: the one shape.
pub fn document(e: &anyhow::Error, surface: &dyn Surface) -> Value {
    if let Some(search) = e.chain().find_map(|c| c.downcast_ref::<SearchError>()) {
        return of_search(search, surface);
    }
    let mut doc = Map::new();
    let mut offers = Vec::new();
    doc.insert("error".into(), json!(surface.words(e)));
    if let Some(pointed) = e.chain().find_map(|c| c.downcast_ref::<Pointed>()) {
        doc.insert("kind".into(), json!(pointed.kind));
        doc.extend(pointed.fields.clone());
        offers.extend(pointed.ways.iter().cloned());
    } else if let Some(fault) = e.chain().find_map(|c| c.downcast_ref::<Fault>()) {
        faulted(
            fault,
            surface.repeats_from_its_start(),
            &mut doc,
            &mut offers,
        );
    } else if let Some(refused) = Refused::find(e) {
        doc.extend(refused.fields());
        match &refused.kind {
            RefusedKind::NotFound(missing) => offers.extend(finding(missing, &mut doc)),
            RefusedKind::Place(needed) => offers.extend(placing(needed, &mut doc)),
            RefusedKind::Conflict { retry, shown, .. } => {
                offers.extend(retry.as_deref().map(retrying));
                offers.extend(shown.as_deref().map(showing));
            }
            RefusedKind::Blind(shown) => offers.push(showing(shown)),
            RefusedKind::Currency => offers.push((
                Way::Currencies,
                "the currency table, every word listed".to_string(),
            )),
        }
    } else if let Some(refused) = DaemonError::find(e) {
        doc.insert("kind".into(), json!(refused.kind));
        offers.extend(account_list(refused.kind.as_str()));
    } else if e.chain().any(|c| c.downcast_ref::<Arguments>().is_some()) {
        doc.insert("kind".into(), json!("arguments"));
    } else {
        doc.insert("kind".into(), json!("refused"));
    }
    offered(doc, offers, surface)
}

/// A search's refusal as `surface` prints it: the one shape, its words
/// the search's message on every surface.
pub fn of_search(e: &SearchError, surface: &dyn Surface) -> Value {
    let mut doc = Map::new();
    let mut offers = Vec::new();
    searched(e, surface, &mut doc, &mut offers);
    offered(doc, offers, surface)
}

/// `doc` with its `offers`, each spelled by `surface`, `{request, says}`
/// and `tool` where another tool's; the key absent where none is sent.
fn offered(
    mut doc: Map<String, Value>,
    offers: Vec<(Way, String)>,
    surface: &dyn Surface,
) -> Value {
    let sent: Vec<Value> = offers
        .into_iter()
        .filter_map(|(way, says)| offer(&way, &says, surface))
        .collect();
    if !sent.is_empty() {
        doc.insert("offers".into(), Value::Array(sent));
    }
    Value::Object(doc)
}

/// One offer as `surface` sends it: `{request, says}`, `argv` beside a
/// request that is a printed command line, `tool` where it is another
/// tool's; none where the surface holds no request to send.
/// A refusal's `offers` and a receipt's `undo` alike ([`crate::receipt`]).
pub fn offer(way: &Way, says: &str, surface: &dyn Surface) -> Option<Value> {
    let (request, tool) = surface.request(way)?;
    let mut offer = Map::new();
    offer.insert("request".into(), request);
    if let Some(argv) = surface.argv(way) {
        offer.insert("argv".into(), json!(argv));
    }
    offer.insert("says".into(), json!(says));
    if let Some(tool) = tool {
        offer.insert("tool".into(), json!(tool));
    }
    Some(Value::Object(offer))
}

/// A refusal the verbs make with the ways on its words name (C143: the
/// words say what each is, and each surface spells it): its kind, a word
/// from the closed lists, and its words.
#[derive(Debug)]
pub struct Pointed {
    pub kind: &'static str,
    pub message: String,
    pub ways: Vec<(Way, String)>,
    /// The kind's own fields, beside `error` and `kind`: a conflict's
    /// `revision` and `current`, an ambiguous saved search's `searches`,
    /// `total` and `left_out`.
    pub fields: Map<String, Value>,
}

impl std::fmt::Display for Pointed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Pointed {}

/// A write refused for its revision (C11), one shape for every write the
/// verbs make (a saved search's, the sync policy's; a price's is the
/// planner's, [`Retry`]): `conflict`, its `message`, `revision` (null
/// where no row stands) and `current`, the row as it stands where this
/// build reads one, and `ways`, the same write re-aimed at the revision
/// that stands.
pub(crate) fn conflict(
    message: String,
    revision: Option<i64>,
    current: Option<Value>,
    ways: Vec<(Way, String)>,
) -> anyhow::Error {
    let mut fields = Map::new();
    fields.insert("revision".into(), json!(revision));
    if let Some(current) = current {
        fields.insert("current".into(), current);
    }
    Pointed {
        kind: "conflict",
        message,
        ways,
        fields,
    }
    .into()
}

/// Arguments a tool cannot read: refused as `arguments`, the MCP's word
/// for a parameter it does not take (the CLI's parser refuses a command
/// line as `usage` before any verb runs).
#[derive(Debug)]
pub struct Arguments(pub String);

impl std::fmt::Display for Arguments {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Arguments {}

/// A search's refusal: its message, its kind, a language error's readings
/// (payload: query texts) and `span`, and each offer that is a request,
/// saying what it is: a scope refusal's ways on are its offers alone.
fn searched(
    e: &SearchError,
    surface: &dyn Surface,
    doc: &mut Map<String, Value>,
    offers: &mut Vec<(Way, String)>,
) {
    let shared = e.to_json();
    doc.insert("error".into(), shared["error"].clone());
    doc.insert("kind".into(), shared["kind"].clone());
    match e {
        SearchError::Language(language) => {
            if !language.readings.is_empty() {
                doc.insert("readings".into(), json!(language.readings));
            }
            if let Some(span) = shared.get("span") {
                doc.insert("span".into(), span.clone());
            }
        }
        SearchError::Scope { offers: ways, .. } => {
            offers.extend(ways.iter().filter_map(|o| {
                let way = match (&o.describe, &o.request) {
                    (Some(names), _) => Way::Describe {
                        names: names.clone(),
                    },
                    (None, Some(request)) => Way::Search(Box::new(request.clone())),
                    (None, None) => return None,
                };
                Some((way, surface.reading(o)))
            }));
        }
        SearchError::Store(_) => {}
    }
}

/// A layer fault's kind and fields (C121, C45), and the offers an
/// account that cannot be picked has — the refused request as each name
/// known — and a league the policy does not cover and a plan whose policy
/// moved have.
fn faulted(
    fault: &Fault,
    repeats_from_its_start: bool,
    doc: &mut Map<String, Value>,
    offers: &mut Vec<(Way, String)>,
) {
    doc.extend(fault.fields());
    offers.extend(ways_over(fault, repeats_from_its_start, doc));
}

/// The ways on a layer fault's document carries, before a surface spells
/// them: the plan of each league a policy covers, the plan compiled again,
/// the policy shown, a job's result waited on, the refused request as each
/// name known and the accounts' list.
pub fn fault_ways(fault: &Fault, repeats_from_its_start: bool) -> Vec<(Way, String)> {
    ways_over(fault, repeats_from_its_start, &mut Map::new())
}

/// [`fault_ways`], the list of places they are over written into `doc`
/// where the fault has one ([`Places::told`]).
fn ways_over(
    fault: &Fault,
    repeats_from_its_start: bool,
    doc: &mut Map<String, Value>,
) -> Vec<(Way, String)> {
    let mut offers = Vec::new();
    let policy = |username: &str, account: &Selector| {
        (
            Way::PolicyShow {
                account: account.clone(),
                expand: false,
            },
            format!("the sync policy of {username}, with its revision"),
        )
    };
    // a league the policy does not cover: the plan of each it does
    // there, past the first ten the policy shown, as the words name them
    if let Fault::NotCovered {
        username,
        selector,
        realm,
        covered,
        max_requests,
        ..
    } = fault
    {
        let covered = covered.iter().map(|league| Place {
            covered: true,
            ..Place::at(*realm, Some(league))
        });
        offers.extend(Places::new(covered.collect()).told(
            doc,
            |place| plan_of(selector, place, *max_requests),
            || policy(username, selector),
        ));
    }
    // a plan whose policy moved, or that is no envelope this build reads:
    // the plan compiled again, as the account and in the scope it names
    if let Fault::Replan {
        selector,
        realm,
        league,
        max_requests,
        ..
    }
    | Fault::UnreadPlan {
        selector,
        realm,
        league,
        max_requests,
        ..
    } = fault
    {
        offers.push((
            Way::RefreshPlan {
                account: selector.clone(),
                realm: *realm,
                league: league.clone(),
                max_requests: *max_requests,
            },
            format!(
                "the plan of {} {league} compiled again, from the policy as it stands",
                realm.as_str()
            ),
        ));
    }
    // a value this build cannot read: the policy shown, as the account it
    // was refused for
    if let Fault::UnreadablePolicy {
        username, selector, ..
    } = fault
    {
        offers.push(policy(username, selector));
    }
    // a job recorded unfinished: its result, once a daemon has resumed it
    if let Fault::Unfinished { id, .. } = fault {
        offers.push((
            Way::Result {
                id: *id,
                wait: true,
            },
            format!("job {id}'s result, read once a daemon has resumed it and it has ended"),
        ));
    }
    let rows = match fault {
        Fault::UnknownAccount { known, .. } => known.as_slice(),
        Fault::AmbiguousAccount { candidates } => candidates.as_slice(),
        _ => &[],
    };
    // each row by the words that pick it alone, as the index's maker
    // gave them (#479; C210: a name two rows match picks neither, and the
    // row is offered by its id); a row no words pick is offered no retry
    offers.extend(rows.iter().filter_map(|row| {
        let name = row.selector.as_ref()?;
        Some((
            Way::Again {
                account: name.clone(),
                realm: None,
                league: None,
            },
            match repeats_from_its_start {
                true => format!("the same request from its start, as {name}"),
                false => format!("the same request as {name}"),
            },
        ))
    }));
    // after the request as each name: the list the names come from
    if let Fault::UnknownAccount { .. } = fault {
        offers.extend(account_list(fault.kind()));
    }
    offers
}

/// A name no listed account has, the door's refusal or the daemon's to a
/// session verb that names one: the accounts listed, which the name is
/// checked against.
fn account_list(kind: &str) -> Option<(Way, String)> {
    (kind == "unknown_account").then(|| {
        (
            Way::Accounts,
            "the accounts this machine has logged into".to_string(),
        )
    })
}

/// A write refused for its revision, offered again at the revision a
/// write over the target names now: the same price over the live row's
/// revision, or as a create (0) where no row stands; the same clear at
/// the live row's.
fn retrying(retry: &Retry) -> (Way, String) {
    let target = retry.target.to_string();
    let at = retry.if_revision;
    match &retry.value {
        Some(value) => (
            crate::receipt::price_set_way(target, &retry.account, value, Some(at)),
            match at {
                0 => {
                    "the same price as a create, which lands only where no price stands".to_string()
                }
                _ => format!("the same price over revision {at}, the row as it stands"),
            },
        ),
        None => (
            Way::PriceClear {
                target,
                account: retry.account.clone(),
                if_revision: at,
            },
            format!("the same clear at revision {at}, the row as it stands"),
        ),
    }
}

/// A write's read-back, the target's `show` as the account it ran as
/// (`Shown`): no realm or league, which a write resolves none of, so the
/// unnamed place's rule settles it when it is sent (C235).
fn showing(shown: &acquisition_plan::pricing::Shown) -> (Way, String) {
    let target = shown.target.to_string();
    (
        Way::PriceShow {
            target: target.clone(),
            account: shown.account.clone(),
            realm: None,
            league: None,
        },
        format!("the show of {target}, its row and what covers it"),
    )
}

/// The target's `show` in each place the facts hold it, `why` closing
/// what each says.
fn shows(m: &Missing, why: &str, doc: &mut Map<String, Value>) -> Vec<(Way, String)> {
    let show = |place: &Place| {
        let show = Way::PriceShow {
            target: m.target.to_string(),
            account: m.account.clone(),
            realm: Some(place.realm),
            league: Some(place.league.clone()?),
        };
        let says = format!("the show of {} in {}, {why}", m.target, place.said());
        Some((show, says))
    };
    m.elsewhere.told(doc, show, || every_league(&m.account))
}

/// What follows the first ten of a refusal's places (C53): every league
/// on disk.
fn every_league(account: &Selector) -> (Way, String) {
    (
        Way::PolicyShow {
            account: account.clone(),
            expand: true,
        },
        "the sync policy, and every league on disk in every realm".into(),
    )
}

/// The refresh plan of one place the policy covers, cut as the request's
/// was (C42).
fn plan_of(
    account: &Selector,
    place: &Place,
    max_requests: Option<NonZeroU64>,
) -> Option<(Way, String)> {
    let plan = Way::RefreshPlan {
        account: account.clone(),
        realm: place.realm,
        league: place.league.clone()?,
        max_requests,
    };
    let says = format!("the plan of {}, which the policy covers", place.said());
    Some((plan, says))
}

/// The ways on from a realm or a league left unnamed (C235), each as the
/// account the request ran as: the same request in each place that fits,
/// or in each realm a job is taken in; where none does, no place; and
/// where the realm has no stash tabs, each place's characters.
fn placing(needed: &PlaceNeeded, doc: &mut Map<String, Value>) -> Vec<(Way, String)> {
    let account = &needed.account;
    let again = |place: &Place| {
        let holds = match place.holds() {
            held if held.is_empty() => String::new(),
            held => format!(" ({held})"),
        };
        let again = Way::Again {
            account: account.clone(),
            realm: Some(place.realm),
            league: place.league.clone(),
        };
        let says = format!("the same request in {}{holds}", place.said());
        match needed.listed {
            Listed::Fit | Listed::Taken => Some((again, says)),
            Listed::Unfit => None,
            Listed::Tabless => Some((
                Way::Characters {
                    account: account.clone(),
                    realm: Some(place.realm),
                    league: place.league.clone(),
                },
                format!("the characters of {}{holds}", place.said()),
            )),
        }
    };
    needed.places.told(doc, again, || every_league(account))
}

/// The ways that would find a target the facts do not hold, from the
/// scope it was looked for in: where other places hold it, its show in
/// each, the one way on that leaves the place named, since that is where
/// it is; else, where one place was looked in, its status, which lists a
/// row of the target's own, and its tabs, or its characters in a realm
/// with no stash tabs; and a search of the realm, or
/// of every realm where none was settled, whose rows carry their items'
/// ids. With no one place looked in, the words say that any league's
/// status lists the row (C235).
fn finding(m: &Missing, doc: &mut Map<String, Value>) -> Vec<(Way, String)> {
    let target = m.target.to_string();
    if !m.elsewhere.is_empty() {
        return shows(m, "where the facts hold it, not the place asked", doc);
    }
    let mut ways = Vec::new();
    if let (Some(revision), Some(realm), Some(league)) = (m.own_row, m.realm, &m.league) {
        ways.push((
            Way::PriceStatus {
                account: m.account.clone(),
                realm,
                league: league.clone(),
                expand: true,
            },
            format!(
                "the pricing state of {realm} {league}, every row listed: {target}'s own row, at revision {revision}, among them"
            ),
        ));
    }
    let (realm, said) = match m.realm {
        Some(realm) => (
            corpus::Realm::One(realm.as_str().to_string()),
            realm.as_str(),
        ),
        None => (corpus::Realm::All, "every realm"),
    };
    ways.push((
        Way::Search(Box::new(Request {
            scope: Scope {
                account: Some(m.account.to_string()),
                realm: Some(realm),
                ..Scope::default()
            },
            ..Request::default()
        })),
        format!("every item of {said}, each row with its item's id"),
    ));
    if let (Some(realm), Some(league)) = (m.realm, &m.league) {
        // a realm with no stash tabs refuses their read
        ways.push(match Family::Stashes.accepts(realm) {
            true => (
                Way::Tabs {
                    account: m.account.clone(),
                    realm,
                    league: league.clone(),
                },
                format!("the tabs of {realm} {league}, each with its id"),
            ),
            false => (
                Way::Characters {
                    account: m.account.clone(),
                    realm: Some(realm),
                    league: Some(league.clone()),
                },
                format!("the characters of {realm} {league}, each with its id"),
            ),
        });
    }
    ways
}
