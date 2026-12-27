//! How a tool's answer and its refusal are told: the result a tool
//! returns ([`Told`]), a refusal's words and its one document shape
//! with this server's requests in its offers ([`Spoken`]), the call
//! being served ([`CALLED`]), and the JSON-RPC errors for a call the
//! server could not serve.

use acquisition_plan::pricing::Expect;
use acquisition_protocol::protocol::ErrorKind;
use acquisition_search::{LanguageError, SearchError};
use acquisition_store::SavedQuery;
use acquisition_verbs::Fault;
use acquisition_verbs::fault::{door_word, failure_words_by};
use acquisition_verbs::refusal::{self, Way};
use anyhow::Result;
use rmcp::ErrorData;
use rmcp::model::{CallToolResult, ErrorCode};
use serde_json::{Value, json};

/// A call the server could not serve, as a JSON-RPC error with the full
/// context chain.
fn err(e: anyhow::Error) -> ErrorData {
    ErrorData::internal_error(format!("{e:#}"), None)
}

/// This server's spellings for the one maker of a fault's words
/// (`acquisition_verbs::ways::fault_words`, C11, C116): the argument that
/// selects an account (`account`, `scope.account` on search),
/// `set_sync_policy`, a tool's arguments, the person's command for a
/// daemon.
impl acquisition_verbs::ways::Spelling for Spoken {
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
            Field::Account => match searching() {
                true => "`scope.account`".into(),
                false => "`account`".into(),
            },
            Field::ReplaceAt { revision } => {
                format!("`replace: true` with `if_revision: {revision}`")
            }
        })
    }

    fn act(&self, act: &acquisition_verbs::ways::Act<'_>) -> String {
        use acquisition_verbs::ways::Act;
        match act {
            // No login for the caller to run: the words say it is a human's,
            // and `next` names the command, in this server's world.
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
fn failure_words(e: &anyhow::Error) -> String {
    failure_words_by(e, |fault| {
        acquisition_verbs::ways::fault_words(fault, &Spoken)
    })
}

/// A tool's failure, sorted by the one rule every tool shares, so no
/// tool decides it alone (one match over the layer's fault). A call the
/// server could not serve is a JSON-RPC error: a daemon's own refusal,
/// its closed kind in `data.kind` ([`daemon_code`], C85), a door that did
/// not open, which one in `data.connect` ([`door_word`]), another or an
/// unresponsive daemon, the conversation with the daemon failing.
/// Everything else is a refusal — the request was wrong, or the store or
/// policy cannot serve it, or no daemon runs — a result marked isError
/// holding the document [`refusal::document`] words: an unknown account
/// and an uncovered league are results, as the instructions promise,
/// never JSON-RPC errors. Every route carries the document's remedy: an
/// error's `data` holds its `offers` and `next` beside its own key (C143,
/// a way on reaches the reader however the refusal is answered).
pub(crate) fn failed(e: anyhow::Error) -> Told {
    let document = refusal::document(&e, &Spoken);
    let mut data = serde_json::Map::new();
    let code = match e.chain().find_map(|c| c.downcast_ref::<Fault>()) {
        Some(Fault::Daemon(refused)) => {
            data.insert("kind".into(), json!(refused.kind));
            daemon_code(refused.kind)
        }
        Some(Fault::Door(door)) => {
            data.insert("connect".into(), json!(door_word(door)));
            ErrorCode::INTERNAL_ERROR
        }
        Some(Fault::AnotherDaemon { .. } | Fault::Unresponsive(_) | Fault::Transport(_)) => {
            ErrorCode::INTERNAL_ERROR
        }
        _ => return Ok(refusing(document)),
    };
    for key in ["offers", "next"] {
        if let Some(value) = document.get(key) {
            data.insert(key.into(), value.clone());
        }
    }
    let data = (!data.is_empty()).then_some(Value::Object(data));
    Err(ErrorData::new(code, failure_words(&e), data))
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
pub(crate) struct Spoken;

/// Whether the call being served is `search`, whose account is inside its
/// request's scope.
fn searching() -> bool {
    CALLED.try_with(|c| c.tool == "search").unwrap_or(false)
}

/// A flag as an argument: named where it is set, left out where not.
fn set(flag: bool) -> Option<bool> {
    flag.then_some(true)
}

impl refusal::Surface for Spoken {
    fn words(&self, e: &anyhow::Error) -> String {
        failure_words(e)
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
        let (name, mut request) = match way {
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
                return Some((Value::Object(arguments), None));
            }
            // the arguments as sent, `expand` beside them
            Way::Whole { account } => {
                let mut arguments = called?.arguments;
                if let Some(account) = account {
                    arguments.insert("account".into(), json!(account));
                }
                arguments.insert("expand".into(), json!(true));
                return Some((Value::Object(arguments), None));
            }
            Way::Search(request) => ("search", serde_json::to_value(request).ok()?),
            // the index where no names are asked: `{}`
            Way::Describe { names } => (
                "describe",
                json!({ "names": (!names.is_empty()).then_some(names) }),
            ),
            Way::Tabs {
                account,
                realm,
                league,
            } => (
                "tabs",
                json!({ "account": account, "realm": realm, "league": league }),
            ),
            // C42: a plan's budget is given where it is compiled
            Way::RefreshPlan {
                account,
                realm,
                league,
                max_requests,
            } => (
                "refresh_plan",
                json!({
                    "account": account, "realm": realm, "league": league,
                    "max_requests": max_requests,
                }),
            ),
            Way::RefreshAll {
                account,
                realm,
                league,
            } => (
                "refresh_plan",
                json!({
                    "account": account, "realm": realm, "league": league,
                    "selection": { "tabs": "all" },
                }),
            ),
            // a request's plan is what `refresh_plan` answers, whether it
            // is then reviewed or applied, so its own answer, which
            // `apply_plan` takes, is offered no second one
            Way::Refresh { plan: false, .. } if tool.as_deref() == Some("refresh_plan") => {
                return None;
            }
            Way::Refresh { account, asked, .. } => (
                "refresh_plan",
                json!({
                    "account": account, "realm": asked.realm, "league": asked.league,
                    "request": asked.request, "max_requests": asked.max_requests,
                }),
            ),
            Way::PriceShow {
                target,
                account,
                realm,
                league,
            } => (
                "price_show",
                json!({ "target": target, "account": account, "realm": realm, "league": league }),
            ),
            Way::PriceStatus {
                account,
                realm,
                league,
                expand,
            } => (
                "price_status",
                json!({
                    "account": account, "realm": realm, "league": league, "expand": set(*expand),
                }),
            ),
            Way::PriceList {
                account,
                realm,
                league,
                only,
                expand,
            } => {
                let mut request = json!({ "account": account, "realm": realm, "league": league });
                if let Some((word, value)) = only.as_ref().map(refusal::Only::word) {
                    request[word] = json!(value);
                }
                request["expand"] = json!(set(*expand));
                ("price_list", request)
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
            } => (
                "price_set",
                json!({
                    "target": target, "type": kind, "amount": amount, "currency": currency,
                    "if_revision": if_revision, "account": account,
                }),
            ),
            Way::PriceClear {
                target,
                account,
                if_revision,
            } => (
                "price_clear",
                json!({ "target": target, "if_revision": if_revision, "account": account }),
            ),
            Way::PolicySet {
                account,
                value,
                if_revision,
                replace,
            } => (
                "set_sync_policy",
                json!({
                    "value": value, "if_revision": if_revision, "replace": replace, "account": account,
                }),
            ),
            Way::PolicyClear {
                account,
                if_revision,
            } => (
                "policy_clear",
                json!({ "if_revision": if_revision, "account": account }),
            ),
            // a failed job's way on (C165): submit_job's own arguments
            Way::Submit {
                account,
                kind,
                params,
            } => (
                "submit_job",
                json!({ "kind": kind, "params": params, "account": account }),
            ),
            Way::Result { id, wait: false } => ("job_result", json!({ "id": id })),
            Way::Job { id } => ("job_status", json!({ "id": id })),
            Way::Jobs => ("list_jobs", json!({})),
            Way::Daemon => ("daemon_status", json!({})),
            Way::Characters {
                account,
                realm,
                league,
            } => (
                "characters",
                json!({ "account": account, "realm": realm, "league": league }),
            ),
            Way::Events {
                account,
                hours,
                limit,
                summary,
                expand,
            } => (
                "item_events",
                json!({
                    "account": account, "hours": hours, "limit": limit,
                    "summary": set(*summary), "expand": set(*expand),
                }),
            ),
            Way::Accounts => ("accounts", json!({})),
            Way::PolicyShow { account, expand } => (
                "sync_policy",
                json!({ "account": account, "expand": set(*expand) }),
            ),
            Way::Currencies => ("reference_currency", json!({})),
            Way::RefusedBodies { account, limit } => (
                "store_refused",
                json!({ "account": account, "limit": limit }),
            ),
            // the saved search's ways as its three tools' arguments, and
            // a run as `search`'s `saved`
            Way::SavedSearches { expand } => ("saved_searches", json!({ "expand": set(*expand) })),
            Way::SavedSearchShow { id } => ("saved_searches", json!({ "saved": id })),
            Way::SavedSearchRun { id, account } => {
                let scope = account.as_ref().map(|a| json!({ "account": a }));
                ("search", json!({ "saved": id, "scope": scope }))
            }
            // the write's own arguments: the revision under `Exactly`,
            // none under `Create` (this server's create, at the id where
            // one is named); a write at the revision read is no form this
            // server sends (C52)
            Way::SavedSearchSet(write) => {
                let if_revision = match write.expect {
                    Expect::Exactly(revision) => Some(revision),
                    Expect::Create => None,
                    Expect::Current => return None,
                };
                let (text, trade) = match &write.query {
                    Some(SavedQuery::Text(text)) => (Some(text), None),
                    Some(SavedQuery::Trade(trade)) => (None, Some(trade)),
                    None => (None, None),
                };
                (
                    "saved_search_set",
                    json!({
                        "id": write.id, "if_revision": if_revision, "name": write.name,
                        "realm": write.realm, "membership": write.membership,
                        "text": text, "trade": trade,
                    }),
                )
            }
            Way::SavedSearchClear { id, if_revision } => (
                "saved_search_clear",
                json!({ "id": id, "if_revision": if_revision }),
            ),
            // the ways this server sends none for: apply_plan takes the plan
            // refresh_plan returns, never a scope it compiles; no tool keeps
            // a league, set_sync_policy writing its realm; this server
            // neither waits on a job nor starts a daemon, so a job recorded
            // unfinished is resumed by the person's act (`next`); and no
            // tool restores a backup
            Way::RefreshApply { .. }
            | Way::PolicyKeep { .. }
            | Way::Result { wait: true, .. }
            | Way::StoreRestore { .. } => return None,
        };
        // an argument a way leaves out is null above and not sent
        request
            .as_object_mut()?
            .retain(|_, argument| !argument.is_null());
        Some((request, (tool.as_deref() != Some(name)).then_some(name)))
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

/// The JSON-RPC code of a daemon's refusal (C85): the request was wrong,
/// its parameters were, it named nothing, or the daemon could not serve
/// it. An account that cannot be picked is the door's refusal before any
/// daemon is asked (C121), so the daemon's account kinds reach here only
/// as a session it does not hold.
fn daemon_code(kind: ErrorKind) -> ErrorCode {
    match kind {
        ErrorKind::BadRequest => ErrorCode::INVALID_REQUEST,
        ErrorKind::Refused
        | ErrorKind::AmbiguousAccount
        | ErrorKind::UnknownAccount
        | ErrorKind::WrongState => ErrorCode::INVALID_PARAMS,
        ErrorKind::UnknownJob => ErrorCode::RESOURCE_NOT_FOUND,
        ErrorKind::NotLoggedIn
        | ErrorKind::QueueFailed
        | ErrorKind::Upstream
        | ErrorKind::Internal => ErrorCode::INTERNAL_ERROR,
    }
}

// ---- the item search: adapters of `acquisition-search` ----

/// What a tool of the search returns: the document the CLI's `--json`
/// prints — an answer, or a failure in a result marked an error.
pub(crate) type Told = Result<CallToolResult, ErrorData>;

/// The document as a tool's result: one text block in the document's own
/// key order (C115), and no structured content: a host sent both passes
/// on the structured copy with its keys sorted, and on the MCP the JSON is
/// the text, with no second rendering (C53).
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

/// An argument of the search language that is no query it can read, as
/// its own refusal of a tree.
pub(crate) fn unread(message: impl Into<String>) -> SearchError {
    SearchError::Language(LanguageError {
        kind: acquisition_search::ErrorKind::Tree,
        message: message.into(),
        span: None,
        readings: Vec::new(),
    })
}

/// A refusal's document as a tool's result, marked an error: the text
/// block alone, as an answer's is ([`told`]).
fn refusing(doc: Value) -> CallToolResult {
    CallToolResult::error(vec![rmcp::model::ContentBlock::text(doc.to_string())])
}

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
        let surface = Spoken;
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
            &Spoken,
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
