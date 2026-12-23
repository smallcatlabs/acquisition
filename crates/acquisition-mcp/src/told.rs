//! How a tool's answer and its refusal are told: the result a tool
//! returns ([`Told`]), a refusal's words and its one document shape
//! with this server's requests in its offers ([`Spoken`]), the call
//! being served ([`CALLED`]), and the JSON-RPC errors for a call the
//! server could not serve.
//!
//! Rulings: `decisions/frontends.md`; the cross-cutting ones are `AGENTS.md`'s.

use acquisition_client::client::ConnectError;
use acquisition_plan::pricing::Expect;
use acquisition_protocol::protocol::ErrorKind;
use acquisition_protocol::realm::Realm;
use acquisition_search::SearchError;
use acquisition_store::SavedQuery;
use acquisition_verbs::Fault;
use acquisition_verbs::fault::door_word;
use acquisition_verbs::refusal::{self, Way};
use anyhow::Result;
use rmcp::ErrorData;
use rmcp::model::CallToolResult;
use serde_json::{Value, json};

/// A call the server could not serve, as a JSON-RPC error with the full
/// context chain.
fn err(e: anyhow::Error) -> ErrorData {
    ErrorData::internal_error(format!("{e:#}"), None)
}

/// This server's spellings for the one maker of a fault's words
/// (`acquisition_verbs::ways::fault_words`, C11, C116): the argument that
/// selects an account (`named`: `account`, `scope.account` on search),
/// `set_sync_policy`, a tool's arguments, the person's command for a
/// daemon.
impl acquisition_verbs::ways::Spelling for Spoken<'_> {
    /// A way as the tool it goes to and the arguments it sends, as
    /// printed: the request an offer carries.
    fn way(&self, way: &Way) -> Option<String> {
        use acquisition_verbs::refusal::Surface as _;
        let (arguments, tool) = self.request(way)?;
        let tool = match tool {
            Some(tool) => tool.to_string(),
            None => CALLED.try_with(|c| c.tool.clone()).ok()?,
        };
        Some(match arguments.as_object().is_some_and(|a| a.is_empty()) {
            true => format!("`{tool}`"),
            false => format!("`{tool}` {arguments}"),
        })
    }

    fn verb(&self, verb: &acquisition_verbs::ways::Verb) -> String {
        use acquisition_verbs::ways::Verb;
        match verb {
            Verb::PolicySet { .. } => "set_sync_policy".into(),
            Verb::FirstPolicy { .. } => " with set_sync_policy".into(),
        }
    }

    fn field(&self, field: &acquisition_verbs::ways::Field) -> Option<String> {
        use acquisition_verbs::ways::Field;
        Some(match field {
            Field::League => "`league`".into(),
            Field::Account => format!("`{}`", self.named),
            Field::ReplaceAt { revision } => {
                format!("`replace: true` with `if_revision: {revision}`")
            }
        })
    }

    fn act(&self, act: &acquisition_verbs::ways::Act<'_>) -> String {
        use acquisition_verbs::ways::Act;
        match act {
            // No login for the caller to run (without it a server pointed
            // at the wrong root answered every call with `acq auth`, the
            // one act an agent cannot perform): the words say it is a
            // human's, and `next` names the command, in this server's world.
            Act::FirstLogin { .. } => "; ACQ_STORE_DIR sets the root this server looks under, \
                                       and a store is made by a login, which is a human's, from \
                                       a terminal"
                .into(),
            Act::LoginAgain { .. } => "; a human can fix it with one login, from a terminal".into(),
            Act::StartDaemon { next } | Act::MakeFile { next } => format!(" — {next}"),
            Act::DaemonAbsent { next, .. } => format!("no daemon running — {next}: "),
            Act::ResumeJob { next } => format!("a daemon resumes it — {next}"),
            Act::ReplaceDaemon { world_matches, .. } => format!(
                "this server never replaces a daemon — a person stops it from a terminal{}",
                if *world_matches {
                    ""
                } else {
                    ", or points ACQ_STORE_DIR at its world"
                }
            ),
            Act::FreeStore { next } => format!(" — {next}; then ask again"),
        }
    }
}

