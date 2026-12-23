//! An answer carries its ways on (C53, text is a function of the JSON;
//! C143, a way on is a value each surface spells): where an answer tells
//! its reader what to do next, the way is in the answer's document as a
//! refusal's is ([`crate::refusal`]), so `--json` and the MCP get it
//! because it is there, and the text is made from it.
//!
//! Three kinds of way on, each with one home:
//!
//! - a request the reader sends as printed is an offer: `offers`, each
//!   `{request, says}`, made from a [`Way`] and spelled by the surface
//!   ([`Surface::request`]); it always runs as printed;
//! - an act only a person may take (a login, a daemon started) is `next`,
//!   one sentence;
//! - a way with a hole (a policy to write, a league to name) is words,
//!   the document's own sentence, never a request with a blank.
//!
//! An answer's keys are the refusal's, meaning the same: `offers` and
//! `next`, absent, never null, where it has none ([`Offered`]).

use acquisition_plan::listing::ListingReport;
use acquisition_store::Selector;
use serde::Serialize;
use serde_json::Value;

use crate::fault::Fault;
use crate::refusal::{Surface, Way, offer};

/// An answer with its ways on beside its own keys: `offers`, each spelled
/// by the surface that answers, and `next`, a person's act; each absent
/// where the answer has none.
#[derive(Clone, Debug, Serialize)]
pub struct Offered<T> {
    #[serde(flatten)]
    pub answer: T,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub offers: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

impl<T> Offered<T> {
    /// `answer` with `ways` as `surface` sends them, each a request the
    /// reader sends as printed; a way this surface sends no request for
    /// is left out, as a refusal's is.
    pub fn with(answer: T, ways: Vec<(Way, String)>, surface: &dyn Surface) -> Offered<T> {
        Offered {
            answer,
            offers: ways
                .iter()
                .filter_map(|(way, says)| offer(way, says, surface))
                .collect(),
            next: None,
        }
    }
}

/// `price status`'s ways on, as `account`: for a league whose facts hold
/// no items and whose rows all read, the refresh plan of that league,
/// which shows what a refresh would fetch. None on every other branch,
/// whose next step is still its text's own.
pub fn price_status(report: &ListingReport, account: &Selector) -> Vec<(Way, String)> {
    let h = &report.header;
    if report.counts.items > 0 || report.rows.unreadable_total > 0 {
        return Vec::new();
    }
    vec![(
        Way::RefreshPlan {
            account: account.clone(),
            realm: h.realm,
            league: h.league.clone(),
            max_requests: None,
        },
        format!(
            "what a refresh of {} {} would fetch",
            h.realm.as_str(),
            h.league
        ),
    )]
}

/// A verb a fault's words name, where its remedy is a way with a hole
/// the reader fills: its name, or where a surface shows it by example,
/// that example (never an offer: the value is the reader's to choose).
#[derive(Clone, Debug, PartialEq)]
pub enum Verb {
    /// The verb that writes a sync policy, by its name, as `account`
    /// (#479: a command printed with the account in hand names it).
    PolicySet { account: Selector },
    /// The verb that writes a first sync policy for the account `account`
    /// names, as a surface shows it: its example, or its name.
    FirstPolicy { account: Selector },
}

/// A request's field a fault's words name, where the reader fills it.
#[derive(Clone, Debug, PartialEq)]
pub enum Field {
    /// The league a request names.
    League,
    /// The account a request names.
    Account,
    /// A policy written whole over the stored one at `revision`.
    ReplaceAt { revision: i64 },
}

/// An act only a person may take, as a fault's words say it: the
/// document's `next` carries it ([`Fault::fields`]); each surface says it
/// its own way, with the words that join it to the cause.
#[derive(Clone, Debug, PartialEq)]
pub enum Act<'a> {
    /// No account's store: a first login, `next` the person's line.
    FirstLogin { next: &'a str },
    /// An account with no recorded uuid: one login more, `next` the
    /// person's line.
    LoginAgain { next: &'a str },
    /// No daemon, and one started runs what is asked: `next`, the
    /// person's line.
    StartDaemon { next: &'a str },
    /// No daemon, and this door did not start one, for `because`.
    DaemonAbsent {
        because: acquisition_client::client::NotSpawned,
        next: &'a str,
    },
    /// A job recorded unfinished, which a started daemon resumes.
    ResumeJob { next: &'a str },
    /// An account file a reader found missing, which the account read
    /// once by a writing door makes: `next`, the person's line.
    MakeFile { next: &'a str },
    /// Another daemon in this one's place: `world_matches` where it is
    /// this world's; `next` the person's line that stops it.
    ReplaceDaemon { world_matches: bool, next: &'a str },
    /// A world held where an account's facts were to be written: a
    /// daemon, if one is running, stopped, and otherwise the command that
    /// holds the store left to finish; `next`, both in a person's words.
    FreeStore { next: &'a str },
}

/// The spellings a surface supplies the one maker of a fault's words,
/// from closed lists and nothing else: a way's request, a verb's name, a
/// request field's name, how it says a person's act. A clause that tells
/// the reader what to type is the surface's to give: a way or a field it
/// has no word for is none, and the clause that names it is left out
/// whole while the rest of the sentence stands.
pub trait Spelling {
    /// `way` as this surface names it in words, the request it sends;
    /// none where it sends none.
    fn way(&self, way: &Way) -> Option<String>;
    /// `verb` as this surface names it.
    fn verb(&self, verb: &Verb) -> String;
    /// `field` as this surface names it; none where its reader has no
    /// such field to fill.
    fn field(&self, field: &Field) -> Option<String>;
    /// `act` as this surface says it, joined to the cause before it.
    fn act(&self, act: &Act<'_>) -> String;
    /// How this surface's reader signs in, where the surface has a login
    /// of its own that is not the terminal's command, as a clause that
    /// starts with its verb ("click ..."); none where a text's own command
    /// is the reader's way, or a person's to be told ([`login_spelled`]).
    fn login(&self) -> Option<String> {
        None
    }
}

/// The terminal's command that signs a person in, as a text of the
/// daemon's or of this layer's names it, in the two forms they use: told
/// to run it, and named alone.
const LOGIN_COMMAND: [&str; 2] = ["run `acq auth`", "`acq auth`"];

/// `text` with the terminal's login command as `spelling` says it (C143, a
/// way on is a value each surface spells); whole where the surface has no
/// login of its own. The daemon's refusals and a job's error are text on
/// the wire with the command in them, so the command is what is found: a
/// text that names it otherwise is shown as written.
/// `a_daemon_text_that_names_the_login_is_spelled` (`tests/daemon.rs`)
/// reads some of the daemon's refusals and each line of its source that
/// holds the command whole.
pub fn login_spelled(text: &str, spelling: &dyn Spelling) -> String {
    let Some(way) = spelling.login() else {
        return text.to_string();
    };
    LOGIN_COMMAND
        .iter()
        .fold(text.to_string(), |text, command| {
            text.replace(command, &way)
        })
}

/// `text`, why a login's account was not opened, with the store's "run the
/// command again" as `spelling` says it (C143): where the surface has a
/// login of its own no command was run, and signing in again is what opens
/// the account once more; whole elsewhere.
pub fn rerun_spelled(text: &str, spelling: &dyn Spelling) -> String {
    match spelling.login() {
        Some(way) => text.replace("run the command again", &format!("{way} again")),
        None => text.to_string(),
    }
}

/// A layer fault's words (C11, C116): the cause the fault says, and its
/// remedy made of `spelling`'s words. One arm per fault, so a cause the
/// layer adds cannot reach a reader without its remedy. A sendable
/// remedy the words spell is the document's offer
/// (`refusal::document`); a person's act is its `next`.
pub fn fault_words(fault: &Fault, spelling: &dyn Spelling) -> String {
    match fault {
        Fault::Environment(_)
        | Fault::Unopened(_)
        | Fault::Plan(_)
        | Fault::Policy(_)
        | Fault::Door(_)
        | Fault::Updated
        | Fault::Unresponsive(_)
        | Fault::Transport(_)
        | Fault::Other(_)
        | Fault::Spend(_) => fault.to_string(),
        Fault::Daemon(_) => login_spelled(&fault.to_string(), spelling),
        Fault::NoAccounts { next, .. } => {
            format!("{fault}{}", spelling.act(&Act::FirstLogin { next }))
        }
        Fault::UnknownAccount { .. } => format!(
            "{fault}{}",
            said(" (see ", spelling.way(&Way::Accounts), ")")
        ),
        Fault::AmbiguousAccount { .. } => format!(
            "{fault}{}",
            said("; name one with ", spelling.field(&Field::Account), "")
        ),
        Fault::NoUuid { next, .. } | Fault::NoSession { next, .. } => {
            format!("{fault}{}", spelling.act(&Act::LoginAgain { next }))
        }
        Fault::NotMadeYet { next, .. } => {
            format!("{fault}{}", spelling.act(&Act::MakeFile { next }))
        }
        Fault::Held { next, .. } => {
            format!("{fault}{}", spelling.act(&Act::FreeStore { next }))
        }
        Fault::NoSyncPolicy { selector, .. } => format!(
            "{fault} — declare one first{}",
            spelling.verb(&Verb::FirstPolicy {
                account: selector.clone()
            })
        ),
        Fault::NotCovered {
            covered, selector, ..
        } => match covered.len() {
            0 => format!(
                "{fault}: {} covers a league",
                spelling.verb(&Verb::PolicySet {
                    account: selector.clone()
                })
            ),
            n if n <= acquisition_store::bound::LISTED => format!(
                "{fault}{}",
                said(": name one with ", spelling.field(&Field::League), "")
            ),
            // each clause stands or falls alone: the field's, then the way's
            _ => format!(
                "{fault}{}{}",
                said(": name one with ", spelling.field(&Field::League), ""),
                said(
                    "; ",
                    spelling.way(&Way::PolicyShow {
                        account: selector.clone(),
                        expand: false,
                    }),
                    " lists them all"
                )
            ),
        },
        // the plan compiled again as the account and in the scope the
        // apply ran in, so it runs as printed
        Fault::Replan {
            selector,
            realm,
            league,
            max_requests,
            ..
        } => format!(
            "{fault}{}",
            said(
                " with ",
                spelling.way(&Way::RefreshPlan {
                    account: selector.clone(),
                    realm: *realm,
                    league: league.clone(),
                    max_requests: *max_requests,
                }),
                ""
            )
        ),
        // A merge reads the stored row to merge into, so the retry is a
        // whole write naming the revision; the read-back as the account it
        // was refused for.
        Fault::UnreadablePolicy {
            selector, revision, ..
        } => format!(
            "{fault}{}{}",
            said(
                " — ",
                spelling.field(&Field::ReplaceAt {
                    revision: *revision
                }),
                " writes a whole policy over it deliberately"
            ),
            said(
                "; ",
                spelling.way(&Way::PolicyShow {
                    account: selector.clone(),
                    expand: false,
                }),
                " names it"
            )
        ),
        Fault::NoDaemon {
            because: None,
            next,
        }
        | Fault::NoJobOnDisk { next, .. } => {
            format!("{fault}{}", spelling.act(&Act::StartDaemon { next }))
        }
        Fault::NoDaemon {
            because: Some(because),
            next,
        } => format!(
            "{}{fault}",
            spelling.act(&Act::DaemonAbsent {
                because: *because,
                next
            })
        ),
        Fault::Unfinished { id, next, .. } => format!(
            "{fault}: {}{}",
            spelling.act(&Act::ResumeJob { next }),
            said(
                ", and ",
                spelling.way(&Way::Result {
                    id: *id,
                    wait: true
                }),
                " then waits for it"
            )
        ),
        Fault::AnotherDaemon { found, next } => format!(
            "{fault}; {}",
            spelling.act(&Act::ReplaceDaemon {
                world_matches: found.world_matches(),
                next
            })
        ),
    }
}

/// A way or a field as a surface spelled it, between `before` and
/// `after`; nothing where the surface has no word for it.
fn said(before: &str, word: Option<String>, after: &str) -> String {
    word.map(|word| format!("{before}{word}{after}"))
        .unwrap_or_default()
}

/// A fault's remedy, by the module's three kinds of way on: what its
/// document carries.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Remedy {
    /// Requests the reader sends as printed: `offers`.
    Offer,
    /// An act only a person may take: `next`.
    Next,
    /// Words that name a verb or a field the reader fills: a way with a
    /// hole.
    Words,
}

/// What `fault`'s remedy is, kind by kind: none for a cause whose words
/// are the whole of it. One arm per fault, with no wildcard, so a cause
/// the layer adds is classed before it compiles.
pub fn remedy(fault: &Fault) -> Vec<Remedy> {
    use Remedy::{Next, Offer, Words};
    match fault {
        Fault::Environment(_)
        | Fault::Unopened(_)
        | Fault::Plan(_)
        | Fault::Policy(_)
        | Fault::Door(_)
        | Fault::Updated
        | Fault::Unresponsive(_)
        | Fault::Transport(_)
        | Fault::Other(_)
        | Fault::Spend(_)
        | Fault::Daemon(_) => vec![],
        Fault::NoAccounts { .. }
        | Fault::NoUuid { .. }
        | Fault::NoSession { .. }
        | Fault::NotMadeYet { .. }
        | Fault::Held { .. } => vec![Next],
        Fault::UnknownAccount { .. } => vec![Offer],
        Fault::AmbiguousAccount { .. } => vec![Offer, Words],
        Fault::NoSyncPolicy { .. } => vec![Words],
        Fault::NotCovered { covered, .. } => match covered.len() {
            0 => vec![Words],
            n if n <= acquisition_store::bound::LISTED => vec![Offer, Words],
            _ => vec![Offer, Words],
        },
        Fault::Replan { .. } => vec![Offer],
        Fault::UnreadablePolicy { .. } => vec![Offer, Words],
        Fault::NoDaemon { .. } | Fault::NoJobOnDisk { .. } => vec![Next],
        Fault::Unfinished { .. } => vec![Offer, Next],
        Fault::AnotherDaemon { .. } => vec![Next],
    }
}

/// What the one maker asked a surface to spell for one fault's words: the
/// ways it named, and how many verbs, fields and person's acts. A test
/// reads it against the document: every way named is one the document
/// carries, and a person's act named stands in its `next`.
#[derive(Debug, Default)]
pub struct Asked {
    pub ways: Vec<Way>,
    pub verbs: usize,
    pub fields: usize,
    pub acts: usize,
}

/// `fault`'s words as [`fault_words`] makes them with `spelling`, and
/// what it asked `spelling` for.
pub fn asked(fault: &Fault, spelling: &dyn Spelling) -> (String, Asked) {
    struct Recording<'a> {
        inner: &'a dyn Spelling,
        asked: std::cell::RefCell<Asked>,
    }
    impl Spelling for Recording<'_> {
        fn way(&self, way: &Way) -> Option<String> {
            self.asked.borrow_mut().ways.push(way.clone());
            self.inner.way(way)
        }
        fn verb(&self, verb: &Verb) -> String {
            self.asked.borrow_mut().verbs += 1;
            self.inner.verb(verb)
        }
        fn field(&self, field: &Field) -> Option<String> {
            self.asked.borrow_mut().fields += 1;
            self.inner.field(field)
        }
        fn act(&self, act: &Act<'_>) -> String {
            self.asked.borrow_mut().acts += 1;
            self.inner.act(act)
        }
        fn login(&self) -> Option<String> {
            self.inner.login()
        }
    }
    let recording = Recording {
        inner: spelling,
        asked: Default::default(),
    };
    let words = fault_words(fault, &recording);
    (words, recording.asked.into_inner())
}

/// One fault of each cause the layer names, and of each branch whose
/// remedy differs (a policy covering no league, ten, more; a daemon absent
/// with and without a door's reason; another daemon of this world and of
/// another; the daemon's account refusals): the rows each frontend's tests
/// run through its real surface, so a remedy is read on every surface
/// from one list. [`remedy`] classes each, with no wildcard.
pub fn remedy_rows() -> Vec<Fault> {
    use acquisition_client::client::{
        ConnectError, DaemonError, DaemonId, Endpoint, NotSpawned, Reported, Unresponsive,
    };
    use acquisition_plan::{PlanError, PutPolicyError, SpendError};
    use acquisition_protocol::protocol::ErrorKind;
    use acquisition_protocol::realm::Realm;
    let account = "Alice#1234".to_string();
    // a fixture's rows, with no index behind them: each by its name typed
    let selector = Selector::typed(&account);
    let next = "a person starts one from a terminal: `acqd`".to_string();
    let leagues = |n: usize| (1..=n).map(|i| format!("L{i:02}")).collect::<Vec<_>>();
    let rows = || {
        [account.as_str(), "Bob#5678"].map(|username| crate::AccountRow {
            username: username.into(),
            last_login: 1,
            last_login_age: "6d ago".into(),
            persisted: true,
            uuid: None,
            store: format!("/w/{username}.db").into(),
            selector: Some(Selector::typed(username)),
        })
    };
    let not_covered = |covered: Vec<String>| Fault::NotCovered {
        username: account.clone(),
        selector: selector.clone(),
        realm: Realm::Pc,
        league: "Standard".into(),
        covered,
        max_requests: None,
    };
    let endpoint = || Endpoint {
        socket: "/run/acq/w.sock".into(),
    };
    let another = |world: &str| Fault::AnotherDaemon {
        found: Box::new(DaemonId::judged(
            Reported {
                pid: 4242,
                version: "0.0.1".into(),
                contract: "ffffffffffff".into(),
                artifact: None,
                provider: "mock".into(),
                world: world.into(),
            },
            endpoint(),
            Ok("/w".into()),
        )),
        next: "a person stops it from a terminal: `acq daemon stop`".into(),
    };
    vec![
        Fault::Environment("ACQ_PROVIDER names no provider".into()),
        Fault::NoAccounts {
            dir: "/w".into(),
            provider: "mock".into(),
            next: "a person logs in from a terminal: `acq auth`".into(),
        },
        Fault::UnknownAccount {
            selector: "Alicia".into(),
            known: rows().into(),
        },
        Fault::AmbiguousAccount {
            candidates: rows().into(),
        },
        Fault::NoUuid {
            username: account.clone(),
            next: "a person logs in from a terminal: `acq auth`".into(),
        },
        Fault::NoSession {
            username: account.clone(),
            next: "a person logs in from a terminal: `acq auth`".into(),
        },
        Fault::Unopened(anyhow::anyhow!("the facts file would not open")),
        Fault::NotMadeYet {
            username: account.clone(),
            file: crate::fault::Unmade::Intent,
            next: "a person makes it from a terminal: `acq policy --account Alice#1234`".into(),
        },
        Fault::Held {
            write: crate::fault::FactsWrite::Migrate,
            username: account.clone(),
            holder: Some(4242),
            next: "if a daemon is running, a person stops it from a terminal: `acq daemon stop`; otherwise the other command is left to finish".into(),
        },
        Fault::Held {
            write: crate::fault::FactsWrite::Rebuild,
            username: account.clone(),
            holder: None,
            next: "if a daemon is running, a person stops it from a terminal: `acq daemon stop`; otherwise the other command is left to finish".into(),
        },
        Fault::NoSyncPolicy {
            username: account.clone(),
            selector: selector.clone(),
        },
        Fault::Plan(PlanError::MalformedPolicy {
            detail: "unknown field".into(),
        }),
        not_covered(Vec::new()),
        not_covered(leagues(1)),
        not_covered(leagues(acquisition_store::bound::LISTED + 1)),
        Fault::Spend(SpendError::WrongProvider {
            plan: "ggg".into(),
            running: "mock".into(),
        }),
        Fault::Replan {
            error: Box::new(SpendError::PolicyGone { plan_revision: 2 }),
            username: account.clone(),
            selector: selector.clone(),
            realm: Realm::Pc,
            league: "Standard".into(),
            max_requests: None,
        },
        Fault::Policy(PutPolicyError::Invalid(PlanError::MalformedPolicy {
            detail: "unknown field".into(),
        })),
        Fault::UnreadablePolicy {
            username: account.clone(),
            selector: selector.clone(),
            revision: 3,
            detail: "a newer version".into(),
        },
        Fault::NoDaemon {
            because: None,
            next: next.clone(),
        },
        Fault::NoDaemon {
            because: Some(NotSpawned::NoSpawnEnv),
            next: next.clone(),
        },
        Fault::NoJobOnDisk {
            id: 7,
            next: next.clone(),
        },
        Fault::Unfinished {
            id: 7,
            state: "waiting".into(),
            next,
        },
        Fault::Door(ConnectError::Absent {
            because: NotSpawned::Policy,
        }),
        another("/w"),
        another("/elsewhere"),
        Fault::Updated,
        Fault::Unresponsive(Unresponsive {
            at: endpoint(),
            within: std::time::Duration::from_secs(2),
            holder: None,
        }),
        Fault::Daemon(DaemonError {
            kind: ErrorKind::NotLoggedIn,
            message: "no session for \"Alicia#1234\" — run `acq auth`".into(),
        }),
        Fault::Transport(anyhow::anyhow!("the connection closed")),
        Fault::Other(anyhow::anyhow!("anything")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rows hold a fault of every cause: as many causes as the enum
    /// has (each match over it, [`remedy`] and [`fault_words`] among
    /// them, fails to compile on one added; this count, on one left out
    /// of the rows).
    #[test]
    fn the_rows_hold_every_cause() {
        let causes: std::collections::HashSet<_> =
            remedy_rows().iter().map(std::mem::discriminant).collect();
        assert_eq!(causes.len(), 26);
    }

    /// A surface's spelling with no word for any field, and a word for
    /// every way or for none.
    struct NoField {
        ways: bool,
    }

    impl Spelling for NoField {
        fn way(&self, _: &Way) -> Option<String> {
            self.ways.then(|| "`the way`".to_string())
        }
        fn verb(&self, _: &Verb) -> String {
            String::new()
        }
        fn field(&self, _: &Field) -> Option<String> {
            None
        }
        fn act(&self, _: &Act<'_>) -> String {
            String::new()
        }
    }

    /// A field a surface has no word for leaves out the clause that names
    /// it, whole: with no way spelled either, a fault that asks a field
    /// says its cause alone. A way's clause stands or falls by itself:
    /// spelled, the long uncovered league's says the way after the cause.
    #[test]
    fn a_field_with_no_word_leaves_its_clause_out_and_a_way_stands_alone() {
        let mut asking = 0;
        for fault in remedy_rows() {
            let (words, what) = asked(&fault, &NoField { ways: false });
            if what.fields > 0 {
                asking += 1;
                assert_eq!(words, fault.to_string());
            }
        }
        assert_eq!(
            asking, 4,
            "the ambiguous account, two uncovered leagues, the unreadable policy"
        );
        let long = remedy_rows()
            .into_iter()
            .find(|fault| {
                matches!(fault, Fault::NotCovered { covered, .. }
                    if covered.len() > acquisition_store::bound::LISTED)
            })
            .expect("the long uncovered league");
        assert_eq!(
            fault_words(&long, &NoField { ways: true }),
            format!("{long}; `the way` lists them all")
        );
    }
}