/// The failure's words: its chain as anyhow prints it, a layer fault in
/// this adapter's words where the chain holds one.
fn failure_words(e: &anyhow::Error, named: &str) -> String {
    let mut parts = Vec::new();
    for link in e.chain() {
        if let Some(fault) = link.downcast_ref::<Fault>() {
            parts.push(acquisition_verbs::ways::fault_words(
                fault,
                &Spoken { named },
            ));
            return parts.join(": ");
        }
        parts.push(link.to_string());
    }
    format!("{e:#}")
}

/// A tool's failure, sorted by the one rule every tool shares, so no
/// tool decides it alone (one match over the layer's fault). A call the
/// server could not serve is a JSON-RPC error: a daemon's own refusal
/// with its closed kind ([`daemon_error`], C85), a door that did not
/// open ([`connect_error`]), another or an unresponsive daemon, the
/// conversation with the daemon failing. Everything else is a refusal —
/// the request was wrong, or the store or policy cannot serve it, or no
/// daemon runs — a result marked isError holding the document
/// [`refusal()`] words: an unknown account and an uncovered league are
/// results, as the instructions promise, never JSON-RPC errors. Every
/// route carries the document's remedy: an error's `data` holds its
/// `offers` and `next` beside its own key (C143, a way on reaches the
/// reader however the refusal is answered).
pub(crate) fn failed(e: anyhow::Error) -> Told {
    let document = refusal(&e, "account");
    let words = failure_words(&e, "account");
    // C143: a remedy reaches the reader by every route: an error's
    // `data` carries the document's `offers` and `next` beside its own key
    let remedy = |mut data: serde_json::Map<String, Value>| {
        for key in ["offers", "next"] {
            if let Some(value) = document.get(key) {
                data.insert(key.into(), value.clone());
            }
        }
        (!data.is_empty()).then_some(Value::Object(data))
    };
    match e.chain().find_map(|c| c.downcast_ref::<Fault>()) {
        Some(Fault::Daemon(refused)) => Err(daemon_error(refused.kind, words, remedy)),
        Some(Fault::Door(door)) => Err(connect_error(door, words, remedy)),
        Some(Fault::AnotherDaemon { .. } | Fault::Unresponsive(_) | Fault::Transport(_)) => {
            Err(ErrorData::internal_error(words, remedy(Default::default())))
        }
        _ => Ok(refusing(document)),
    }
}

/// A refusal's document (C11, C121; the one refusal shape): the verbs'
/// one sorter (`acquisition_verbs::refusal::document`), its words this
/// server's, `named` the argument that selects an account, and its offers
/// said as this server's requests ([`Spoken`]).
pub(crate) fn refusal(e: &anyhow::Error, named: &str) -> Value {
    refusal::document(e, &Spoken { named })
}

tokio::task_local! {
    /// The call being served, as sent: what a refusal's offer to send it
    /// again as another account is made from ([`Spoken`]). Set around
    /// every call by `call_tool`, read by nothing else.
    pub(crate) static CALLED: Called;
}

/// A tool's name and its arguments, as the call sent them.
#[derive(Clone)]
pub(crate) struct Called {
    pub(crate) tool: String,
    pub(crate) arguments: serde_json::Map<String, Value>,
}

/// This server's side of the one refusal shape: its words
/// ([`failure_words`]) and its requests — an offer is the arguments a
/// tool takes, naming the tool where it is another than the one refused;
/// the same call again is its arguments as sent with the account alone
/// changed (`scope.account` for `search`, inside the object that holds
/// the request where it came in one).
pub(crate) struct Spoken<'a> {
    pub(crate) named: &'a str,
}

impl refusal::Surface for Spoken<'_> {
    fn words(&self, e: &anyhow::Error) -> String {
        failure_words(e, self.named)
    }

    fn repeats_from_its_start(&self) -> bool {
        CALLED
            .try_with(|c| {
                c.tool == "search"
                    && refusal::again(&Value::Object(c.arguments.clone()), "")
                        .is_some_and(|(_, restarted)| restarted)
            })
            .unwrap_or(false)
    }

    fn request(&self, way: &Way) -> Option<(Value, Option<&'static str>)> {
        let called = CALLED.try_with(Called::clone).ok();
        let tool = called.as_ref().map(|c| c.tool.clone());
        let other = |name: &'static str| (tool.as_deref() != Some(name)).then_some(name);
        match way {
            // the arguments as sent, only the account changed, and the
            // realm and league they left unnamed set (C235): for
            // `search` the verbs' one rule over a request read whole
            // (`refusal::again`), a continuation from its start
            Way::Again {
                account,
                realm,
                league,
            } => {
                let mut arguments = called?.arguments;
                // a saved search run is no request the reader reads: its
                // arguments as sent, `scope.account` set, nothing restarted
                if tool.as_deref() == Some("search") && arguments.contains_key("saved") {
                    let scope = arguments
                        .entry("scope")
                        .or_insert_with(|| json!({}))
                        .as_object_mut()?;
                    scope.insert("account".into(), json!(account));
                    return Some((Value::Object(arguments), None));
                }
                if tool.as_deref() == Some("search") {
                    let (envelope, _) = refusal::again(&Value::Object(arguments), account)?;
                    return Some((envelope, None));
                }
                arguments.insert("account".into(), json!(account));
                if let Some(realm) = realm {
                    arguments.insert("realm".into(), json!(realm));
                }
                if let Some(league) = league {
                    arguments.insert("league".into(), json!(league));
                }
                Some((Value::Object(arguments), None))
            }
            // the arguments as sent, `expand` beside them
            Way::Whole { account } => {
                let mut arguments = called?.arguments;
                if let Some(account) = account {
                    arguments.insert("account".into(), json!(account));
                }
                arguments.insert("expand".into(), json!(true));
                Some((Value::Object(arguments), None))
            }
            Way::Search(request) => Some((serde_json::to_value(request).ok()?, other("search"))),
            // the index where no names are asked: `{}`
            Way::Describe { names } => Some((
                match names.is_empty() {
                    true => json!({}),
                    false => json!({ "names": names }),
                },
                other("describe"),
            )),
            Way::Tabs {
                account,
                realm,
                league,
            } => Some((
                json!({ "account": account, "realm": realm.as_str(), "league": league }),
                other("tabs"),
            )),
            Way::RefreshPlan {
                account,
                realm,
                league,
                max_requests,
            } => {
                let mut request =
                    json!({ "account": account, "realm": realm.as_str(), "league": league });
                // C42: a plan's budget is given where it is compiled
                if let Some(n) = max_requests {
                    request["max_requests"] = json!(n);
                }
                Some((request, other("refresh_plan")))
            }
            Way::RefreshAll {
                account,
                realm,
                league,
            } => Some((
                json!({
                    "account": account, "realm": realm.as_str(), "league": league,
                    "selection": { "tabs": "all" },
                }),
                other("refresh_plan"),
            )),
            // apply_plan takes the plan refresh_plan returns, never a
            // scope it compiles: no request here applies one by its league
            Way::RefreshApply { .. } => None,
            Way::PriceShow {
                target,
                account,
                realm,
                league,
            } => {
                let mut request = json!({ "target": target, "account": account });
                if let Some(realm) = realm {
                    request["realm"] = json!(realm.as_str());
                }
                if let Some(league) = league {
                    request["league"] = json!(league);
                }
                Some((request, other("price_show")))
            }
            Way::PriceStatus {
                account,
                realm,
                league,
                expand,
            } => {
                let mut request =
                    json!({ "account": account, "realm": realm.as_str(), "league": league });
                if *expand {
                    request["expand"] = json!(true);
                }
                Some((request, other("price_status")))
            }
            Way::PriceList {
                account,
                realm,
                league,
                only,
                expand,
            } => {
                let mut request =
                    json!({ "account": account, "realm": realm.as_str(), "league": league });
                if let Some((word, value)) = only.as_ref().map(refusal::Only::word) {
                    request[word] = json!(value);
                }
                if *expand {
                    request["expand"] = json!(true);
                }
                Some((request, other("price_list")))
            }
            // a receipt's undo: the write tool's own arguments, the
            // amount and currency only where the type carries a price,
            // the revision only where it names one (a create names none)
            Way::PriceSet {
                target,
                account,
                kind,
                amount,
                currency,
                if_revision,
            } => {
                let mut arguments = serde_json::Map::new();
                arguments.insert("target".into(), json!(target));
                arguments.insert("type".into(), json!(kind));
                if let Some(amount) = amount {
                    arguments.insert("amount".into(), json!(amount));
                }
                if let Some(currency) = currency {
                    arguments.insert("currency".into(), json!(currency));
                }
                if let Some(revision) = if_revision {
                    arguments.insert("if_revision".into(), json!(revision));
                }
                arguments.insert("account".into(), json!(account));
                Some((Value::Object(arguments), other("price_set")))
            }
            Way::PriceClear {
                target,
                account,
                if_revision,
            } => Some((
                json!({ "target": target, "if_revision": if_revision, "account": account }),
                other("price_clear"),
            )),
            Way::PolicySet {
                account,
                value,
                if_revision,
                replace,
            } => Some((
                json!({
                    "value": value, "if_revision": if_revision, "replace": replace, "account": account,
                }),
                other("set_sync_policy"),
            )),
            // no tool keeps a league: set_sync_policy writes its realm
            Way::PolicyKeep { .. } => None,
            Way::PolicyClear {
                account,
                if_revision,
            } => Some((
                json!({ "if_revision": if_revision, "account": account }),
                other("policy_clear"),
            )),
            // a failed job's way on (C165): submit_job's own arguments
            Way::Submit {
                account,
                kind,
                params,
            } => {
                let mut arguments = json!({ "kind": kind, "params": params });
                if let Some(account) = account {
                    arguments["account"] = json!(account);
                }
                Some((arguments, other("submit_job")))
            }
            Way::Result { id, wait: false } => Some((json!({ "id": id }), other("job_result"))),
            // this server neither waits on a job nor starts a daemon: a job
            // recorded unfinished is resumed by the person's act (`next`)
            Way::Result { wait: true, .. } => None,
            Way::Job { id } => Some((json!({ "id": id }), other("job_status"))),
            // no tool restores a backup
            Way::StoreRestore { .. } => None,
            Way::Jobs => Some((json!({}), other("list_jobs"))),
            Way::Daemon => Some((json!({}), other("daemon_status"))),
            Way::Characters {
                account,
                realm,
                league,
            } => {
                let mut request = json!({ "account": account });
                if let Some(realm) = realm {
                    request["realm"] = json!(realm.as_str());
                }
                if let Some(league) = league {
                    request["league"] = json!(league);
                }
                Some((request, other("characters")))
            }
            Way::Events {
                account,
                hours,
                limit,
                summary,
                expand,
            } => {
                let mut request = json!({ "account": account });
                if let Some(hours) = hours {
                    request["hours"] = json!(hours);
                }
                if let Some(limit) = limit {
                    request["limit"] = json!(limit);
                }
                for (word, set) in [("summary", summary), ("expand", expand)] {
                    if *set {
                        request[word] = json!(true);
                    }
                }
                Some((request, other("item_events")))
            }
            Way::Accounts => Some((json!({}), other("accounts"))),
            Way::PolicyShow { account, expand } => {
                let mut request = json!({ "account": account });
                if *expand {
                    request["expand"] = json!(true);
                }
                Some((request, other("sync_policy")))
            }
            Way::Currencies => Some((json!({}), other("reference_currency"))),
            Way::RefusedBodies { account, limit } => {
                let mut request = json!({ "account": account });
                if let Some(limit) = limit {
                    request["limit"] = json!(limit);
                }
                Some((request, other("store_refused")))
            }
            // the saved search's ways as its three tools' arguments, and
            // a run as `search`'s `saved`
            Way::SavedSearches { expand } => Some((
                match expand {
                    true => json!({ "expand": true }),
                    false => json!({}),
                },
                other("saved_searches"),
            )),
            Way::SavedSearchShow { id } => Some((json!({ "saved": id }), other("saved_searches"))),
            Way::SavedSearchRun { id, account } => {
                let mut request = json!({ "saved": id });
                if let Some(account) = account {
                    request["scope"] = json!({ "account": account });
                }
                Some((request, other("search")))
            }
            // the write's own arguments: the revision under `Exactly`,
            // none under `Create` (this server's create, at the id where
            // one is named); a write at the revision read is no form this
            // server sends (C52)
            Way::SavedSearchSet(set) => {
                let mut arguments = serde_json::Map::new();
                if let Some(id) = &set.id {
                    arguments.insert("id".into(), json!(id));
                }
                match set.expect {
                    Expect::Exactly(revision) => {
                        arguments.insert("if_revision".into(), json!(revision));
                    }
                    Expect::Create => {}
                    Expect::Current => return None,
                }
                for (key, value) in [
                    ("name", &set.name),
                    ("realm", &set.realm),
                    ("membership", &set.membership),
                ] {
                    if let Some(value) = value {
                        arguments.insert(key.into(), json!(value));
                    }
                }
                match &set.query {
                    Some(SavedQuery::Text(text)) => {
                        arguments.insert("text".into(), json!(text));
                    }
                    Some(SavedQuery::Trade(trade)) => {
                        arguments.insert("trade".into(), trade.clone());
                    }
                    None => {}
                }
                Some((Value::Object(arguments), other("saved_search_set")))
            }
            Way::SavedSearchClear { id, if_revision } => Some((
                json!({ "id": id, "if_revision": if_revision }),
                other("saved_search_clear"),
            )),
        }
    }
}

/// A tool's answer: the document, or its failure as [`failed`] sorts it.
pub(crate) fn settled<T: serde::Serialize>(answer: Result<T>) -> Told {
    match answer {
        Ok(document) => told(&document),
        Err(e) => failed(e),
    }
}

/// [`settled`] over a tool's body, for a tool that never awaits.
pub(crate) fn answer<T: serde::Serialize>(body: impl FnOnce() -> Result<T>) -> Told {
    settled(body())
}

/// A door that did not open, as a JSON-RPC error: the server could not
/// serve the call (`internal_error`), and `data.connect` names which
/// door failed — `absent`, `incompatible`, `other_world`,
/// `spawn_failed`, `unresponsive`, `transport` — so an agent can branch
/// on it the way it branches on a daemon error's kind; the refusal
/// document's `offers` and `next` beside it, where it has them.
fn connect_error(
    door: &ConnectError,
    message: String,
    remedy: impl FnOnce(serde_json::Map<String, Value>) -> Option<Value>,
) -> ErrorData {
    let mut data = serde_json::Map::new();
    data.insert("connect".into(), json!(door_word(door)));
    ErrorData::internal_error(message, remedy(data))
}

/// A daemon refusal as a JSON-RPC error (C85): the code follows the kind
/// — the request was wrong (`invalid_request`), its parameters were
/// (`invalid_params`), it named nothing (`resource_not_found`), or the
/// daemon could not serve it (`internal_error`) — and the kind itself
/// rides in `data` so an agent can branch on the closed set, the refusal
/// document's `offers` and `next` beside it, where it has them. An
/// account that cannot be picked is the door's refusal before any daemon
/// is asked (C121), so the daemon's account kinds reach here only as a
/// session it does not hold.
fn daemon_error(
    kind: ErrorKind,
    message: String,
    remedy: impl FnOnce(serde_json::Map<String, Value>) -> Option<Value>,
) -> ErrorData {
    let mut data = serde_json::Map::new();
    data.insert("kind".into(), json!(kind));
    let data = remedy(data);
    match kind {
        ErrorKind::BadRequest => ErrorData::invalid_request(message, data),
        ErrorKind::Refused
        | ErrorKind::AmbiguousAccount
        | ErrorKind::UnknownAccount
        | ErrorKind::WrongState => ErrorData::invalid_params(message, data),
        ErrorKind::UnknownJob => ErrorData::resource_not_found(message, data),
        ErrorKind::NotLoggedIn
        | ErrorKind::QueueFailed
        | ErrorKind::Upstream
        | ErrorKind::Internal => ErrorData::internal_error(message, data),
    }
}

// ---- the item search: adapters of `acquisition-search` ----

/// What a tool of the search returns: the document the CLI's `--json`
/// prints — an answer, or a failure in a result marked an error.
pub(crate) type Told = Result<CallToolResult, ErrorData>;

/// The document as a tool's result: one text block, serialized from the
/// document itself, so its keys come in the order the document declares
/// them (C115), and no structured content.
///
/// The text block alone, by measurement: in the stream `claude` 2.1.312
/// logged for two successes of one tool, the result it passed on was the
/// structured copy alone, its keys sorted, when one was sent, and the
/// text block when none was (that the model reads what the stream logs is
/// inferred; a refusal was not measured).
/// So the text block alone carries the declared order to the model: the
/// answer leads with what bears on the question (C115), and on the MCP
/// the JSON is the text, with no second rendering (C53).
pub(crate) fn told<T: serde::Serialize>(document: &T) -> Told {
    let text = serde_json::to_string(document).map_err(|e| err(e.into()))?;
    // C149: every answer is one JSON object; a bare array, a bare null or
    // a scalar is this server's fault, never served (held here, the one
    // door every answer passes, so no tool can regress alone)
    if !text.starts_with('{') {
        return Err(err(anyhow::anyhow!(
            "an answer must be one JSON object, and this tool's is not"
        )));
    }
    Ok(CallToolResult::success(vec![
        rmcp::model::ContentBlock::text(text),
    ]))
}

/// A refusal the search crate made (C11), in the one shape: `error`,
/// `kind`, a language refusal's `readings`, payload, and `offers`, each
/// saying in the request's words what it is.
pub(crate) fn refused(e: impl Into<SearchError>) -> CallToolResult {
    refusing(refusal::of_search(&e.into(), &Spoken { named: "account" }))
}

/// A refusal's document as a tool's result, marked an error: the text
/// block alone, as an answer's is ([`told`]).
pub(crate) fn refusing(doc: Value) -> CallToolResult {
    CallToolResult::error(vec![rmcp::model::ContentBlock::text(doc.to_string())])
}

/// A pricing verb's answer as a tool's result: the document the CLI's
/// `--json` prints, or its failure document, `{"error": …}`, in a result
/// marked an error, in this server's words.
pub(crate) fn priced<T: serde::Serialize>(answer: Result<T>) -> Told {
    match answer {
        Ok(document) => told(&document),
        Err(e) => Ok(refusing(refusal(&e, "account"))),
    }
}

/// A pricing tool's `realm`, read as the CLI's `--realm` is; a word that
/// is no realm is refused as any argument the tool does not take.
pub(crate) fn price_realm(realm: Option<&str>) -> std::result::Result<Option<Realm>, Refused> {
    crate::params::realm_param(realm).map_err(|e| Box::new(refusing(refusal(&e, "account"))))
}

/// A refusal a tool's helper hands back for the tool to return as its
/// result ([`refusing`]), boxed: `CallToolResult` carries JSON values,
/// which `preserve_order` makes the size of an insertion-ordered map,
/// too large to pass by value in every helper's `Err`.
pub(crate) type Refused = Box<CallToolResult>;

#[cfg(test)]
mod tests {
    use super::*;

    /// The ways this server sends no request for, each with the ruling
    /// that says so. Any other way it sends none for fails the table.
    const UNSENT: [(&str, &str); 1] = [(
        "Result { id: 7, wait: true }",
        "this server neither waits on a job nor starts a daemon: a job \
         recorded unfinished is resumed by the person's act its `next` says",
    )];

    /// Whether `tool` takes `request` as its arguments: the tool's own
    /// parameters, which refuse a field they do not know.
    fn takes(tool: &str, request: &Value) -> bool {
        use crate::params::{AccountsParams, PlanParams, PolicyShowParams, TabsParams};
        let request = request.clone();
        match tool {
            "accounts" => serde_json::from_value::<AccountsParams>(request).is_ok(),
            "tabs" => serde_json::from_value::<TabsParams>(request).is_ok(),
            "sync_policy" => serde_json::from_value::<PolicyShowParams>(request).is_ok(),
            "refresh_plan" => serde_json::from_value::<PlanParams>(request).is_ok(),
            other => panic!("an offer to a tool this table does not read: {other}"),
        }
    }

    /// What the reader is answered for a refusal, by whichever route
    /// [`failed`] takes: a result's document, or a JSON-RPC error's
    /// message as `error` beside its `data`.
    fn answered(told: Told) -> Value {
        match told {
            Ok(result) => {
                let result = serde_json::to_value(&result).unwrap();
                serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap()
            }
            Err(error) => {
                let mut doc = error.data.unwrap_or_else(|| json!({}));
                doc["error"] = json!(error.message);
                doc
            }
        }
    }

    /// A fault's remedy on this surface, row by row over the verbs' one
    /// table (`acquisition_verbs::ways::remedy_rows`), as a `tabs` call
    /// refused and answered by the routing every tool's refusal passes
    /// through ([`failed`]), a JSON-RPC error's among them, so a route
    /// that drops a remedy fails here: the kinds its answer carries
    /// (`remedy`); every way its
    /// words spell one the document offers, and a person's act they say
    /// one its `next` holds; every way sent, or in [`UNSENT`] by ruling;
    /// each offer arguments the tool it names takes.
    #[test]
    fn every_faults_remedy_is_in_its_document_and_each_offer_is_taken() {
        use acquisition_verbs::refusal::{Surface as _, fault_ways};
        use acquisition_verbs::ways::{Remedy, asked, remedy, remedy_rows};
        let called = Called {
            tool: "tabs".into(),
            arguments: json!({ "league": "Standard" }).as_object().unwrap().clone(),
        };
        let surface = Spoken { named: "account" };
        CALLED.sync_scope(called, || {
            for fault in remedy_rows() {
                let kinds = remedy(&fault);
                let (words, said) = asked(&fault, &surface);
                let ways = fault_ways(&fault, false);
                for way in &said.ways {
                    assert!(
                        ways.iter().any(|(w, _)| w == way),
                        "{words}: the words spell {way:?}, which the document does not offer"
                    );
                }
                assert_eq!(kinds.contains(&Remedy::Offer), !ways.is_empty(), "{words}");
                assert_eq!(
                    kinds.contains(&Remedy::Words),
                    said.verbs + said.fields > 0,
                    "{words}"
                );
                for (way, _) in &ways {
                    assert!(
                        surface.request(way).is_some()
                            || UNSENT.iter().any(|(w, _)| *w == format!("{way:?}")),
                        "{words}: {way:?} is not sent, and no ruling says so"
                    );
                }
                let doc = answered(failed(anyhow::Error::from(fault)));
                assert_eq!(doc["error"], json!(words), "{doc}");
                assert_eq!(
                    kinds.contains(&Remedy::Next),
                    doc.get("next").is_some(),
                    "{doc}"
                );
                if said.acts > 0 {
                    assert!(
                        doc.get("next").is_some(),
                        "a person's act with no next: {doc}"
                    );
                }
                for offer in doc["offers"].as_array().into_iter().flatten() {
                    let tool = offer["tool"].as_str().unwrap_or("tabs");
                    assert!(
                        takes(tool, &offer["request"]),
                        "{offer} is not arguments {tool} takes"
                    );
                }
            }
        });
    }

    /// The unreadable policy's remedy names both arguments the retry
    /// needs: the merge would read the row it cannot; and its read-back
    /// names the account it was refused for.
    #[test]
    fn the_unreadable_policy_remedy_names_a_whole_write_at_its_revision() {
        let words = acquisition_verbs::ways::fault_words(
            &Fault::UnreadablePolicy {
                username: "Alice#1234".into(),
                selector: acquisition_store::Selector::typed("Alice#1234"),
                revision: 3,
                detail: "newer".into(),
            },
            &Spoken { named: "account" },
        );
        assert!(
            words.contains("`replace: true` with `if_revision: 3`"),
            "{words}"
        );
        assert!(
            words.contains(r#"`sync_policy` {"account":"Alice#1234"} names it"#),
            "{words}"
        );
    }
}
